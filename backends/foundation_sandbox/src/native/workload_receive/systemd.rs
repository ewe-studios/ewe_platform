//! Unpack and activate native Linux `systemd` service workloads.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self as stdio, BufRead, BufReader, Read};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use flate2::bufread::GzDecoder;
use foundation_context::Ctx;
use foundation_installer::deploy::systemd::SystemdDeploy;
use foundation_installer::manifest::{DeploySpec, Entry, EntryName, SourceSpec, SystemdRestart};
use foundation_installer::{
    Artifact, CommandRunner, DeployTargetAdapter as _, Deployed, InstallContext, InstallerConfig,
    SystemCommandRunner,
};

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::guest_deploy::{SystemdRestartPolicy, SystemdServiceSpec};
use crate::shared::ids::SandboxId;
use crate::shared::limits::ArtifactLimits;

use super::{invalid, io};

/// Injected installer configuration and process runner for native `systemd` deployments.
#[derive(Clone)]
pub struct SystemdDeployRuntime {
    config: InstallerConfig,
    commands: Arc<dyn CommandRunner>,
}

impl SystemdDeployRuntime {
    /// Build a runtime from explicit installer configuration and process runner.
    #[must_use]
    pub fn new(config: InstallerConfig, commands: Arc<dyn CommandRunner>) -> Self {
        Self { config, commands }
    }

    /// Build the default host runtime backed by the real `systemctl` and `useradd` tools.
    #[must_use]
    pub fn host() -> Self {
        Self::new(InstallerConfig::default(), Arc::new(SystemCommandRunner))
    }

    /// Read the injected `systemd` deployment runtime from `ctx`.
    ///
    /// # Errors
    /// Returns [`SandboxError::UnsupportedCapability`] when the host has no `systemd` runtime.
    pub fn from_ctx(ctx: &Ctx) -> SandboxResult<Self> {
        ctx.get::<Self>().map(|runtime| (*runtime).clone()).ok_or_else(|| {
            SandboxError::UnsupportedCapability {
                capability: "native systemd service deployment".to_string(),
            }
            .into()
        })
    }

    /// Return the installer configuration used for paths and timeouts.
    #[must_use]
    pub fn config(&self) -> &InstallerConfig {
        &self.config
    }

    /// Build a [`foundation_installer::InstallContext`] using the caller's clock and runner.
    #[must_use]
    pub fn install_context(&self, ctx: &Ctx) -> InstallContext {
        InstallContext::new(self.config.clone(), ctx.clone())
            .with_commands(Arc::clone(&self.commands))
    }
}

/// Install the default host `systemd` runtime into `ctx` when no test runtime is present.
pub fn install_systemd_runtime(ctx: &Ctx) {
    if ctx.get::<SystemdDeployRuntime>().is_none() {
        ctx.store(SystemdDeployRuntime::host());
    }
}

/// Safely unpack a `.tar.gz` or plain `.tar` payload into `destination`.
///
/// Rejects path traversal (`..`), absolute paths, symlinks, hardlinks, duplicates,
/// and archives that exceed the configured entry or byte limits.
///
/// # Errors
/// Returns [`SandboxError::InvalidSpec`] for unsafe archive entries or [`SandboxError::Io`] on I/O failure.
pub fn unpack_archive(
    archive_path: &Path,
    destination: &Path,
    limits: &ArtifactLimits,
) -> SandboxResult<()> {
    let file = File::open(archive_path).map_err(|error| io("open systemd archive", &error))?;
    let mut buffered = BufReader::new(file);
    let prefix = buffered
        .fill_buf()
        .map_err(|error| io("inspect systemd archive header", &error))?;
    let is_gzip = prefix.len() >= 2 && prefix[0] == 0x1f && prefix[1] == 0x8b;
    let overhead = (limits.max_entries as u64)
        .saturating_mul(1024)
        .saturating_add(1024);
    let limit = limits.max_unpacked_bytes.saturating_add(overhead);
    fs::create_dir_all(destination)
        .map_err(|error| io("create systemd unpack directory", &error))?;
    if is_gzip {
        let reader = GzDecoder::new(buffered).take(limit);
        unpack_tar_stream(reader, destination, limits)
    } else {
        let reader = buffered.take(limit);
        unpack_tar_stream(reader, destination, limits)
    }
}

