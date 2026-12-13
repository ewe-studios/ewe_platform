use super::{
    emit_cargo, invalid, invalid_name, read_manifest, resolve_destination, Manifest, StageRequest,
    Staged, Target,
};
use crate::ResourceName;
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    ffi::{OsStr, OsString},
    fs, io,
    path::{Path, PathBuf},
    process::Command,
    sync::Mutex,
};

#[derive(Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Settings {
    destination: Option<PathBuf>,
    payload: Option<String>,
}

/// A target for explicit application resource packaging.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "lowercase")]
pub enum ResourceTarget {
    Web,
    Android,
    #[serde(alias = "apple")]
    Ios,
    Desktop,
}

impl From<Target> for ResourceTarget {
    fn from(target: Target) -> Self {
        match target {
            Target::Web => Self::Web,
            Target::Android => Self::Android,
            Target::Apple => Self::Ios,
        }
    }
}

impl ResourceTarget {
    pub(super) fn directory(self) -> &'static str {
        match self {
            Self::Web => "web",
            Self::Android => "android",
            Self::Ios => "ios",
            Self::Desktop => "desktop",
        }
    }
}

/// Resource targets requested by the application build.
pub struct ResourceTargets(BTreeSet<ResourceTarget>);

impl ResourceTargets {
    /// Return whether the build requests web resources.
    #[must_use]
    pub fn web(&self) -> bool {
        self.0.contains(&ResourceTarget::Web)
    }

    /// Return whether the build requests Android resources.
    #[must_use]
    pub fn android(&self) -> bool {
        self.0.contains(&ResourceTarget::Android)
    }

    /// Return whether the build requests Apple mobile resources.
    #[must_use]
    pub fn ios(&self) -> bool {
        self.0.contains(&ResourceTarget::Ios)
    }

    /// Return whether the build requests desktop resources.
    #[must_use]
    pub fn desktop(&self) -> bool {
        self.0.contains(&ResourceTarget::Desktop)
    }
}

/// Workspace paths supplied to a Cargo build.
pub struct ProjectWorkspace {
    root: PathBuf,
}

impl ProjectWorkspace {
    /// Emit the workspace root as a compile-time environment variable.
    ///
    /// # Errors
    /// Returns an error when the variable name or workspace path cannot be emitted.
    pub fn emit_root(&self, variable: &str) -> io::Result<()> {
        emit_workspace_path(variable, &self.root)
    }

    /// Emit a path relative to the workspace. A variable of the same name overrides it.
    ///
    /// # Errors
    /// Returns an error when the variable name or path cannot be emitted.
    pub fn emit_path(&self, variable: &str, default: impl AsRef<Path>) -> io::Result<()> {
        let path = env::var_os(variable)
            .map_or_else(|| self.root.join(default), |value| self.root.join(value));
        emit_workspace_path(variable, &path)?;
        println!("cargo:rerun-if-env-changed={variable}");
        Ok(())
    }
}

fn emit_workspace_path(variable: &str, path: &Path) -> io::Result<()> {
    if variable.is_empty()
        || !variable
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    {
        return Err(invalid("Invalid workspace environment variable name"));
    }
    let path = path
        .to_str()
        .filter(|path| !path.contains(['\r', '\n']))
        .ok_or_else(|| invalid("Workspace path cannot be emitted to Cargo"))?;
    println!("cargo:rustc-env={variable}={path}");
    Ok(())
}

/// Resolve one application resource manifest before preparing target outputs.
pub struct ResourceBundler {
    path: PathBuf,
    manifest: Manifest,
    output: Option<PathBuf>,
    selected: BTreeSet<ResourceTarget>,
    generated: BTreeMap<ResourceName, Vec<u8>>,
    environment: Option<ResourceEnv>,
    destinations: Mutex<BTreeMap<ResourceTarget, Vec<PathBuf>>>,
}

struct ResourceEnv {
    target: Option<ResourceTarget>,
    destination: Option<PathBuf>,
    payload: Option<String>,
    receipt: Option<PathBuf>,
}

