//! Create a bounded archive from a rooted client filesystem.

use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};

use flate2::{read::GzDecoder, write::GzEncoder, Compression, GzBuilder};
use foundation_nativeapis::shared::vfs::{
    OpenMode, VfsDirectory, VfsFile, VfsFileSystem, VfsFileType,
};
use sha2::{Digest, Sha256};

use super::{vfs::Cursor, DeployInput};
use crate::shared::guest_deploy::{
    GuestBundleMembers, WorkloadKind, WorkloadManifest, WorkloadMember,
};
use crate::shared::limits::{BuildLimits, SandboxLimits};
use crate::shared::sandboxfile::Sandboxfile;
use crate::shared::spec::GuestArch;

pub(super) fn invalid(reason: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason.into())
}

pub(crate) fn source_path(path: &Path) -> io::Result<String> {
    let mut parts = Vec::new();
    for part in path.components() {
        match part {
            Component::RootDir | Component::CurDir => {}
            Component::Normal(value) => {
                let value = value
                    .to_str()
                    .ok_or_else(|| invalid("use a UTF-8 input path"))?;
                if value.contains('\\') {
                    return Err(invalid("use slash-separated input paths"));
                }
                parts.push(value);
            }
            _ => return Err(invalid("the input path leaves the selected filesystem")),
        }
    }
    Ok(format!("/{}", parts.join("/")))
}

fn bounded_text(reader: impl Read, max: u64) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader.take(max.saturating_add(1)).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > max {
        return Err(invalid("the build metadata exceeds its size limit"));
    }
    Ok(bytes)
}

fn regular<F: VfsFileSystem>(fs: &F, path: &str) -> io::Result<F::File> {
    let file = fs.open(path, OpenMode::Read).map_err(io::Error::other)?;
    if file.metadata().map_err(io::Error::other)?.file_type != VfsFileType::Regular {
        return Err(invalid("a deployment input must be a regular file"));
    }
    Ok(file)
}

fn read_text<F: VfsFileSystem>(fs: &F, path: &str, max: u64) -> io::Result<Vec<u8>> {
    bounded_text(Cursor::new(regular(fs, path)?), max)
}

fn manifest(recipe: &[u8], guest: Option<GuestBundleMembers>) -> io::Result<WorkloadManifest> {
    crate::shared::guest_deploy::recipe_manifest(recipe, guest).map_err(io::Error::other)
}

pub(super) fn guest_arch<F: VfsFileSystem>(fs: &F, kernel: &Path) -> io::Result<GuestArch> {
    let path = source_path(kernel)?;
    let file = regular(fs, &path)?;
    let mut header = [0; 64];
    Cursor::new(file).read_exact(&mut header)?;
    if header[56..60] == [b'A', b'R', b'M', 0x64] {
        return Ok(GuestArch::Aarch64);
    }
    if header.starts_with(&[0x7f, b'E', b'L', b'F', 2, 1]) {
        return match u16::from_le_bytes([header[18], header[19]]) {
            62 => Ok(GuestArch::X86_64),
            183 => Ok(GuestArch::Aarch64),
            _ => Err(invalid("the Linux kernel architecture is unsupported")),
        };
    }
    Err(invalid("use a supported ELF kernel or Arm64 Linux Image"))
}

pub(super) fn digest<F: VfsFile>(file: F, max: u64) -> io::Result<WorkloadMember> {
    let length = file.size().map_err(io::Error::other)?;
    if length == 0 || length > max {
        return Err(invalid(
            "the deployment file exceeds its size limit or is empty",
        ));
    }
    let mut hash = Sha256::new();
    let count = io::copy(&mut Cursor::new(file).take(length), &mut hash)?;
    if count != length {
        return Err(invalid("the deployment input changed while hashing"));
    }
    Ok(WorkloadMember {
        length,
        sha256: format!("{:x}", hash.finalize()),
    })
}

