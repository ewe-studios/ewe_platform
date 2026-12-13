//! Resolve application resource declarations for one packaging target.
#[cfg(feature = "desktop-launch")]
#[path = "desktop_launch.rs"]
mod desktop_launch;
#[cfg(feature = "mobile-launch")]
#[path = "launch/mod.rs"]
pub mod launch;
#[cfg(feature = "desktop-launch")]
pub use desktop_launch::DesktopLaunch;

#[path = "bundler.rs"]
mod bundler;
pub use bundler::{
    ProjectWorkspace, ResourceBundler, ResourceTarget, ResourceTargets, TargetBundler,
};

use crate::ResourceName;
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs, io,
    path::{Component, Path, PathBuf},
};

/// The runtime that consumes a staged resource set.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    Web,
    Apple,
    Android,
}

/// Paths that the caller passes to its packager and build system.
#[derive(Debug)]
pub struct Staged {
    pub directory: PathBuf,
    pub names: Vec<String>,
    pub inputs: BTreeSet<PathBuf>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    #[serde(default)]
    targets: Vec<ResourceTarget>,
    #[serde(default)]
    web: bundler::Settings,
    #[serde(default)]
    android: bundler::Settings,
    #[serde(default, alias = "apple")]
    ios: bundler::Settings,
    #[serde(default)]
    desktop: bundler::Settings,
    #[serde(default)]
    resource: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    name: String,
    path: Option<PathBuf>,
    generated: Option<PathBuf>,
    #[serde(default)]
    targets: Vec<ResourceTarget>,
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}
pub(crate) fn checked_source(root: &Path, relative: &Path) -> io::Result<PathBuf> {
    if relative.as_os_str().is_empty()
        || !relative
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
    {
        return Err(invalid(format!(
            "Expected a package-relative resource source: {}",
            relative.display()
        )));
    }
    let full = root.join(relative);
    let path = full.canonicalize().map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("Resource source {}: {error}", full.display()),
        )
    })?;
    if !path.starts_with(root.canonicalize()?) {
        return Err(invalid(format!(
            "Resource source escapes its directory: {}",
            full.display()
        )));
    }
    Ok(path)
}

#[derive(Default)]
struct Inputs {
    files: BTreeMap<String, PathBuf>,
    paths: BTreeSet<PathBuf>,
    portable: BTreeMap<String, (String, bool)>,
}
impl Inputs {
    fn add(&mut self, name: &str, path: &Path) -> io::Result<()> {
        ResourceName::new(name).map_err(invalid_name)?;
        self.paths.insert(path.to_owned());
        let info = fs::symlink_metadata(path)?;
        if info.is_symlink() {
            return Err(invalid(format!(
                "Resource {name} contains a symbolic link: {}",
                path.display()
            )));
        }
        let mut prefix = String::new();
        for part in name.split('/') {
            if !prefix.is_empty() {
                prefix.push('/');
            }
            prefix.push_str(part);
            let is_dir = prefix != name || info.is_dir();
            let key = prefix.to_lowercase();
            if let Some((previous, was_dir)) = self.portable.get(&key) {
                if previous != &prefix || !was_dir || !is_dir {
                    return Err(invalid(format!(
                        "Resource {name} conflicts with {previous}"
                    )));
                }
            } else {
                self.portable.insert(key, (prefix.clone(), is_dir));
            }
        }
        if info.is_dir() {
            for item in fs::read_dir(path)? {
                let item = item?;
                let part = item
                    .file_name()
                    .into_string()
                    .map_err(|_| invalid(format!("Resource {name} has a non-Unicode file name")))?;
                self.add(&format!("{name}/{part}"), &item.path())?;
            }
        } else if info.is_file() {
            self.files.insert(name.to_owned(), path.to_owned());
        } else {
            return Err(invalid(format!(
                "Unsupported resource {name}: {}",
                path.display()
            )));
        }
        Ok(())
    }
}
fn invalid_name(error: crate::InvalidName) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, error)
}