impl ResourceBundler {
    /// Resolve the workspace reported by Cargo for this build.
    ///
    /// # Errors
    /// Returns an error if Cargo does not report a valid workspace manifest.
    pub fn workspace(&self) -> io::Result<ProjectWorkspace> {
        let cargo =
            env::var_os("CARGO").ok_or_else(|| invalid("Cargo executable is unavailable"))?;
        let package = env::var_os("CARGO_MANIFEST_DIR")
            .map(PathBuf::from)
            .or_else(|| self.path.parent().map(Path::to_owned))
            .ok_or_else(|| invalid("Cargo package directory is unavailable"))?;
        let output = Command::new(cargo)
            .current_dir(package)
            .args(["locate-project", "--workspace", "--message-format", "plain"])
            .output()?;
        if !output.status.success() {
            return Err(io::Error::other(
                String::from_utf8_lossy(&output.stderr).into_owned(),
            ));
        }
        let stdout = String::from_utf8(output.stdout).map_err(io::Error::other)?;
        let manifest = Path::new(stdout.trim_end_matches(['\r', '\n']));
        if !manifest.is_absolute()
            || manifest.file_name() != Some(OsStr::new("Cargo.toml"))
            || stdout.trim_end_matches(['\r', '\n']).contains(['\r', '\n'])
        {
            return Err(invalid("Cargo did not report a workspace manifest"));
        }
        let root = manifest
            .parent()
            .ok_or_else(|| invalid("Workspace manifest has no directory"))?;
        println!("cargo:rerun-if-changed={}", manifest.display());
        Ok(ProjectWorkspace {
            root: root.to_owned(),
        })
    }

    /// Read a manifest. Resolve relative paths against the Cargo package or current directory.
    ///
    /// # Errors
    /// Returns an error when the file cannot be read or has invalid declarations.
    pub fn from_manifest(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        let path = match env::var_os("CARGO_MANIFEST_DIR") {
            Some(root) => PathBuf::from(root).join(path),
            None => path.to_owned(),
        };
        let path = path.canonicalize()?;
        println!("cargo:rerun-if-changed={}", path.display());
        let manifest = read_manifest(&path)?;
        Ok(Self {
            selected: manifest.targets.iter().copied().collect(),
            manifest,
            path,
            output: env::var_os("OUT_DIR").map(PathBuf::from),
            generated: BTreeMap::new(),
            environment: None,
            destinations: Mutex::default(),
        })
    }

    /// Apply resource environment values. Call again to reuse the same settings.
    ///
    /// # Errors
    /// Returns an error for an unknown target or an override without exactly one selected target.
    pub fn merge_resource_env(&mut self) -> io::Result<()> {
        if self.environment.is_some() {
            return Ok(());
        }
        for key in [
            "EWE_RESOURCE_TARGET",
            "EWE_RESOURCE_DEST",
            "EWE_RESOURCE_PAYLOAD",
            "EWE_RESOURCE_RECEIPT",
            "CARGO_TARGET_DIR",
        ] {
            println!("cargo:rerun-if-env-changed={key}");
        }
        let mut values = ResourceEnv {
            target: read_text_env("EWE_RESOURCE_TARGET")?
                .map(|value| match value.as_str() {
                    "web" => Ok(ResourceTarget::Web),
                    "android" => Ok(ResourceTarget::Android),
                    "apple" | "ios" => Ok(ResourceTarget::Ios),
                    "desktop" => Ok(ResourceTarget::Desktop),
                    _ => Err(invalid(format!("Unknown resource target {value}"))),
                })
                .transpose()?,
            destination: env::var_os("EWE_RESOURCE_DEST").map(PathBuf::from),
            payload: read_text_env("EWE_RESOURCE_PAYLOAD")?,
            receipt: env::var_os("EWE_RESOURCE_RECEIPT").map(PathBuf::from),
        };
        if values.destination.is_some() || values.payload.is_some() || values.receipt.is_some() {
            if values.target.is_none() {
                if self.selected.len() != 1 {
                    return Err(invalid(
                        "Resource environment overrides need exactly one selected target",
                    ));
                }
                values.target = self.selected.first().copied();
            }
            if values.receipt.is_some()
                && !matches!(
                    values.target,
                    Some(ResourceTarget::Android | ResourceTarget::Ios)
                )
            {
                return Err(invalid("A resource receipt needs one mobile target"));
            }
        }
        if let Some(target) = values.target {
            self.selected = BTreeSet::from([target]);
        }
        self.environment = Some(values);
        Ok(())
    }