pub(super) fn worker_tool<F: VfsFileSystem>(
    fs: &F,
    path: &Path,
) -> io::Result<Option<crate::shared::sandboxfile::WorkerBase>> {
    use crate::shared::sandboxfile::{BaseRef, Sandboxfile, StepKind};
    let path = source_path(path)?;
    if fs.stat(&path).map_err(io::Error::other)?.file_type != VfsFileType::Directory {
        return Ok(None);
    }
    let recipe = format!("{}/Sandboxfile", path.trim_end_matches('/'));
    if !fs.exists(&recipe).map_err(io::Error::other)? {
        return Ok(None);
    }
    let bytes = read_text(fs, &recipe, BuildLimits::default().max_file_bytes)?;
    let text = std::str::from_utf8(&bytes).map_err(io::Error::other)?;
    let recipe = Sandboxfile::parse(text).map_err(io::Error::other)?;
    Ok(recipe.steps.into_iter().find_map(|step| match step.kind {
        StepKind::From(BaseRef::Worker(tool)) => Some(tool),
        _ => None,
    }))
}

fn tar_header(name: &str, length: u64, mode: u32, kind: tar::EntryType) -> io::Result<tar::Header> {
    let mut header = tar::Header::new_ustar();
    header.set_path(name)?;
    header.set_size(length);
    header.set_mode(mode);
    header.set_entry_type(kind);
    header.set_cksum();
    Ok(header)
}

fn append<W: Write>(
    archive: &mut tar::Builder<W>,
    name: &str,
    length: u64,
    bytes: impl Read,
) -> io::Result<()> {
    let header = tar_header(name, length, 0o644, tar::EntryType::Regular)?;
    archive.append(&header, bytes.take(length))
}

fn add_file<W: Write, F: VfsFileSystem>(
    tar: &mut tar::Builder<W>,
    fs: &F,
    path: &str,
    name: &str,
    length: u64,
) -> io::Result<()> {
    append(tar, name, length, Cursor::new(regular(fs, path)?))
}

fn has_guest_export<F: VfsFileSystem>(fs: &F, root: &str) -> bool {
    let builds = format!("{}/builds", root.trim_end_matches('/'));
    let guard = format!("{builds}/.guest-export.guard");
    // The exporter leaves its empty lock file even if publication stops early.
    if fs
        .stat(&guard)
        .is_ok_and(|entry| entry.file_type == VfsFileType::Regular && entry.size == 0)
    {
        return true;
    }

    // Also recognize a complete export that the caller copies without its lock.
    let disk = format!("{builds}/guest.ext4");
    let Ok(Some(record)) =
        image_record(fs, Path::new(&disk), BuildLimits::default().max_file_bytes)
    else {
        return false;
    };
    if !crate::shared::release_catalog::valid_digest(&record.rootfs_sha256) {
        return false;
    }
    let expected = format!("{}  guest.ext4\n", record.rootfs_sha256);
    fs.stat(&disk).is_ok_and(|entry| {
        entry.file_type == VfsFileType::Regular && entry.size == record.rootfs_size
    }) && read_text(fs, &format!("{builds}/guest.sha256"), expected.len() as u64)
        .is_ok_and(|sums| sums == expected.as_bytes())
}

struct Budget {
    bytes: u64,
    entries: usize,
    path_bytes: usize,
}