const INDEX: &str = ".ewe-resource-index";
const INDEX_TARGET: &str = ".ewe-resource-target=";
const BACKUP_MARKER: &str = ".ewe-resource-backup";
const BACKUP_CONTENTS: &str = "previous";
fn preserve_user_files(
    root: &Path,
    relative: &Path,
    stage: &Path,
    managed: &BTreeSet<String>,
    expected: &Inputs,
) -> io::Result<()> {
    for item in fs::read_dir(root.join(relative))? {
        let item = item?;
        let name = relative.join(item.file_name());
        if name == Path::new(INDEX) {
            continue;
        }
        let logical = name
            .to_str()
            .ok_or_else(|| invalid("Non-Unicode destination path"))?
            .replace('\\', "/");
        let file_type = item.file_type()?;
        if managed.contains(&logical) && file_type.is_file() {
            continue;
        }
        let output = stage.join(&name);
        if file_type.is_dir() {
            let owned = managed.contains(&format!("{logical}/"));
            if !owned {
                if let Some((spelling, is_directory)) =
                    expected.portable.get(&logical.to_lowercase())
                {
                    if spelling != &logical || !is_directory {
                        return Err(invalid(format!(
                            "Resource {spelling} conflicts with user directory {logical}"
                        )));
                    }
                }
                fs::create_dir_all(&output)?;
            }
            preserve_user_files(root, &name, stage, managed, expected)?;
        } else {
            if expected.portable.contains_key(&logical.to_lowercase()) {
                return Err(invalid(format!(
                    "Resource {logical} would replace a user file"
                )));
            }
            if !file_type.is_file() {
                return Err(invalid(format!(
                    "Cannot replace destination containing special file {logical}"
                )));
            }
            fs::create_dir_all(output.parent().ok_or_else(|| invalid(&logical))?)?;
            fs::copy(item.path(), output)?;
        }
    }
    Ok(())
}

/// Stage a complete set in the destination. Preserve other files in that directory.
///
/// Replacement uses atomic directory exchange when the file system supports it.
/// Otherwise, replacement uses a backup directory and two renames.
///
/// # Errors
/// Returns an error for invalid declarations, conflicting names, or failed file operations.
pub fn stage(
    manifest: &Path,
    generated: &Path,
    target: Target,
    destination: &Path,
) -> io::Result<Staged> {
    stage_in(manifest, generated, target, destination, None, &[])
}

fn resolve_destination(destination: &Path) -> io::Result<PathBuf> {
    let destination_path = std::path::absolute(destination)?;
    let existing = destination_path
        .ancestors()
        .find(|path| path.exists())
        .ok_or_else(|| {
            invalid(format!(
                "Cannot resolve destination {}",
                destination.display()
            ))
        })?;
    let suffix = destination_path
        .strip_prefix(existing)
        .map_err(|e| invalid(e.to_string()))?;
    if suffix.components().any(|part| part == Component::ParentDir) {
        return Err(invalid(format!(
            "Resource destination contains an unresolved parent path: {}",
            destination.display()
        )));
    }
    Ok(existing.canonicalize()?.join(suffix))
}

fn stage_in(
    manifest: &Path,
    generated: &Path,
    target: Target,
    destination: &Path,
    payload: Option<&ResourceName>,
    outputs: &[(String, PathBuf)],
) -> io::Result<Staged> {
    let manifest = manifest.canonicalize()?;
    let declarations = read_manifest(&manifest)?;
    StageRequest {
        manifest: &manifest,
        declarations: &declarations,
        generated_root: generated,
        target: target.into(),
        payload,
        outputs,
        registered: &BTreeMap::new(),
        claim_target: false,
    }
    .stage(destination)
}

fn read_manifest(manifest: &Path) -> io::Result<Manifest> {
    toml::from_str(&fs::read_to_string(manifest)?)
        .map_err(|e| invalid(format!("{}: {e}", manifest.display())))
}

struct StageRequest<'a> {
    manifest: &'a Path,
    declarations: &'a Manifest,
    generated_root: &'a Path,
    target: ResourceTarget,
    payload: Option<&'a ResourceName>,
    outputs: &'a [(String, PathBuf)],
    registered: &'a BTreeMap<ResourceName, Vec<u8>>,
    claim_target: bool,
}