    /// Set the requested targets explicitly after the environment overlay.
    pub fn select_targets(&mut self, targets: impl IntoIterator<Item = ResourceTarget>) {
        self.selected = targets.into_iter().collect();
    }

    /// Register a generated file or supply bytes for a matching manifest input.
    ///
    /// A manifest declaration with the same `generated` path controls its name and targets.
    /// A generated file without a declaration is available to every selected target.
    ///
    /// # Errors
    /// Returns an error for an invalid or duplicate name.
    pub fn generated(&mut self, name: &str, bytes: impl AsRef<[u8]>) -> io::Result<()> {
        let name = ResourceName::new(name).map_err(invalid_name)?;
        if self.generated.contains_key(&name) {
            return Err(invalid(format!(
                "Duplicate generated resource {}",
                name.as_str()
            )));
        }
        self.generated.insert(name, bytes.as_ref().to_vec());
        Ok(())
    }

    /// Return the targets that the build script needs to prepare.
    ///
    /// # Errors
    /// Returns an error if no target is selected.
    pub fn selected_targets(&self) -> io::Result<ResourceTargets> {
        if self.selected.is_empty() {
            return Err(invalid("Select at least one resource target"));
        }
        Ok(ResourceTargets(self.selected.clone()))
    }

    /// Prepare the selected web resource set.
    ///
    /// # Errors
    /// Returns an error if the target is absent.
    pub fn web(&self) -> io::Result<TargetBundler<'_>> {
        self.target(ResourceTarget::Web)
    }

    /// Prepare the selected Android resource set.
    ///
    /// # Errors
    /// Returns an error if the target is absent.
    pub fn android(&self) -> io::Result<TargetBundler<'_>> {
        self.target(ResourceTarget::Android)
    }

    /// Prepare the selected Apple mobile resource set.
    ///
    /// # Errors
    /// Returns an error if the target is absent.
    pub fn ios(&self) -> io::Result<TargetBundler<'_>> {
        self.target(ResourceTarget::Ios)
    }

    /// Prepare the selected desktop resource set.
    ///
    /// # Errors
    /// Returns an error if the target is absent.
    pub fn desktop(&self) -> io::Result<TargetBundler<'_>> {
        self.target(ResourceTarget::Desktop)
    }

    fn target(&self, target: ResourceTarget) -> io::Result<TargetBundler<'_>> {
        self.selected_targets()?;
        if !self.selected.contains(&target) {
            return Err(invalid(format!(
                "Resource target {} is not selected",
                target.directory()
            )));
        }
        Ok(TargetBundler {
            parent: self,
            target,
            settings: self.settings(target),
            preview: None,
        })
    }

    fn settings(&self, target: ResourceTarget) -> Settings {
        let mut settings = match target {
            ResourceTarget::Web => &self.manifest.web,
            ResourceTarget::Android => &self.manifest.android,
            ResourceTarget::Ios => &self.manifest.ios,
            ResourceTarget::Desktop => &self.manifest.desktop,
        }
        .clone();
        if let Some(values) = self
            .environment
            .as_ref()
            .filter(|v| v.target == Some(target))
        {
            if let Some(destination) = &values.destination {
                settings.destination = Some(destination.clone());
            }
            if let Some(payload) = &values.payload {
                settings.payload = Some(payload.clone());
            }
        }
        settings
    }

    fn package(&self) -> io::Result<&Path> {
        self.path
            .parent()
            .ok_or_else(|| invalid("Resource manifest needs a directory"))
    }

    fn destination(&self, target: ResourceTarget, settings: &Settings) -> io::Result<PathBuf> {
        let default = PathBuf::from("$OUT_DIR")
            .join("resources")
            .join(target.directory());
        let path = settings.destination.as_deref().unwrap_or(&default);
        if path.as_os_str().is_empty() {
            return Err(invalid("Resource destination is empty"));
        }
        if let Ok(suffix) = path.strip_prefix("$OUT_DIR") {
            let output = self
                .output
                .as_ref()
                .ok_or_else(|| invalid("Cargo did not set OUT_DIR"))?;
            return Ok(output.join(suffix));
        }
        Ok(self.package()?.join(path))
    }
}