fn walk<W: Write, F: VfsFileSystem>(
    tar: &mut tar::Builder<W>,
    fs: &F,
    root: &str,
    directory: &str,
    budget: &mut Budget,
    omit_guest_export: bool,
) -> io::Result<()> {
    let mut entries = fs
        .open_directory(directory)
        .map_err(io::Error::other)?
        .list()
        .map_err(io::Error::other)?;
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    for entry in entries {
        if entry.name == ".git" {
            continue;
        }
        let path = format!("{}/{}", directory.trim_end_matches('/'), entry.name);
        let name = path
            .strip_prefix(root.trim_end_matches('/'))
            .and_then(|tail| tail.strip_prefix('/'))
            .ok_or_else(|| invalid("a project entry leaves the project directory"))?;
        if omit_guest_export
            && entry.file_type == VfsFileType::Regular
            && matches!(
                name,
                "builds/.guest-export.guard"
                    | "builds/guest.ext4"
                    | "builds/guest.json"
                    | "builds/guest.sha256"
            )
        {
            continue;
        }
        budget.entries = budget
            .entries
            .checked_sub(1)
            .ok_or_else(|| invalid("too many project files"))?;
        if name.len() > budget.path_bytes {
            return Err(invalid("a project path exceeds the upload limit"));
        }
        match entry.file_type {
            VfsFileType::Directory => {
                let header = tar_header(name, 0, 0o755, tar::EntryType::Directory)?;
                tar.append(&header, io::empty())?;
                walk(tar, fs, root, &path, budget, omit_guest_export)?;
            }
            VfsFileType::Regular => {
                let file = regular(fs, &path)?;
                let metadata = file.metadata().map_err(io::Error::other)?;
                let length = metadata.size;
                budget.bytes = budget
                    .bytes
                    .checked_sub(length)
                    .ok_or_else(|| invalid("the project exceeds the upload limit"))?;
                let mode = 0o644 | (metadata.permissions & 0o111);
                let header = tar_header(name, length, mode, tar::EntryType::Regular)?;
                tar.append(&header, Cursor::new(file).take(length))?;
            }
            VfsFileType::Symlink => {
                return Err(invalid("use regular files and directories in the project"));
            }
        }
    }
    Ok(())
}

#[derive(serde::Deserialize)]
struct KernelBuild {
    arch: GuestArch,
    kernel_sha256: String,
    release: String,
}

fn build_release<F: VfsFileSystem>(
    fs: &F,
    kernel: &Path,
    record: &WorkloadMember,
    max: u64,
) -> io::Result<Option<String>> {
    let path = source_path(&kernel.with_file_name("build.json"))?;
    if !fs.exists(&path).map_err(io::Error::other)? {
        return Ok(None);
    }
    let build: KernelBuild =
        serde_json::from_slice(&read_text(fs, &path, max)?).map_err(io::Error::other)?;
    if build.arch != guest_arch(fs, kernel)? || build.kernel_sha256 != record.sha256 {
        return Err(invalid("the kernel does not match its build record"));
    }
    Ok(Some(build.release))
}

fn image_record<F: VfsFileSystem>(
    fs: &F,
    disk: &Path,
    max: u64,
) -> io::Result<Option<crate::shared::images::ImageManifest>> {
    let record = source_path(&disk.with_file_name("guest.json"))?;
    if !fs.exists(&record).map_err(io::Error::other)? {
        return Ok(None);
    }
    let value: crate::shared::images::ImageManifest =
        serde_json::from_slice(&read_text(fs, &record, max)?).map_err(io::Error::other)?;
    value.check_schema().map_err(io::Error::other)?;
    Ok(Some(value))
}

fn guest_recipe<F: VfsFileSystem>(
    fs: &F,
    recipe: &Path,
    image: Option<&crate::shared::images::ImageManifest>,
    max: u64,
) -> io::Result<Vec<u8>> {
    let path = source_path(recipe)?;
    let recorded = image
        .filter(|record| !record.steps.is_empty())
        .map(|record| record.steps.join("\n"));
    let recipe = if fs.exists(&path).map_err(io::Error::other)? {
        read_text(fs, &path, max)?
    } else {
        recorded
            .as_ref()
            .ok_or_else(|| invalid("the guest needs its originating Sandboxfile"))?
            .as_bytes()
            .to_vec()
    };
    if let Some(recorded) = recorded {
        let supplied = std::str::from_utf8(&recipe).map_err(io::Error::other)?;
        let file = Sandboxfile::parse(supplied).map_err(io::Error::other)?;
        let build = Sandboxfile::parse(&recorded).map_err(io::Error::other)?;
        if file.print() != build.print() {
            return Err(invalid(
                "the Sandboxfile does not match the disk build record",
            ));
        }
    }
    Ok(recipe)
}

