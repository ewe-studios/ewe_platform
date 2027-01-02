//! Check the compressed archive and the declared members through the virtual filesystem.

use std::collections::HashSet;
use std::io::{self as stdio, BufRead, BufReader, Read};
use std::path::{Component, Path, PathBuf};

use flate2::bufread::GzDecoder;
use foundation_nativeapis::shared::vfs::{OpenMode, VfsFile, VfsFileSystem};
use sha2::{Digest, Sha256};

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::guest_deploy::{WorkloadBegin, WorkloadKind, WorkloadManifest, WorkloadMember};
use crate::shared::limits::ArtifactLimits;
use crate::shared::sandboxfile::{BaseRef, Sandboxfile, StepKind};
use crate::shared::spec::GuestArch;

use super::{invalid, io, DISK, KERNEL};

pub(super) fn check_begin(
    begin: &WorkloadBegin,
    limits: &ArtifactLimits,
    require_startup: bool,
) -> SandboxResult<()> {
    let manifest = &begin.manifest;
    if begin.length == 0 || begin.length > limits.max_download_bytes {
        return Err(invalid("the workload archive length is outside the configured limit").into());
    }
    if !valid_digest(&begin.sha256) {
        return Err(invalid("the workload archive needs a valid SHA-256 digest").into());
    }
    if !matches!(begin.requirements.kind, WorkloadKind::Systemd(_))
        && !valid_digest(&manifest.sandboxfile_sha256)
    {
        return Err(invalid("the workload archive and recipe need valid SHA-256 digests").into());
    }
    if manifest.worker.is_some() || matches!(begin.requirements.kind, WorkloadKind::Worker { .. }) {
        return Err(super::worker_publication_unsupported());
    }
    if let Some(preset) = &begin.requirements.preset {
        if manifest.startup != preset.command()
            || manifest.service_port != Some(preset.startup.port)
        {
            return Err(
                invalid("the preset command and service port must match the declaration").into(),
            );
        }
    }
    match (&begin.requirements.kind, &manifest.guest) {
        (WorkloadKind::Program { .. }, None)
            if !require_startup || !manifest.startup.is_empty() =>
        {
            Ok(())
        }
        (WorkloadKind::Guest { .. }, Some(guest))
            if [&guest.disk, &guest.kernel].iter().all(|member| {
                member.length > 0
                    && member.length <= limits.max_unpacked_bytes
                    && valid_digest(&member.sha256)
            }) && guest.kernelfile_sha256.as_deref().is_none_or(valid_digest) =>
        {
            Ok(())
        }
        (WorkloadKind::Systemd(spec), None) if manifest.worker.is_none() => spec.validate(),
        _ => Err(invalid("the workload manifest does not match the requested format").into()),
    }
}

fn verify_guest_member(
    fs: &impl VfsFileSystem,
    output: (&str, &str),
    name: &str,
    data: &mut impl Read,
    size: u64,
    guest: &crate::shared::guest_deploy::GuestBundleMembers,
    limits: &ArtifactLimits,
) -> SandboxResult<()> {
    match name {
        DISK => save_member(fs, output.0, data, size, &guest.disk, limits),
        KERNEL => save_member(fs, output.1, data, size, &guest.kernel, limits),
        "Kernelfile" => {
            let expected = guest
                .kernelfile_sha256
                .as_deref()
                .ok_or_else(|| invalid("the workload did not declare a Kernelfile"))?;
            let data = small_member(data, size, limits)?;
            checksum(expected, &format!("{:x}", Sha256::digest(data)))
        }
        _ => Err(invalid("the guest bundle contains an unexpected member").into()),
    }
}

fn verify_preset_manifest(
    requirements: &crate::shared::guest_deploy::WorkloadRequirements,
    data: &mut impl Read,
    size: u64,
    limits: &ArtifactLimits,
) -> SandboxResult<()> {
    let preset = requirements.preset.as_ref().expect("preset branch");
    let bytes = small_member(data, size, limits)?;
    if crate::shared::preset_startup::PresetStartup::for_entry(&preset.entry, &bytes)?
        != preset.startup
    {
        return Err(invalid("the preset service manifest differs from preflight").into());
    }
    Ok(())
}