fn read_text_env(key: &str) -> io::Result<Option<String>> {
    env::var_os(key)
        .map(|value| {
            value
                .into_string()
                .map_err(|_| invalid(format!("{key} must contain Unicode text")))
        })
        .transpose()
}

/// Stage one selected target from the application's resource set.
pub struct TargetBundler<'a> {
    parent: &'a ResourceBundler,
    target: ResourceTarget,
    settings: Settings,
    preview: Option<bool>,
}

#[cfg(all(feature = "browser-package", not(target_family = "wasm")))]
impl<'a> TargetBundler<'a> {
    /// Stage browser assets using the package's `browser.toml`.
    /// # Errors
    /// Returns an error for invalid settings, stale preparation, or staging failure.
    pub fn build_browser_from_manifest(self) -> io::Result<crate::build::Staged> {
        crate::package::stage_browser(self)
    }

    /// Produce browser files before publishing the selected web resource set.
    #[must_use]
    pub fn with_browser<'entry>(
        self,
        entry: &'entry Path,
    ) -> crate::package::WebBundler<'a, 'entry> {
        crate::package::WebBundler::new(self, entry)
    }
}

impl TargetBundler<'_> {
    /// Set the output directory for this target. A relative path starts in the package.
    #[must_use]
    pub fn with_destination(mut self, destination: impl Into<PathBuf>) -> Self {
        self.settings.destination = Some(destination.into());
        self.preview.get_or_insert(false);
        self
    }

    /// Set the relative payload path within the output directory.
    #[must_use]
    pub fn with_payload(mut self, payload: impl Into<String>) -> Self {
        self.settings.payload = Some(payload.into());
        self
    }

    /// Control publication of a web preview beside the server executable.
    #[must_use]
    pub fn with_dev_preview(mut self, enabled: bool) -> Self {
        self.preview = Some(enabled);
        self
    }

    /// Return the selected resource target.
    #[must_use]
    pub fn target(&self) -> ResourceTarget {
        self.target
    }

    /// Publish a complete resource set and return its directory.
    ///
    /// # Errors
    /// Returns an error for invalid settings, missing resources, or failed file operations.
    pub fn build(self) -> io::Result<Staged> {
        self.build_with_files(&[])
    }

    /// Stage this target with additional files from an application producer.
    ///
    /// Each pair gives a logical resource name and a file path relative to Cargo's output directory.
    /// Outside Cargo, the file path starts in the manifest directory.
    ///
    /// # Errors
    /// Returns an error if a file is missing, conflicts with another resource, or escapes its directory.
    pub fn build_with_files(self, outputs: &[(String, PathBuf)]) -> io::Result<Staged> {
        let destination = self.parent.destination(self.target, &self.settings)?;
        let payload = self
            .settings
            .payload
            .as_deref()
            .map(ResourceName::new)
            .transpose()
            .map_err(invalid_name)?;
        let package = self.parent.package()?;
        let output = self.parent.output.as_deref();
        let preview = output
            .filter(|_| {
                self.target == ResourceTarget::Web && payload.is_none() && self.has_preview()
            })
            .map(preview_directory)
            .transpose()?;
        self.reserve_destinations(&destination, preview.as_deref())?;
        let request = StageRequest {
            manifest: &self.parent.path,
            declarations: &self.parent.manifest,
            generated_root: output.unwrap_or(package),
            target: self.target,
            payload: payload.as_ref(),
            outputs,
            registered: &self.parent.generated,
            claim_target: true,
        };
        let staged = request.stage(&destination)?;
        if let Some(output) = output {
            let provider = self.target == ResourceTarget::Web || self.parent.selected.len() == 1;
            emit_cargo(output, &destination, &staged, provider)?;
            if provider && preview.is_none() {
                println!(
                    "cargo:rustc-env=EWE_LIVE_RESOURCE_ROOT={}",
                    staged.directory.display()
                );
            }
        }
        if let Some(preview) = preview {
            if resolve_destination(&preview)? != resolve_destination(&destination)? {
                request.stage(&preview)?;
            }
        }
        if let Some(receipt) = self
            .parent
            .environment
            .as_ref()
            .filter(|env| env.target == Some(self.target))
            .and_then(|env| env.receipt.as_deref())
        {
            write_receipt(receipt, &staged)?;
        }
        Ok(staged)
    }

    fn has_preview(&self) -> bool {
        self.preview.unwrap_or_else(|| {
            self.parent
                .environment
                .as_ref()
                .is_none_or(|env| env.destination.is_none())
                && self
                    .settings
                    .destination
                    .as_ref()
                    .is_none_or(|path| path.starts_with("$OUT_DIR"))
        })
    }

    fn reserve_destinations(&self, destination: &Path, preview: Option<&Path>) -> io::Result<()> {
        let requested = std::iter::once(destination)
            .chain(preview)
            .map(resolve_destination)
            .collect::<io::Result<Vec<_>>>()?;
        if let [primary, preview] = requested.as_slice() {
            if primary != preview && paths_overlap(primary, preview) {
                return Err(invalid(format!(
                    "Web destination {} overlaps the preview {}",
                    primary.display(),
                    preview.display()
                )));
            }
        }
        let mut destinations = self
            .parent
            .destinations
            .lock()
            .map_err(|_| io::Error::other("Resource destination lock is poisoned"))?;
        for (&other, recorded) in destinations.iter() {
            if other == self.target {
                continue;
            }
            for path in &requested {
                if let Some(conflict) = recorded.iter().find(|other| paths_overlap(path, other)) {
                    return Err(invalid(format!(
                        "Resource destinations for {} and {} overlap at {} and {}",
                        self.target.directory(),
                        other.directory(),
                        path.display(),
                        conflict.display()
                    )));
                }
            }
        }
        destinations.insert(self.target, requested);
        Ok(())
    }
}