fn guest_archive<W: Write, F: VfsFileSystem>(
    tar: &mut tar::Builder<W>,
    fs: &F,
    disk: &Path,
    kernel: &Path,
    recipe: Option<&Path>,
    limits: &SandboxLimits,
) -> io::Result<WorkloadManifest> {
    let disk_path = source_path(disk)?;
    let kernel_path = source_path(kernel)?;
    let built_recipe = disk.with_file_name("Sandboxfile");
    let recipe = if let Some(recipe) = recipe {
        recipe.to_owned()
    } else if fs
        .exists(&source_path(&built_recipe)?)
        .map_err(io::Error::other)?
    {
        built_recipe
    } else {
        Path::new("Sandboxfile").to_path_buf()
    };
    let max = BuildLimits::default().max_file_bytes;
    let image = image_record(fs, disk, max)?;
    let recipe_bytes = guest_recipe(fs, &recipe, image.as_ref(), max)?;
    let kernel_recipe_path = source_path(&recipe.with_file_name("Kernelfile"))?;
    let kernel_recipe = fs
        .exists(&kernel_recipe_path)
        .map_err(io::Error::other)?
        .then(|| read_text(fs, &kernel_recipe_path, max))
        .transpose()?;
    let disk_member = digest(regular(fs, &disk_path)?, limits.max_unpack_bytes)?;
    if let Some(image) = image {
        if image.rootfs_sha256 != disk_member.sha256
            || image.rootfs_size != disk_member.length
            || image.arch != guest_arch(fs, kernel)?
        {
            return Err(invalid(
                "the guest disk does not match its portable build record or kernel architecture",
            ));
        }
    }
    let kernel_member = digest(
        regular(fs, &kernel_path)?,
        limits.max_unpack_bytes.saturating_sub(disk_member.length),
    )?;
    let kernel_release = build_release(fs, kernel, &kernel_member, max)?;
    add_file(tar, fs, &disk_path, "guest.ext4", disk_member.length)?;
    add_file(tar, fs, &kernel_path, "vmlinux", kernel_member.length)?;
    append(
        tar,
        "Sandboxfile",
        recipe_bytes.len() as u64,
        recipe_bytes.as_slice(),
    )?;
    if let Some(bytes) = &kernel_recipe {
        append(tar, "Kernelfile", bytes.len() as u64, bytes.as_slice())?;
    }
    let statement = manifest(
        &recipe_bytes,
        Some(GuestBundleMembers {
            disk: disk_member,
            kernel: kernel_member,
            kernelfile_sha256: kernel_recipe
                .as_ref()
                .map(|bytes| format!("{:x}", Sha256::digest(bytes))),
            kernel_release,
        }),
    )?;
    let json = serde_json::to_vec(&statement).map_err(io::Error::other)?;
    append(tar, "manifest.json", json.len() as u64, json.as_slice())?;
    Ok(statement)
}