fn valid_digest(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

pub(super) fn checksum(expected: &str, actual: &str) -> SandboxResult<()> {
    if expected == actual {
        return Ok(());
    }
    Err(SandboxError::ArtifactHashMismatch {
        expected: expected.to_string(),
        actual: actual.to_string(),
    }
    .into())
}

pub(super) struct VfsReader<F> {
    pub(super) file: F,
    pub(super) offset: u64,
}

impl<F: VfsFile> Read for VfsReader<F> {
    fn read(&mut self, buffer: &mut [u8]) -> stdio::Result<usize> {
        let count = self
            .file
            .read_at(buffer, self.offset)
            .map_err(|error| stdio::Error::other(error.to_string()))?;
        self.offset += count as u64;
        Ok(count)
    }
}

pub(super) fn archive(
    fs: &impl VfsFileSystem,
    archive: &str,
    disk: &str,
    kernel: &str,
    begin: &WorkloadBegin,
    limits: &ArtifactLimits,
) -> SandboxResult<Option<BaseRef>> {
    if matches!(begin.requirements.kind, WorkloadKind::Systemd(_)) {
        verify_systemd_archive(fs, archive, limits)?;
        return Ok(None);
    }
    verify_standard_archive(fs, archive, disk, kernel, begin, limits).map(Some)
}

fn verify_standard_archive(
    fs: &impl VfsFileSystem,
    archive: &str,
    disk: &str,
    kernel: &str,
    begin: &WorkloadBegin,
    limits: &ArtifactLimits,
) -> SandboxResult<BaseRef> {
    let file = fs
        .open(archive, OpenMode::Read)
        .map_err(|error| io("open workload archive", &error))?;
    let limit = limits.max_tar_stream_bytes();
    let decoder = GzDecoder::new(BufReader::new(VfsReader { file, offset: 0 }));
    let mut tar = tar::Archive::new(decoder.take(limit));
    let mut seen = HashSet::new();
    let mut bytes = 0u64;
    let mut recipe = None;
    let mut bundle_manifest = false;
    let mut preset_manifest = false;
    for next in tar
        .entries()
        .map_err(|error| io("read workload archive", &error))?
        .raw(true)
    {
        let mut entry = next.map_err(|error| io("read workload archive member", &error))?;
        let name = entry
            .path()
            .map_err(|error| io("read workload member name", &error))?
            .into_owned();
        let size = entry.size();
        bytes = bytes.saturating_add(size);
        if seen.len() >= limits.max_entries || bytes > limits.max_unpacked_bytes {
            return Err(invalid("the workload archive exceeds the unpack limit").into());
        }
        if !safe_path(&name) || !seen.insert(name.clone()) {
            return Err(
                invalid("the workload archive contains an unsafe or duplicate path").into(),
            );
        }
        let kind = entry.header().entry_type();
        if kind.is_dir() && begin.manifest.guest.is_none() && begin.requirements.preset.is_none() {
            continue;
        }
        if !kind.is_file() {
            return Err(invalid("the workload archive contains an unsupported member type").into());
        }
        match name.to_str() {
            Some("Sandboxfile") => {
                let data = small_member(&mut entry, size, limits)?;
                recipe = Some(check_recipe(&data, &begin.manifest)?);
            }
            Some(member)
                if begin.requirements.preset.as_ref().is_some_and(|preset| {
                    member == crate::shared::preset_startup::project_member(&preset.entry)
                }) =>
            {
                verify_preset_manifest(&begin.requirements, &mut entry, size, limits)?;
                preset_manifest = true;
            }
            Some("manifest.json") if begin.manifest.guest.is_some() => {
                let data = small_member(&mut entry, size, limits)?;
                let found: WorkloadManifest = serde_json::from_slice(&data)
                    .map_err(|error| io("read the guest manifest", &error))?;
                if found != begin.manifest {
                    return Err(
                        invalid("the guest manifest does not match the upload header").into(),
                    );
                }
                bundle_manifest = true;
            }
            Some(name) if begin.manifest.guest.is_some() => {
                let guest = begin.manifest.guest.as_ref().expect("guest member branch");
                verify_guest_member(fs, (disk, kernel), name, &mut entry, size, guest, limits)?;
            }
            _ if begin.requirements.preset.is_some() => {
                return Err(invalid("the preset archive contains an unexpected file").into());
            }
            _ => {
                stdio::copy(&mut entry, &mut stdio::sink())
                    .map_err(|error| io("read a program archive member", &error))?;
            }
        }
    }
    let recipe =
        recipe.ok_or_else(|| invalid("the workload archive must contain a Sandboxfile"))?;
    if begin.requirements.preset.is_some() && !preset_manifest {
        return Err(invalid("the archive has no preset service manifest").into());
    }
    if let (WorkloadKind::Guest { target }, Some(guest)) =
        (&begin.requirements.kind, &begin.manifest.guest)
    {
        if !bundle_manifest
            || !seen.contains(Path::new(DISK))
            || !seen.contains(Path::new(KERNEL))
            || (guest.kernelfile_sha256.is_some() && !seen.contains(Path::new("Kernelfile")))
        {
            return Err(invalid("the guest bundle is missing a declared member").into());
        }
        check_guest_formats(fs, disk, kernel, target.arch)?;
    }
    check_trailer(tar.into_inner())?;
    Ok(recipe)
}

fn verify_systemd_archive(
    fs: &impl VfsFileSystem,
    archive: &str,
    limits: &ArtifactLimits,
) -> SandboxResult<()> {
    let file = fs
        .open(archive, OpenMode::Read)
        .map_err(|error| io("open systemd workload archive", &error))?;
    let mut buffered = BufReader::new(VfsReader { file, offset: 0 });
    let prefix = buffered
        .fill_buf()
        .map_err(|error| io("inspect systemd workload archive", &error))?;
    let is_gzip = prefix.len() >= 2 && prefix[0] == 0x1f && prefix[1] == 0x8b;
    let limit = limits.max_tar_stream_bytes();
    if is_gzip {
        let reader = GzDecoder::new(buffered).take(limit);
        verify_systemd_tar_entries(reader, limits)
    } else {
        let reader = buffered.take(limit);
        verify_systemd_tar_entries(reader, limits)
    }
}

fn verify_systemd_tar_entries<R: Read>(reader: R, limits: &ArtifactLimits) -> SandboxResult<()> {
    let mut tar = tar::Archive::new(reader);
    let mut seen = HashSet::new();
    let mut bytes = 0u64;
    for next in tar
        .entries()
        .map_err(|error| io("read systemd workload archive", &error))?
    {
        let mut entry = next.map_err(|error| io("read systemd archive member", &error))?;
        let name = entry
            .path()
            .map_err(|error| io("read systemd archive member name", &error))?
            .into_owned();
        let clean = normalize_archive_path(&name)?;
        let kind = entry.header().entry_type();
        let Some(clean) = clean else {
            if kind.is_dir() {
                continue;
            }
            return Err(
                invalid("the systemd workload archive contains an unsafe entry path").into(),
            );
        };
        let size = entry.size();
        bytes = bytes.saturating_add(size);
        if seen.len() >= limits.max_entries || bytes > limits.max_unpacked_bytes {
            return Err(invalid("the systemd workload archive exceeds the unpack limit").into());
        }
        if !seen.insert(clean) {
            return Err(
                invalid("the systemd workload archive contains a duplicate path").into(),
            );
        }
        if !kind.is_dir() && !kind.is_file() {
            return Err(
                invalid("the systemd workload archive contains an unsupported member type").into(),
            );
        }
        if kind.is_file() {
            stdio::copy(&mut entry, &mut stdio::sink())
                .map_err(|error| io("read a systemd archive member", &error))?;
        }
    }
    Ok(())
}

/// Normalize a tar entry path. Returns `None` for `.` and rejects traversal or absolute paths.
pub(super) fn normalize_archive_path(path: &Path) -> SandboxResult<Option<PathBuf>> {
    if path.as_os_str().is_empty() {
        return Err(invalid("the systemd archive contains an empty path").into());
    }
    let raw = path.to_string_lossy();
    if raw.contains('\0') || raw.contains('\\') {
        return Err(invalid("the systemd archive contains an invalid path").into());
    }
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::Normal(part) => normalized.push(part),
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(invalid("the systemd archive contains an unsafe path").into());
            }
        }
    }
    if normalized.as_os_str().is_empty() {
        return Ok(None);
    }
    Ok(Some(normalized))
}