impl StageRequest<'_> {
    fn stage(&self, destination: &Path) -> io::Result<Staged> {
        let &Self {
            manifest,
            generated_root,
            payload,
            outputs,
            registered,
            ..
        } = self;
        let resolved_destination = resolve_destination(destination)?;
        if manifest.starts_with(&resolved_destination) {
            return Err(invalid(format!(
                "Resource destination {} contains the manifest",
                destination.display()
            )));
        }
        let mut inputs = Inputs::default();
        inputs.paths.insert(manifest.to_owned());
        let mut names = BTreeSet::new();
        for (name, path) in outputs {
            let src = checked_source(generated_root, path)?;
            check_overlap(name, &src, &resolved_destination)?;
            inputs.add(&self.output_name(name), &src)?;
            names.insert(name.clone());
        }
        let temporary = if registered.is_empty() {
            None
        } else {
            Some(tempfile::tempdir()?)
        };
        let mut inline = BTreeMap::new();
        if let Some(temporary) = &temporary {
            for (index, (name, bytes)) in registered.iter().enumerate() {
                let path = temporary.path().join(index.to_string());
                fs::write(&path, bytes)?;
                inline.insert(Path::new(name.as_str()), path);
            }
        }
        self.add_declarations(
            &mut inputs,
            names,
            inline,
            destination,
            &resolved_destination,
        )?;
        if let Some(temporary) = &temporary {
            inputs
                .paths
                .retain(|path| !path.starts_with(temporary.path()));
        }
        if let Some(payload) = payload {
            inputs
                .portable
                .entry(payload.as_str().to_lowercase())
                .or_insert_with(|| (payload.as_str().into(), true));
        }
        publish(&inputs, destination, Some((self.target, self.claim_target))).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!(
                    "Cannot publish resources to {}: {error}",
                    destination.display()
                ),
            )
        })?;
        let prefix = payload.map_or(String::new(), |base| format!("{}/", base.as_str()));
        Ok(Staged {
            directory: destination.join(&prefix),
            names: inputs
                .files
                .into_keys()
                .map(|name| name[prefix.len()..].to_owned())
                .collect(),
            inputs: inputs.paths,
        })
    }

    fn output_name(&self, name: &str) -> String {
        self.payload.map_or_else(
            || name.to_owned(),
            |base| format!("{}/{name}", base.as_str()),
        )
    }

    fn add_declarations(
        &self,
        inputs: &mut Inputs,
        mut names: BTreeSet<String>,
        inline: BTreeMap<&Path, PathBuf>,
        destination: &Path,
        resolved_destination: &Path,
    ) -> io::Result<()> {
        let manifest = self.manifest;
        let parent = manifest
            .parent()
            .ok_or_else(|| invalid("Resource manifest needs a directory"))?;
        let mut used_inline = BTreeSet::new();
        for entry in &self.declarations.resource {
            if let Some(generated) = entry
                .generated
                .as_deref()
                .filter(|path| inline.contains_key(path))
            {
                used_inline.insert(generated);
            }
            if !entry.targets.is_empty() && !entry.targets.contains(&self.target) {
                continue;
            }
            if !names.insert(entry.name.clone()) {
                return Err(invalid(format!("Duplicate resource {}", entry.name)));
            }
            let src = match (&entry.path, &entry.generated) {
                (Some(path), None) => checked_source(parent, path),
                (None, Some(path)) => inline.get(path.as_path()).map_or_else(
                    || checked_source(self.generated_root, path),
                    |source| Ok(source.clone()),
                ),
                _ => {
                    return Err(invalid(format!(
                        "Resource {} needs one path or generated input",
                        entry.name
                    )));
                }
            }
            .map_err(|err| {
                io::Error::new(
                    err.kind(),
                    format!(
                        "Resource {} for {}: {err}",
                        entry.name,
                        destination.display()
                    ),
                )
            })?;
            check_overlap(&entry.name, &src, resolved_destination)?;
            let name = self.output_name(&entry.name);
            inputs.add(&name, &src).map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!(
                        "Resource {} for {}: {error}",
                        entry.name,
                        destination.display()
                    ),
                )
            })?;
        }
        for (name, source) in inline {
            if !used_inline.contains(name) {
                let name = self.output_name(
                    name.to_str()
                        .ok_or_else(|| invalid("Non-Unicode generated resource name"))?,
                );
                inputs.add(&name, &source)?;
            }
        }
        Ok(())
    }
}

fn check_overlap(name: &str, source: &Path, destination: &Path) -> io::Result<()> {
    if source.starts_with(destination) || destination.starts_with(source) {
        return Err(invalid(format!(
            "Resource {name} overlaps destination {}",
            destination.display()
        )));
    }
    Ok(())
}