pub(super) fn package<F: VfsFileSystem, T: VfsFileSystem>(
    fs: &F,
    stage: &T,
    input: &DeployInput,
    target: &str,
    requirements: &crate::shared::guest_deploy::WorkloadRequirements,
    limits: &SandboxLimits,
) -> io::Result<(WorkloadManifest, WorkloadMember)> {
    let writer = Cursor::new(stage.create(target, 0o600).map_err(io::Error::other)?);
    if let DeployInput::ProjectOrArchive(path) = input {
        let path = source_path(path)?;
        if fs.stat(&path).map_err(io::Error::other)?.file_type == VfsFileType::Regular {
            let WorkloadKind::Program { arch } = &requirements.kind else {
                return Err(invalid("a program archive must select a program target"));
            };
            let result = forward_archive(fs, stage, &path, target, writer, limits)?;
            if program_arch(stage, Path::new(target), limits)? != Some(*arch) {
                return Err(invalid("the archive architecture changed after preflight"));
            }
            return Ok(result);
        }
    }
    if let DeployInput::Systemd { source, .. } = input {
        return package_systemd(fs, stage, source, target, writer, limits);
    }
    let mut tar = tar::Builder::new(GzEncoder::new(writer, Compression::default()));
    let result = match input {
        DeployInput::Preset { project, .. } => {
            let preset = requirements
                .preset
                .as_ref()
                .ok_or_else(|| invalid("a preset archive requires a verified catalog selection"))?;
            let member = crate::shared::preset_startup::project_member(&preset.entry);
            let configuration = preset_manifest(fs, project, member)?;
            if crate::shared::preset_startup::PresetStartup::for_entry(
                &preset.entry,
                &configuration,
            )
            .map_err(io::Error::other)?
                != preset.startup
            {
                return Err(invalid("the preset configuration changed after preflight"));
            }
            let recipe = preset.native_recipe().map_err(io::Error::other)?;
            append(
                &mut tar,
                "Sandboxfile",
                recipe.len() as u64,
                recipe.as_bytes(),
            )?;
            append(
                &mut tar,
                member,
                configuration.len() as u64,
                configuration.as_slice(),
            )?;
            manifest(recipe.as_bytes(), None)?
        }
        DeployInput::Guest {
            disk,
            kernel,
            recipe,
        } => guest_archive(&mut tar, fs, disk, kernel, recipe.as_deref(), limits)?,
        DeployInput::ProjectOrArchive(path) => {
            let root = source_path(path)?;
            let recipe = format!("{}/Sandboxfile", root.trim_end_matches('/'));
            let statement = manifest(
                &read_text(fs, &recipe, BuildLimits::default().max_file_bytes)?,
                None,
            )?;
            let mut budget = Budget {
                bytes: limits.max_unpack_bytes,
                entries: limits.max_unpack_entries,
                path_bytes: limits.max_unpack_path_bytes,
            };
            walk(
                &mut tar,
                fs,
                &root,
                &root,
                &mut budget,
                has_guest_export(fs, &root),
            )?;
            statement
        }
        DeployInput::Systemd { .. } => {
            return Err(invalid("systemd archive should have been packaged already"));
        }
    };
    tar.into_inner()?.finish()?.flush()?;
    Ok((
        result,
        digest(regular(stage, target)?, limits.max_unpack_bytes)?,
    ))
}

fn package_systemd<F: VfsFileSystem, T: VfsFileSystem>(
    fs: &F,
    stage: &T,
    source: &Path,
    target: &str,
    writer: Cursor<T::File>,
    limits: &SandboxLimits,
) -> io::Result<(WorkloadManifest, WorkloadMember)> {
    let path = source_path(source)?;
    if fs.stat(&path).map_err(io::Error::other)?.file_type == VfsFileType::Regular {
        return forward_systemd_archive(fs, stage, &path, target, writer, limits);
    }
    let encoder = GzBuilder::new()
        .mtime(0)
        .write(writer, Compression::default());
    let mut tar = tar::Builder::new(encoder);
    let mut budget = Budget {
        bytes: limits.max_unpack_bytes,
        entries: limits.max_unpack_entries,
        path_bytes: limits.max_unpack_path_bytes,
    };
    walk(&mut tar, fs, &path, &path, &mut budget, false)?;
    tar.into_inner()?.finish()?.flush()?;
    let descriptor = digest(regular(stage, target)?, limits.max_unpack_bytes)?;
    let empty_manifest = WorkloadManifest {
        sandboxfile_sha256: String::new(),
        startup: Vec::new(),
        service_port: None,
        guest: None,
        worker: None,
    };
    Ok((empty_manifest, descriptor))
}

fn forward_systemd_archive<F: VfsFileSystem, T: VfsFileSystem>(
    fs: &F,
    stage: &T,
    path: &str,
    target: &str,
    mut writer: Cursor<T::File>,
    limits: &SandboxLimits,
) -> io::Result<(WorkloadManifest, WorkloadMember)> {
    let mut reader =
        Cursor::new(regular(fs, path)?).take(limits.max_unpack_bytes.saturating_add(1));
    io::copy(&mut reader, &mut writer)?;
    writer.flush()?;
    drop(writer);
    let descriptor = digest(regular(stage, target)?, limits.max_unpack_bytes)?;
    let empty_manifest = WorkloadManifest {
        sandboxfile_sha256: String::new(),
        startup: Vec::new(),
        service_port: None,
        guest: None,
        worker: None,
    };
    Ok((empty_manifest, descriptor))
}