fn paths_overlap(first: &Path, second: &Path) -> bool {
    if cfg!(any(windows, target_vendor = "apple")) {
        return first
            .components()
            .zip(second.components())
            .all(|(left, right)| {
                left.as_os_str().to_string_lossy().to_lowercase()
                    == right.as_os_str().to_string_lossy().to_lowercase()
            });
    }
    first.starts_with(second) || second.starts_with(first)
}

fn preview_directory(output: &Path) -> io::Result<PathBuf> {
    let profile = output
        .ancestors()
        .find(|path| path.file_name() == Some(OsStr::new("build")))
        .and_then(Path::parent)
        .ok_or_else(|| {
            invalid(format!(
                "Cannot locate the profile directory from {}",
                output.display()
            ))
        })?;
    let package: OsString =
        env::var_os("CARGO_PKG_NAME").ok_or_else(|| invalid("Cargo did not set CARGO_PKG_NAME"))?;
    Ok(profile.join("public").join(package))
}

pub(super) fn write_receipt(receipt: &Path, staged: &Staged) -> io::Result<()> {
    use std::io::Write;
    let directory = std::path::absolute(&staged.directory)?;
    let directory = directory
        .to_str()
        .ok_or_else(|| invalid("Resource directory must have a Unicode path"))?;
    #[cfg(windows)]
    let interoperable = windows_receipt_path(directory);
    #[cfg(windows)]
    let directory = interoperable.as_ref();
    let receipt = std::path::absolute(receipt)?;
    let parent = receipt
        .parent()
        .ok_or_else(|| invalid("Resource receipt needs a parent directory"))?;
    fs::create_dir_all(parent)?;
    println!("cargo:rerun-if-changed={}", receipt.display());
    println!("cargo:rerun-if-changed={directory}");
    match fs::metadata(&receipt) {
        Ok(info)
            if info.len() == directory.len() as u64
                && fs::read(&receipt)? == directory.as_bytes() =>
        {
            return Ok(());
        }
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    file.write_all(directory.as_bytes())?;
    file.persist(receipt)?;
    Ok(())
}

#[cfg(windows)]
fn windows_receipt_path(path: &str) -> std::borrow::Cow<'_, str> {
    use std::borrow::Cow;
    if let Some(network) = path.strip_prefix(r"\\?\UNC\") {
        return Cow::Owned(format!(r"\\{network}"));
    }
    if let Some(disk) = path
        .strip_prefix(r"\\?\")
        .filter(|disk| disk.as_bytes().get(1..3) == Some(br":\"))
    {
        return Cow::Borrowed(disk);
    }
    Cow::Borrowed(path)
}