fn check_trailer<R: BufRead>(mut tail: std::io::Take<GzDecoder<R>>) -> SandboxResult<()> {
    let mut padding = [0; 512];
    loop {
        let count = tail
            .read(&mut padding)
            .map_err(|error| io("verify the workload trailer", &error))?;
        if count == 0 {
            break;
        }
        if padding[..count].iter().any(|byte| *byte != 0) {
            return Err(invalid("the workload archive contains data after its end").into());
        }
    }
    if tail.limit() == 0
        || !tail
            .into_inner()
            .into_inner()
            .fill_buf()
            .map_err(|error| io("check the end of the compressed workload", &error))?
            .is_empty()
    {
        return Err(invalid("the compressed workload archive has excess data").into());
    }
    Ok(())
}

fn safe_path(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && path
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
}

fn small_member(
    read: &mut impl Read,
    length: u64,
    limits: &ArtifactLimits,
) -> SandboxResult<Vec<u8>> {
    if length > limits.max_error_message as u64 {
        return Err(invalid("a workload recipe or manifest exceeds the size limit").into());
    }
    let mut data = Vec::new();
    read.read_to_end(&mut data)
        .map_err(|error| io("read a workload recipe or manifest", &error))?;
    Ok(data)
}

fn check_recipe(data: &[u8], manifest: &WorkloadManifest) -> SandboxResult<BaseRef> {
    checksum(
        &manifest.sandboxfile_sha256,
        &format!("{:x}", Sha256::digest(data)),
    )?;
    let text =
        std::str::from_utf8(data).map_err(|error| io("read the workload Sandboxfile", &error))?;
    let file = Sandboxfile::parse(text)?;
    let mut command = &[][..];
    let mut port = None;
    for step in &file.steps {
        match &step.kind {
            StepKind::Cmd(argv) => command = argv,
            StepKind::Expose(value) => port = Some(value.get()),
            _ => {}
        }
    }
    if command != manifest.startup || port != manifest.service_port {
        return Err(invalid(
            "the Sandboxfile startup command or service port disagrees with the manifest",
        )
        .into());
    }
    match file.steps.into_iter().next().map(|step| step.kind) {
        Some(StepKind::From(base)) => Ok(base),
        _ => Err(invalid("the workload recipe does not declare a base").into()),
    }
}