fn forward_archive<F: VfsFileSystem, T: VfsFileSystem>(
    fs: &F,
    stage: &T,
    path: &str,
    target: &str,
    mut writer: Cursor<T::File>,
    limits: &SandboxLimits,
) -> io::Result<(WorkloadManifest, WorkloadMember)> {
    let mut reader =
        Cursor::new(regular(fs, path)?).take(limits.max_unpack_bytes.saturating_add(1));
    io::copy(&mut reader, &mut writer)?;
    writer.flush()?;
    drop(writer);
    let descriptor = digest(regular(stage, target)?, limits.max_unpack_bytes)?;
    let recipe = program_archive_recipe(Cursor::new(regular(stage, target)?), limits)?;
    Ok((manifest(&recipe, None)?, descriptor))
}

fn program_archive_recipe(reader: impl Read, limits: &SandboxLimits) -> io::Result<Vec<u8>> {
    let mut tar = tar::Archive::new(GzDecoder::new(reader));
    let mut recipe = None;
    let mut budget = Budget {
        bytes: limits.max_unpack_bytes,
        entries: limits.max_unpack_entries,
        path_bytes: limits.max_unpack_path_bytes,
    };
    for item in tar.entries()? {
        let entry = item?;
        budget.entries = budget
            .entries
            .checked_sub(1)
            .ok_or_else(|| invalid("too many archive files"))?;
        budget.bytes = budget
            .bytes
            .checked_sub(entry.size())
            .ok_or_else(|| invalid("the archive exceeds the upload limit"))?;
        let name = entry.path()?;
        if name.as_os_str().as_encoded_bytes().len() > budget.path_bytes {
            return Err(invalid("an archive path exceeds the upload limit"));
        }
        if name.as_ref() == Path::new("Sandboxfile") {
            if recipe.is_some() || !entry.header().entry_type().is_file() {
                return Err(invalid("the archive needs one regular Sandboxfile"));
            }
            recipe = Some(bounded_text(entry, BuildLimits::default().max_file_bytes)?);
        }
    }
    recipe.ok_or_else(|| invalid("the archive has no Sandboxfile"))
}

pub(super) fn program_runtime<F: VfsFileSystem>(
    fs: &F,
    source: &Path,
    limits: &SandboxLimits,
) -> io::Result<crate::shared::guest_deploy::ProgramRuntimeRequirements> {
    let root = source_path(source)?;
    let recipe = if fs.stat(&root).map_err(io::Error::other)?.file_type == VfsFileType::Directory {
        let path = format!("{}/Sandboxfile", root.trim_end_matches('/'));
        read_text(fs, &path, BuildLimits::default().max_file_bytes)?
    } else {
        let file = Cursor::new(regular(fs, &root)?).take(limits.max_unpack_bytes);
        program_archive_recipe(file, limits)?
    };
    crate::shared::guest_deploy::ProgramRuntimeRequirements::from_recipe(&recipe)
        .map_err(io::Error::other)
}

#[derive(serde::Deserialize)]
struct ProgramBuild {
    arch: GuestArch,
}

pub(super) fn project_guest<F: VfsFileSystem>(
    fs: &F,
    input: PathBuf,
    target: GuestArch,
) -> io::Result<(DeployInput, Option<PathBuf>)> {
    let root = source_path(&input)?;
    if fs.stat(&root).map_err(io::Error::other)?.file_type != VfsFileType::Directory
        || !fs
            .exists(&source_path(&input.join("Kernelfile"))?)
            .map_err(io::Error::other)?
    {
        return Ok((DeployInput::ProjectOrArchive(input), None));
    }
    let builds = input.join("builds");
    let disk = builds.join("guest.ext4");
    let kernel = match target {
        GuestArch::X86_64 => builds.join("amd64/vmlinux"),
        GuestArch::Aarch64 => builds.join("arm64/Image"),
    };
    let available = fs.exists(&source_path(&disk)?).map_err(io::Error::other)?
        && fs
            .exists(&source_path(&kernel)?)
            .map_err(io::Error::other)?;
    Ok((
        DeployInput::Guest {
            disk,
            kernel,
            recipe: Some(input.join("Sandboxfile")),
        },
        (!available).then_some(input),
    ))
}