pub(crate) fn same_file(first: &Path, second: &Path) -> io::Result<bool> {
    use std::io::BufRead;
    let meta = match fs::metadata(second) {
        Ok(meta) => meta,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    let source = fs::metadata(first)?;
    if !meta.is_file() || source.len() != meta.len() || source.permissions() != meta.permissions() {
        return Ok(false);
    }
    let mut a = io::BufReader::new(fs::File::open(first)?);
    let mut b = io::BufReader::new(fs::File::open(second)?);
    loop {
        let left = a.fill_buf()?;
        let right = b.fill_buf()?;
        let count = left.len().min(right.len());
        if count == 0 {
            return Ok(left.is_empty() && right.is_empty());
        }
        if left[..count] != right[..count] {
            return Ok(false);
        }
        a.consume(count);
        b.consume(count);
    }
}

fn recover_previous(dest: &Path, backup: &Path) -> io::Result<()> {
    let metadata = match fs::symlink_metadata(backup) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if metadata.is_dir() {
        if fs::symlink_metadata(backup.join(BACKUP_MARKER)).is_ok_and(|entry| entry.is_file()) {
            let previous = backup.join(BACKUP_CONTENTS);
            if previous.exists() {
                if !dest.exists() {
                    fs::rename(previous, dest)?;
                } else if !dest.join(INDEX).is_file() {
                    return Err(invalid(format!(
                        "Cannot replace unmanaged destination {} while its backup exists",
                        dest.display()
                    )));
                }
            }
            return fs::remove_dir_all(backup);
        }
        if fs::symlink_metadata(backup.join(INDEX)).is_ok_and(|entry| entry.is_file()) {
            return if dest.exists() {
                fs::remove_dir_all(backup)
            } else {
                fs::rename(backup, dest)
            };
        }
    }
    Err(invalid(format!(
        "Resource backup path contains user files: {}",
        backup.display()
    )))
}

fn prepare_backup(backup: &Path) -> io::Result<()> {
    let parent = backup
        .parent()
        .ok_or_else(|| invalid("Resource backup needs a parent"))?;
    let prepared = tempfile::tempdir_in(parent)?;
    fs::write(prepared.path().join(BACKUP_MARKER), [])?;
    // Install the marked backup under the publication lock.
    #[cfg(any(target_vendor = "apple", target_os = "linux", target_os = "android"))]
    {
        use rustix::fs::{renameat_with, RenameFlags, CWD};
        match renameat_with(CWD, prepared.path(), CWD, backup, RenameFlags::NOREPLACE) {
            Ok(()) => return Ok(()),
            Err(error) if io::Error::from(error).kind() == io::ErrorKind::Unsupported => {}
            Err(error) => return Err(error.into()),
        }
    }
    match fs::symlink_metadata(backup) {
        Ok(_) => {
            return Err(invalid(format!(
                "Resource backup path already exists: {}",
                backup.display()
            )));
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    fs::rename(prepared.path(), backup)
}

fn publish_with_backup(stage: &Path, dest: &Path, backup: &Path) -> io::Result<()> {
    prepare_backup(backup)?;
    if let Err(error) = fs::rename(dest, backup.join(BACKUP_CONTENTS)) {
        recover_previous(dest, backup)?;
        return Err(error);
    }
    if let Err(error) = fs::rename(stage, dest) {
        return match recover_previous(dest, backup) {
            Ok(()) => Err(error),
            Err(rollback) => Err(io::Error::new(
                error.kind(),
                format!(
                    "Cannot install staged resources: {error}. Cannot restore backup: {rollback}"
                ),
            )),
        };
    }
    fs::remove_dir_all(backup)
}

fn read_index(
    dest: &Path,
    requested: Option<&str>,
) -> io::Result<(Option<String>, BTreeSet<String>)> {
    let list = match fs::read_to_string(dest.join(INDEX)) {
        Ok(list) => list,
        Err(err) if err.kind() == io::ErrorKind::NotFound => String::new(),
        Err(err) => return Err(err),
    };
    let mut entries = list.lines().peekable();
    let owner = entries
        .peek()
        .and_then(|line| line.strip_prefix(INDEX_TARGET))
        .map(str::to_owned);
    if let Some(previous) = &owner {
        if requested.is_some_and(|target| target != previous.as_str()) {
            return Err(invalid(format!(
                "Resource destination {} belongs to target {previous}",
                dest.display()
            )));
        }
        let _ = entries.next();
    }
    Ok((owner, entries.map(str::to_owned).collect()))
}

fn publish(inputs: &Inputs, dest: &Path, target: Option<(ResourceTarget, bool)>) -> io::Result<()> {
    let parent = dest
        .parent()
        .ok_or_else(|| invalid("Resource destination needs a parent"))?;
    let name = dest
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| invalid("Invalid destination name"))?;
    fs::create_dir_all(parent)?;
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(parent.join(format!(".{name}.ewe-resources.lock")))?;
    lock.lock()?;
    if fs::symlink_metadata(dest).is_ok_and(|meta| meta.is_symlink()) {
        return Err(invalid(format!(
            "Resource destination is a symbolic link: {}",
            dest.display()
        )));
    }
    let backup = parent.join(format!(".{name}.ewe-resources.previous"));
    recover_previous(dest, &backup)?;
    let stage = tempfile::tempdir_in(parent)?;
    let requested = target.map(|(target, _claim)| target.directory());
    let mut owner = target.and_then(|(target, claim)| claim.then(|| target.directory().to_owned()));
    if dest.exists() {
        let (previous, managed) = read_index(dest, requested)?;
        owner = previous.or(owner);
        preserve_user_files(dest, Path::new(""), stage.path(), &managed, inputs)?;
    }
    let mut index = BTreeSet::new();
    for (logical, is_directory) in inputs.portable.values() {
        if *is_directory {
            let path = stage.path().join(logical);
            if !path.exists() {
                fs::create_dir_all(path)?;
                index.insert(format!("{logical}/"));
            }
        }
    }
    for (name, source) in &inputs.files {
        index.insert(name.clone());
        let file = stage.path().join(name);
        fs::create_dir_all(file.parent().ok_or_else(|| invalid(name))?)?;
        fs::copy(source, &file).map_err(|e| {
            io::Error::new(
                e.kind(),
                format!("Resource {name} for {}: {e}", dest.display()),
            )
        })?;
    }
    let marker = owner.map(|name| format!("{INDEX_TARGET}{name}"));
    let contents = marker
        .into_iter()
        .chain(index)
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(stage.path().join(INDEX), contents)?;
    let mut unchanged = same_file(&stage.path().join(INDEX), &dest.join(INDEX))?;
    if unchanged {
        for (name, is_directory) in inputs.portable.values() {
            let path = dest.join(name);
            let matches = if *is_directory {
                path.is_dir()
            } else {
                same_file(&stage.path().join(name), &path)?
            };
            if !matches {
                unchanged = false;
                break;
            }
        }
    }
    if unchanged {
        return stage.close();
    }
    if !dest.exists() {
        return fs::rename(stage.path(), dest);
    }
    #[cfg(any(target_vendor = "apple", target_os = "linux", target_os = "android"))]
    {
        use rustix::fs::{renameat_with, RenameFlags, CWD};
        match renameat_with(CWD, stage.path(), CWD, dest, RenameFlags::EXCHANGE) {
            Ok(()) => return stage.close(),
            Err(error) if io::Error::from(error).kind() == io::ErrorKind::Unsupported => {}
            Err(error) => return Err(error.into()),
        }
    }
    publish_with_backup(stage.path(), dest, &backup)
}

/// Stage the current package after its build script finishes generating inputs.
///
/// # Errors
/// Returns an error when Cargo variables or resource inputs are missing.
pub fn stage_from_cargo() -> io::Result<Staged> {
    stage_outputs(&[], true)
}

pub(crate) fn stage_outputs(
    outputs: &[(String, PathBuf)],
    publish_dev_preview: bool,
) -> io::Result<Staged> {
    for key in [
        "EWE_RESOURCE_TARGET",
        "EWE_RESOURCE_DEST",
        "EWE_RESOURCE_PAYLOAD",
        "EWE_RESOURCE_RECEIPT",
        "CARGO_TARGET_DIR",
    ] {
        println!("cargo:rerun-if-env-changed={key}");
    }
    let var = |key| {
        env::var_os(key)
            .map(PathBuf::from)
            .ok_or_else(|| invalid(format!("Cargo did not set {key}")))
    };
    let package = var("CARGO_MANIFEST_DIR")?;
    let generated = var("OUT_DIR")?;
    let target = match env::var("EWE_RESOURCE_TARGET") {
        Ok(value) => match value.as_str() {
            "apple" => Target::Apple,
            "android" => Target::Android,
            "web" => Target::Web,
            other => return Err(invalid(format!("Unknown resource target {other}"))),
        },
        Err(env::VarError::NotPresent) => match env::var("CARGO_CFG_TARGET_OS")
            .map_err(|e| invalid(e.to_string()))?
            .as_str()
        {
            "ios" | "tvos" | "watchos" | "visionos" => Target::Apple,
            "android" => Target::Android,
            _ => Target::Web,
        },
        Err(error) => return Err(invalid(error.to_string())),
    };
    let dest =
        env::var_os("EWE_RESOURCE_DEST").map_or_else(|| generated.join("resources"), PathBuf::from);
    let payload = match env::var("EWE_RESOURCE_PAYLOAD") {
        Ok(name) => Some(ResourceName::new(&name).map_err(invalid_name)?),
        Err(env::VarError::NotPresent) => None,
        Err(error) => return Err(invalid(error.to_string())),
    };
    if payload.is_some() && env::var_os("EWE_RESOURCE_DEST").is_none() {
        return Err(invalid("A package payload needs EWE_RESOURCE_DEST"));
    }
    let staged = stage_in(
        &package.join("resources.toml"),
        &generated,
        target,
        &dest,
        payload.as_ref(),
        outputs,
    )?;
    if publish_dev_preview && target == Target::Web && env::var_os("EWE_RESOURCE_DEST").is_none() {
        let profile = generated
            .ancestors()
            .find(|path| path.file_name() == Some(std::ffi::OsStr::new("build")))
            .and_then(Path::parent)
            .ok_or_else(|| {
                invalid(format!(
                    "Cannot locate the profile directory from {}",
                    generated.display()
                ))
            })?;
        let public = profile.join("public").join(var("CARGO_PKG_NAME")?);
        stage_in(
            &package.join("resources.toml"),
            &generated,
            target,
            &public,
            None,
            outputs,
        )?;
    }
    emit_cargo(&generated, &dest, &staged, true)?;
    if let Some(receipt) = env::var_os("EWE_RESOURCE_RECEIPT") {
        if !matches!(target, Target::Android | Target::Apple) {
            return Err(invalid("A resource receipt needs one mobile target"));
        }
        bundler::write_receipt(Path::new(&receipt), &staged)?;
    }
    Ok(staged)
}

fn emit_cargo(generated: &Path, dest: &Path, staged: &Staged, provider: bool) -> io::Result<()> {
    println!("cargo:rerun-if-changed={}", dest.join(INDEX).display());
    for path in &staged.inputs {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    for name in &staged.names {
        println!(
            "cargo:rerun-if-changed={}",
            staged.directory.join(name).display()
        );
    }
    if !provider {
        return Ok(());
    }
    write_provider(generated, staged)?;
    let names = generated.join("ewe-resource-names");
    let content = staged.names.join("\n");
    let unchanged = match fs::metadata(&names) {
        Ok(meta) => meta.len() == content.len() as u64 && fs::read(&names)? == content.as_bytes(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => false,
        Err(error) => return Err(error),
    };
    if !unchanged {
        fs::write(&names, content)?;
    }
    println!("cargo:rustc-env=EWE_RESOURCE_NAMES={}", names.display());
    println!(
        "cargo:rustc-env=EWE_STAGED_RESOURCES={}",
        staged.directory.display()
    );
    Ok(())
}

/// Emit a sorted lookup table. Cargo selects the consuming crate's build mode.
fn write_provider(generated: &Path, staged: &Staged) -> io::Result<()> {
    use std::fmt::Write;
    let mut names: Vec<_> = staged.names.iter().collect();
    names.sort_unstable();
    let mut table = String::from("&[\n");
    for name in names {
        let input = staged.directory.join(name);
        let input = input
            .to_str()
            .ok_or_else(|| invalid("Non-Unicode embedded resource path"))?;
        writeln!(table,"({name:?}, {{ #[cfg(debug_assertions)] {{ None }} #[cfg(not(debug_assertions))] {{ Some(include_bytes!({input:?}) as &'static [u8]) }} }}),")
            .map_err(io::Error::other)?;
    }
    table.push_str("]\n");
    let path = generated.join("ewe-packaged-resources.rs");
    match fs::read(&path) {
        Ok(bytes) if bytes == table.as_bytes() => Ok(()),
        Ok(_) => fs::write(path, table),
        Err(error) if error.kind() == io::ErrorKind::NotFound => fs::write(path, table),
        Err(error) => Err(error),
    }
}