fn save_member(
    fs: &impl VfsFileSystem,
    path: &str,
    read: &mut impl Read,
    size: u64,
    expected: &WorkloadMember,
    limits: &ArtifactLimits,
) -> SandboxResult<()> {
    if size != expected.length {
        return Err(invalid("a guest member has an incorrect length").into());
    }
    let output = fs
        .create(path, 0o600)
        .map_err(|error| io("stage a guest member", &error))?;
    let mut digest = Sha256::new();
    let mut position = 0u64;
    let mut buffer = vec![0; limits.chunk_bytes];
    loop {
        let count = read
            .read(&mut buffer)
            .map_err(|error| io("read a guest member", &error))?;
        if count == 0 {
            break;
        }
        digest.update(&buffer[..count]);
        let mut remaining = &buffer[..count];
        while !remaining.is_empty() {
            let written = output
                .write_at(remaining, position)
                .map_err(|error| io("write a guest member", &error))?;
            if written == 0 {
                return Err(invalid("the staging file stopped accepting guest bytes").into());
            }
            remaining = &remaining[written..];
            position += written as u64;
        }
    }
    if position != size {
        return Err(invalid("a guest member ended before its declared length").into());
    }
    checksum(&expected.sha256, &format!("{:x}", digest.finalize()))?;
    output
        .sync_data()
        .map_err(|error| io("sync a verified guest member", &error))
}

fn check_guest_formats(
    fs: &impl VfsFileSystem,
    disk: &str,
    kernel: &str,
    arch: GuestArch,
) -> SandboxResult<()> {
    let disk = fs
        .open(disk, OpenMode::Read)
        .map_err(|error| io("open the staged guest disk", &error))?;
    let mut ext4_magic = [0; 2];
    let count = disk
        .read_at(&mut ext4_magic, 1080)
        .map_err(|error| io("read the ext4 signature", &error))?;
    if count != ext4_magic.len() || ext4_magic != [0x53, 0xef] {
        return Err(invalid("the staged disk has no ext4 signature").into());
    }
    let kernel = fs
        .open(kernel, OpenMode::Read)
        .map_err(|error| io("open the staged guest kernel", &error))?;
    let mut header = [0; 64];
    let count = kernel
        .read_at(&mut header, 0)
        .map_err(|error| io("read the Linux kernel signature", &error))?;
    let compatible = match arch {
        GuestArch::X86_64 => header.starts_with(b"\x7fELF\x02\x01") && header[18..20] == [62, 0],
        GuestArch::Aarch64 => header[56..60] == [b'A', b'R', b'M', 0x64],
    };
    if count != header.len() || !compatible {
        return Err(
            invalid("the staged kernel format does not match the guest architecture").into(),
        );
    }
    Ok(())
}