pub(super) fn program_arch<F: VfsFileSystem>(
    fs: &F,
    path: &Path,
    limits: &SandboxLimits,
) -> io::Result<Option<GuestArch>> {
    let path = source_path(path)?;
    let meta = fs.stat(&path).map_err(io::Error::other)?;
    if meta.file_type == VfsFileType::Directory {
        return Ok(None);
    }
    if meta.size == 0 || meta.size > limits.max_unpack_bytes {
        return Err(invalid(
            "the program archive length is outside the configured limit",
        ));
    }
    let reader = Cursor::new(regular(fs, &path)?).take(meta.size);
    let mut archive = tar::Archive::new(GzDecoder::new(reader));
    let mut budget = Budget {
        entries: limits.max_unpack_entries,
        bytes: limits.max_unpack_bytes,
        path_bytes: limits.max_unpack_path_bytes,
    };
    for item in archive.entries()?.raw(true) {
        let entry = item?;
        budget.entries = budget
            .entries
            .checked_sub(1)
            .ok_or_else(|| invalid("too many archive files"))?;
        budget.bytes = budget
            .bytes
            .checked_sub(entry.size())
            .ok_or_else(|| invalid("the program archive exceeds its size limit"))?;
        let name = entry.path()?;
        if name.as_os_str().as_encoded_bytes().len() > budget.path_bytes {
            return Err(invalid("an archive path exceeds the upload limit"));
        }
        if name.as_ref() == Path::new("manifest.json") {
            if !entry.header().entry_type().is_file() {
                return Err(invalid(
                    "use a regular manifest.json in the program archive",
                ));
            }
            let data = bounded_text(entry, BuildLimits::default().max_file_bytes)?;
            let metadata: ProgramBuild = serde_json::from_slice(&data).map_err(io::Error::other)?;
            return Ok(Some(metadata.arch));
        }
    }
    Err(invalid(
        "the prebuilt program archive needs a manifest.json with its guest architecture",
    ))
}

pub(super) fn preset_manifest<F: VfsFileSystem>(
    fs: &F,
    project: &Path,
    member: &str,
) -> io::Result<Vec<u8>> {
    let file = source_path(&project.join(member))?;
    read_text(fs, &file, BuildLimits::default().max_file_bytes)
}

pub(super) fn preset_base<F: VfsFileSystem>(fs: &F, project: &Path) -> io::Result<Option<String>> {
    use crate::shared::sandboxfile::{BaseRef, Sandboxfile, StepKind};
    use crate::shared::spec::ImageRef;
    let root = source_path(project)?;
    let metadata = fs.stat(&root).map_err(io::Error::other)?;
    if metadata.file_type != VfsFileType::Directory {
        return Ok(None);
    }
    let file = source_path(&project.join("Sandboxfile"))?;
    if !fs.exists(&file).map_err(io::Error::other)? {
        return Ok(None);
    }
    let bytes = read_text(fs, &file, BuildLimits::default().max_file_bytes)?;
    let content = std::str::from_utf8(&bytes).map_err(io::Error::other)?;
    let recipe = Sandboxfile::parse(content).map_err(io::Error::other)?;
    let base = match recipe.steps.first().map(|step| &step.kind) {
        Some(StepKind::From(BaseRef::Preset(base))) => base,
        Some(StepKind::From(BaseRef::Image(ImageRef::Tag(base))))
            if base.starts_with("ewe/agent-rpc:") =>
        {
            base
        }
        _ => return Ok(None),
    };
    if recipe.steps.len() != 1 {
        return Err(invalid(
            "a preset service recipe uses its catalog startup and authored manifest",
        ));
    }
    Ok(Some(base.clone()))
}