fn unpack_tar_stream<R: Read>(
    reader: R,
    destination: &Path,
    limits: &ArtifactLimits,
) -> SandboxResult<()> {
    let mut archive = tar::Archive::new(reader);
    let mut seen = HashSet::new();
    let mut total_bytes = 0u64;
    for next in archive
        .entries()
        .map_err(|error| io("read systemd archive", &error))?
        .raw(true)
    {
        let mut entry = next.map_err(|error| io("read systemd archive entry", &error))?;
        let raw_path = entry
            .path()
            .map_err(|error| io("read systemd archive member path", &error))?
            .into_owned();
        let clean = normalize_archive_path(&raw_path)?;
        let kind = entry.header().entry_type();
        let Some(clean) = clean else {
            if kind.is_dir() {
                continue;
            }
            return Err(invalid("the systemd archive contains an unsafe entry path").into());
        };
        let size = entry.size();
        total_bytes = total_bytes.saturating_add(size);
        if seen.len() >= limits.max_entries || total_bytes > limits.max_unpacked_bytes {
            return Err(invalid("the systemd archive exceeds the unpack limit").into());
        }
        if !seen.insert(clean.clone()) {
            return Err(invalid("the systemd archive contains a duplicate entry path").into());
        }
        let target = destination.join(&clean);
        if kind.is_dir() {
            fs::create_dir_all(&target)
                .map_err(|error| io("create unpacked systemd directory", &error))?;
            continue;
        }
        if !kind.is_file() {
            return Err(
                invalid("the systemd archive contains an unsupported entry type").into(),
            );
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| io("create unpacked systemd parent directory", &error))?;
        }
        let mut output =
            File::create(&target).map_err(|error| io("create unpacked systemd file", &error))?;
        stdio::copy(&mut entry, &mut output)
            .map_err(|error| io("write unpacked systemd file", &error))?;
        #[cfg(unix)]
        if let Ok(mode) = entry.header().mode() {
            use std::os::unix::fs::PermissionsExt as _;
            let permissions = 0o644 | (mode & 0o111);
            fs::set_permissions(&target, fs::Permissions::from_mode(permissions))
                .map_err(|error| io("set unpacked systemd file permissions", &error))?;
        }
    }
    Ok(())
}

/// Normalize a tar entry path, returning `None` for `.` and rejecting any traversal or absolute path.
pub(crate) fn normalize_archive_path(path: &Path) -> SandboxResult<Option<PathBuf>> {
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

/// Unpack a staged archive under `<install_root>/<name>/<version>/`, atomically update `current`,
/// and delegate service activation to [`SystemdDeploy`].
///
/// # Errors
/// Returns an error when validation, unpack, executable resolution, or `SystemdDeploy::apply` fails.
pub async fn unpack_and_apply(
    ctx: &Ctx,
    archive_path: &Path,
    spec: &SystemdServiceSpec,
    limits: &ArtifactLimits,
    runtime: &SystemdDeployRuntime,
) -> SandboxResult<Deployed> {
    spec.validate()?;

    let service_root = runtime.config().install_root.join(&spec.name);
    let version_dir = service_root.join(&spec.version);
    let current_link = service_root.join("current");
    let previous_target = fs::read_link(&current_link).ok();
    let unit = format!("ewe-{}.service", spec.name);
    let previous_deployed = previous_target.as_ref().and_then(|target| {
        let prev_version = target.file_name()?.to_str()?.to_string();
        let prev_exec = resolve_exec_path(target, &spec.exec_path).ok()?;
        Some(Deployed::Systemd {
            unit: unit.clone(),
            exec_path: prev_exec,
            version: prev_version,
        })
    });

    fs::create_dir_all(&service_root)
        .map_err(|error| io("create systemd service root", &error))?;
    let staging_dir = service_root.join(format!(".unpack-{}", SandboxId::generate(ctx)));
    if let Err(error) = unpack_archive(archive_path, &staging_dir, limits) {
        let _ = fs::remove_dir_all(&staging_dir);
        return Err(error);
    }

    let resolved_in_staging = resolve_staged_exec(&staging_dir, &spec.exec_path);
    if let Err(error) = resolved_in_staging {
        let _ = fs::remove_dir_all(&staging_dir);
        return Err(error);
    }

    if version_dir.exists() {
        fs::remove_dir_all(&version_dir)
            .map_err(|error| io("replace existing systemd version directory", &error))?;
    }
    fs::rename(&staging_dir, &version_dir)
        .map_err(|error| io("move unpacked systemd version into place", &error))?;

    let exec_path = resolve_exec_path(&current_link, &spec.exec_path)?;
    if !Path::new(&spec.exec_path).is_absolute() {
        let version_exec = resolve_exec_path(&version_dir, &spec.exec_path)?;
        ensure_executable(&version_exec)?;
    }

    point_current(&current_link, &version_dir)
        .map_err(|error| io("update systemd current symlink", &error))?;

    let entry = build_installer_entry(spec)?;
    let artifact = Artifact::Tool {
        path: exec_path,
        program: spec.name.clone(),
    };
    let install_ctx = runtime.install_context(ctx);
    let outcome = SystemdDeploy
        .apply(&entry, &artifact, previous_deployed.as_ref(), &install_ctx)
        .await;
    match outcome {
        Ok(deployed) => Ok(deployed),
        Err(error) => {
            if let Some(previous) = previous_target {
                let _ = point_current(&current_link, &previous);
            }
            Err(io("apply systemd service unit", &error))
        }
    }
}

fn resolve_staged_exec(staging_dir: &Path, exec_path: &str) -> SandboxResult<PathBuf> {
    let path = Path::new(exec_path);
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    let clean = normalize_archive_path(path)?
        .ok_or_else(|| invalid("exec_path must name a file inside the archive"))?;
    let target = staging_dir.join(clean);
    if !target.is_file() {
        return Err(invalid("exec_path was not found inside the unpacked archive").into());
    }
    Ok(target)
}

fn resolve_exec_path(base_dir: &Path, exec_path: &str) -> SandboxResult<PathBuf> {
    let path = Path::new(exec_path);
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    let clean = normalize_archive_path(path)?
        .ok_or_else(|| invalid("exec_path must name a file inside the archive"))?;
    Ok(base_dir.join(clean))
}

#[cfg(unix)]
fn ensure_executable(path: &Path) -> SandboxResult<()> {
    use std::os::unix::fs::PermissionsExt as _;

    let metadata =
        fs::metadata(path).map_err(|error| io("read systemd executable metadata", &error))?;
    let mode = metadata.permissions().mode();
    if mode & 0o111 == 0 {
        fs::set_permissions(path, fs::Permissions::from_mode(mode | 0o755))
            .map_err(|error| io("set systemd executable permissions", &error))?;
    }
    Ok(())
}

#[cfg(not(unix))]
fn ensure_executable(_path: &Path) -> SandboxResult<()> {
    Err(SandboxError::UnsupportedCapability {
        capability: "systemd requires a Unix host".to_string(),
    }
    .into())
}

#[cfg(unix)]
fn point_current(link: &Path, target: &Path) -> stdio::Result<()> {
    let temporary = link.with_extension("tmp");
    if temporary.exists() || temporary.symlink_metadata().is_ok() {
        fs::remove_file(&temporary)?;
    }
    std::os::unix::fs::symlink(target, &temporary)?;
    fs::rename(&temporary, link)
}

#[cfg(not(unix))]
fn point_current(_link: &Path, _target: &Path) -> stdio::Result<()> {
    Err(stdio::Error::new(
        stdio::ErrorKind::Unsupported,
        "systemd requires a Unix host",
    ))
}

fn build_installer_entry(spec: &SystemdServiceSpec) -> SandboxResult<Entry> {
    let name = EntryName::parse_at(&spec.name, "/name")
        .map_err(|error| invalid(&error.to_string()))?;
    let restart = spec.restart.map(|policy| match policy {
        SystemdRestartPolicy::No => SystemdRestart::No,
        SystemdRestartPolicy::OnSuccess => SystemdRestart::OnSuccess,
        SystemdRestartPolicy::OnFailure => SystemdRestart::OnFailure,
        SystemdRestartPolicy::Always => SystemdRestart::Always,
    });
    Ok(Entry {
        name,
        version: spec.version.clone(),
        source: SourceSpec::Url {
            url: "https://localhost/staged-workload".to_string(),
            sha256: "0".repeat(64),
        },
        deploy: DeploySpec::Systemd {
            args: spec.args.clone(),
            env: spec.env.clone(),
            user: spec.user.clone(),
            restart,
            working_dir: spec.working_dir.as_ref().map(PathBuf::from),
            supplementary_groups: spec.supplementary_groups.clone(),
            kill_mode: spec.kill_mode.clone(),
            create_home: spec.create_home,
            environment_file: spec.environment_file.as_ref().map(PathBuf::from),
        },
        proxy: None,
        probes: None,
        services: Vec::new(),
    })
}
