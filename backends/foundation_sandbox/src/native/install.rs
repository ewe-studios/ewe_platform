//! Install and check the local tools, or check a remote execution host.

#[cfg(unix)]
pub mod artifact;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) mod runtime_release;
#[cfg(target_os = "linux")]
mod system;

#[cfg(any(target_os = "linux", target_os = "macos"))]
use std::path::Path;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    all(unix, feature = "images")
))]
use std::path::PathBuf;

use foundation_tasks::{OutputStream, TaskContext, TaskEnv};

#[cfg(all(feature = "images", any(target_os = "linux", target_os = "macos")))]
use crate::native::artifacts::ArtifactStore;
use crate::native::connect::ConnectAddr;
use crate::shared::control::{SandboxProvider, SandboxRpcClient};
use crate::shared::driver::HostReport;
#[cfg(unix)]
use crate::shared::host::SandboxHost;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use crate::shared::spec::GuestArch;
use crate::shared::Secret;

type InstallResult<T = ()> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

pub use crate::shared::host::{managed_firecracker, managed_guest};

/// The tool set to prepare on a local sandbox host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallDriver {
    /// Firecracker on Linux.
    Firecracker,
    /// Libkrun on Apple Silicon or Linux.
    Krun,
    /// Docker on a host with a running Docker daemon.
    Docker,
}

/// Options for installing tools on the current host.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LocalInstall {
    /// Driver to prepare. The default uses the current host.
    pub driver: Option<InstallDriver>,
    /// Inspect the current tools without installing them.
    pub check: bool,
    /// Include the AMD64 Ubuntu Firecracker build tools.
    pub build_tools: bool,
    /// A staged release catalog and its adjacent artifacts.
    #[cfg(all(unix, feature = "images"))]
    pub release_catalog: Option<PathBuf>,
}

/// Install on the current host or check an existing execution host.
#[derive(Debug)]
pub enum InstallRequest {
    /// Local driver preparation.
    Local(LocalInstall),
    /// Check a remote execution host.
    Remote {
        /// Address of the running control plane.
        address: ConnectAddr,
        /// Address text to include in the report.
        label: String,
        /// Optional control plane credential.
        token: Option<Secret>,
    },
}

/// Install local tools or report the capabilities of a remote execution host.
///
/// The task context supplies the sandbox host and the output sink.
///
/// # Errors
/// Returns an error if acquisition, verification or a capability check fails.
pub async fn run(task: &TaskContext, request: InstallRequest) -> InstallResult {
    match request {
        InstallRequest::Remote {
            address,
            label,
            token,
        } => check_remote(task, address, &label, token).await,
        InstallRequest::Local(args) => {
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            {
                local(task, &args).await?;
                #[cfg(feature = "native-lan")]
                if !args.check {
                    super::local_tls::provision(task.context())
                        .await
                        .map_err(|error| failure(error.to_string()))?;
                }
                Ok(())
            }
            #[cfg(not(any(target_os = "linux", target_os = "macos")))]
            {
                let _ = args;
                Err(failure(format!(
                    "{} {} requires a configured execution host. Run `agent_sandbox install` on a Linux host. \
                     On that host, start `agent_sandbox serve --listen tcp:<host>:<port> --token-file <file>`. \
                     Then run `agent_sandbox install --connect tcp:<host>:<port> --token-file <file>` here.",
                    std::env::consts::OS,
                    std::env::consts::ARCH
                )))
            }
        }
    }
}

async fn check_remote(
    task: &TaskContext,
    address: ConnectAddr,
    label: &str,
    token: Option<Secret>,
) -> InstallResult {
    let ctx = task.context();
    let mut client = SandboxRpcClient::connect(
        ctx.clone(),
        address,
        crate::shared::limits::SandboxLimits::default(),
    )?;
    if let Some(token) = token {
        client = client.with_token(token);
    }
    let reports = client.probe().await?;
    message(task, format!("Execution host {label}")).await?;
    let mut usable = false;
    for report in &reports {
        usable |= report.usable;
        print_report(task, report).await?;
    }
    if usable {
        return Ok(());
    }
    Err(failure(
        "install the runtime on the remote execution host and retry",
    ))
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
async fn local(task: &TaskContext, args: &LocalInstall) -> InstallResult {
    use std::sync::Arc;

    use super::operator::package;

    let ctx = task.context();

    let (arch, selected, driver) = install_driver(args.driver, args.build_tools)?;
    message(
        task,
        format!("Execution host {} {}", std::env::consts::OS, arch.as_str()),
    )
    .await?;
    let mut host = SandboxHost::from_ctx(ctx)?;
    #[cfg(feature = "images")]
    let release_store = release_store(ctx, args).await?;
    let (files, _lock, stage) = stage_install(ctx, host.config.cache_dir.join("tools")).await?;
    #[cfg(target_os = "linux")]
    let tools = system::SystemTools::discover();

    async {
        let scoped = ctx.fork();
        scoped.store(files.clone());
        let mut config = (*host.config).clone();
        let mut errors = Vec::new();
        #[cfg(target_os = "linux")]
        if selected == InstallDriver::Firecracker {
            errors.extend(
                prepare_firecracker(task, &scoped, &host, &stage, arch, args.check, &mut config)
                    .await?,
            );
            if let Err(error) = system::linux_dependencies(
                task,
                &host,
                &stage,
                &tools,
                args.build_tools,
                args.check,
            )
            .await
            {
                errors.push(error.to_string());
            }
        }
        if !args.check {
            match install_guest(task, &files, &host, &stage, arch).await {
                Ok(Some(path))
                    if config
                        .slave_path
                        .as_ref()
                        .is_none_or(|current| current == &path.with_file_name("agent_sandbox")) =>
                {
                    config.slave_path = Some(path);
                }
                Ok(_) => {}
                Err(error) => errors.push(error.to_string()),
            }
        }
        host.config = Arc::new(config);
        scoped.store(host.clone());
        let wants_krun = args.driver.is_none() || selected == InstallDriver::Krun;
        if wants_krun {
            let installed = if args.check {
                package::use_private_runtime(&scoped).await?
            } else {
                let installed = package::install_private_runtime(&scoped, &host).await?;
                if installed {
                    package::use_private_runtime(&scoped).await?;
                    message(task, "ok: verified the private libkrun runtime").await?;
                }
                installed
            };
            if !installed && ctx.get::<package::RuntimeLocation>().is_some() && !args.check {
                errors.push("no verified libkrun firmware is available".to_string());
            }
        }
        let report = driver.probe(scoped).await;
        print_report(task, &report).await?;
        #[cfg(target_os = "linux")]
        if selected == InstallDriver::Firecracker {
            probe_firecracker_network(task, &files, &host, &stage, &tools, &mut errors).await?;
        }
        #[cfg(feature = "images")]
        if let Some(store) = release_store {
            if let Err(error) = install_release_artifacts(task, store, args, selected).await {
                errors.push(error.to_string());
            }
        }
        if !report.usable {
            errors.push(format!(
                "the {} driver has missing requirements",
                report.driver
            ));
        }
        if errors.is_empty() {
            return Ok(());
        }
        Err(failure(errors.join("\n")))
    }
    .await
}

#[cfg(all(feature = "images", any(target_os = "linux", target_os = "macos")))]
async fn release_store(
    ctx: &foundation_context::Ctx,
    args: &LocalInstall,
) -> InstallResult<Option<ArtifactStore>> {
    if !args.check
        && (args.release_catalog.is_some()
            || option_env!("FOUNDATION_SANDBOX_RELEASE_TAG").is_some()
            || super::artifacts::release::embedded_catalog().is_some())
    {
        Ok(Some(ArtifactStore::for_host(ctx.clone()).await?))
    } else {
        Ok(None)
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
async fn stage_install(
    ctx: &foundation_context::Ctx,
    tools_dir: PathBuf,
) -> InstallResult<(
    foundation_nativeapis::native::vfs::NativeFs,
    foundation_nativeapis::native::vfs::native_fs::NativeFileLock,
    PathBuf,
)> {
    use foundation_context::env::EntropySourceExt as _;

    let files = super::driver_files::files(ctx)?;
    files
        .create_directory_tree_async(tools_dir.clone(), 0o700)
        .await?;
    let lock = files
        .try_owned_lock_path_async(tools_dir.join(".lock"))
        .await?
        .ok_or_else(|| failure("another installer holds the tools lock"))?;
    let suffix: [u8; 16] = ctx.require_env()?.entropy().fill_new()?;
    let stage = files
        .canonicalize_path_async(tools_dir)
        .await?
        .join(format!(".install-{:032x}", u128::from_be_bytes(suffix)));
    let staging = files
        .create_staging_directory_async(stage.clone(), 0o700)
        .await?;
    let files = files.with_staging_lifetime(&staging);
    Ok((files, lock, stage))
}

#[cfg(all(feature = "images", any(target_os = "linux", target_os = "macos")))]
async fn install_release_artifacts(
    task: &TaskContext,
    store: ArtifactStore,
    args: &LocalInstall,
    selected: InstallDriver,
) -> InstallResult {
    use crate::native::artifacts::{kernelfile::KernelDriver, release::ReleaseSource};

    #[cfg(feature = "testing")]
    let store = match task
        .context()
        .get::<runtime_release::ReleaseEndpoints>()
        .and_then(|fixture| fixture.guest_downloads.clone())
    {
        Some(downloads) => store.with_release_root(downloads),
        None => store,
    };
    let embedded = crate::native::artifacts::release::embedded_catalog();
    let build_tag = option_env!("FOUNDATION_SANDBOX_RELEASE_TAG").map(str::to_owned);
    let embedded_tag = embedded.as_deref().and_then(|bytes| {
        serde_json::from_slice::<crate::shared::release_catalog::Catalog>(bytes)
            .ok()
            .map(|catalog| catalog.release_tag)
    });
    let source = if let Some(path) = args.release_catalog.clone() {
        ReleaseSource::Staged(path)
    } else if let Some(bytes) = embedded {
        let Some(tag) = build_tag.clone().or(embedded_tag) else {
            return Err(failure("the embedded catalog has no release tag"));
        };
        ReleaseSource::EmbeddedCatalog { tag, bytes }
    } else if let Some(tag) = build_tag.clone() {
        match store.installed_release_catalog_data(Some(&tag)).await {
            Ok((_, bytes)) => ReleaseSource::EmbeddedCatalog { tag, bytes },
            Err(_) => ReleaseSource::Published(tag),
        }
    } else {
        return Ok(());
    };
    let expected_tag = match &source {
        ReleaseSource::Staged(_) => build_tag,
        ReleaseSource::EmbeddedCatalog { tag, .. } | ReleaseSource::Published(tag) => {
            Some(tag.clone())
        }
    };
    let drivers = match (selected, args.driver) {
        (InstallDriver::Firecracker, None) => {
            &[KernelDriver::Firecracker, KernelDriver::Libkrun][..]
        }
        (InstallDriver::Firecracker, _) => &[KernelDriver::Firecracker][..],
        (InstallDriver::Krun, _) => &[KernelDriver::Libkrun][..],
        (InstallDriver::Docker, _) => {
            store
                .cache_release_catalog(&source, expected_tag.as_deref())
                .await?;
            return message(task, "ok: verified and cached the sandbox release catalog").await;
        }
    };
    store
        .install_release(&source, expected_tag.as_deref(), drivers)
        .await?;
    message(
        task,
        "ok: verified and installed the released guest and kernel assets",
    )
    .await
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn install_driver(
    driver: Option<InstallDriver>,
    build_tools: bool,
) -> InstallResult<(
    GuestArch,
    InstallDriver,
    Box<dyn crate::shared::driver::SandboxDriver>,
)> {
    let arch = match std::env::consts::ARCH {
        "aarch64" => GuestArch::Aarch64,
        "x86_64" if cfg!(target_os = "linux") => GuestArch::X86_64,
        other => {
            return Err(failure(format!(
                "no native runtime package for {} {other}",
                std::env::consts::OS
            )));
        }
    };
    let selected = driver.unwrap_or(if cfg!(target_os = "macos") {
        InstallDriver::Krun
    } else {
        InstallDriver::Firecracker
    });
    if build_tools && (selected != InstallDriver::Firecracker || arch != GuestArch::X86_64) {
        return Err(failure("Firecracker build tools require AMD64 Linux"));
    }
    let driver: Box<dyn crate::shared::driver::SandboxDriver> = match selected {
        #[cfg(all(target_os = "linux", feature = "firecracker"))]
        InstallDriver::Firecracker => {
            Box::new(crate::native::firecracker::driver::FirecrackerDriver::new())
        }
        InstallDriver::Krun => Box::new(crate::native::libkrun::LibkrunDriver::new()),
        #[cfg(feature = "docker")]
        InstallDriver::Docker => Box::new(crate::native::docker::driver::DockerDriver::new()),
        #[allow(
            unreachable_patterns,
            reason = "release builds can include both drivers"
        )]
        _ => {
            return Err(failure(format!(
                "this {} build has no {selected:?} driver",
                std::env::consts::OS
            )));
        }
    };
    Ok((arch, selected, driver))
}

#[cfg(target_os = "linux")]
async fn probe_firecracker_network(
    task: &TaskContext,
    files: &foundation_nativeapis::native::vfs::NativeFs,
    host: &SandboxHost,
    stage: &Path,
    tools: &system::SystemTools,
    errors: &mut Vec<String>,
) -> InstallResult {
    let tun = super::driver_files::device_is_openable(files, "/dev/net/tun").await;
    if tun {
        message(task, "ok: can open /dev/net/tun").await?;
    } else {
        errors.push("cannot open /dev/net/tun for reading and writing. Load the tun module and grant this user access.".to_string());
    }
    if let Some(program) = &host.config.firecracker_net_path {
        let probe_args = vec!["fc_net".to_string(), "--probe".to_string()];
        if let Err(error) = tools
            .run(task, host, stage, program.clone(), probe_args)
            .await
        {
            errors.push(format!("private user and network namespace check failed. Check the host namespace policy. {error}"));
        } else {
            message(
                task,
                "ok: can create a private network and attach a TAP device",
            )
            .await?;
        }
    } else {
        errors.push(
            "cannot find the Firecracker network helper. Install the matching Linux host package."
                .to_string(),
        );
    }
    Ok(())
}

#[cfg(target_os = "linux")]
async fn prepare_firecracker(
    task: &TaskContext,
    ctx: &foundation_context::Ctx,
    host: &SandboxHost,
    stage: &Path,
    arch: GuestArch,
    check: bool,
    config: &mut crate::shared::host::HostConfig,
) -> InstallResult<Vec<String>> {
    let mut errors = Vec::new();
    #[cfg(feature = "firecracker")]
    let linked = ctx.get::<crate::native::firecracker::linked::LinkedRuntime>();
    #[cfg(not(feature = "firecracker"))]
    let linked: Option<()> = None;
    if !check && linked.is_none() {
        match install_firecracker(task, ctx, host, stage, arch, FirecrackerExecutable::Monitor)
            .await
        {
            Ok(path) => config.firecracker_path = Some(path),
            Err(error) => errors.push(error.to_string()),
        }
    }
    #[cfg(feature = "firecracker")]
    if let Some(linked) = linked {
        message(task, format!("ok: linked Firecracker {}", linked.version)).await?;
        if let Err(error) = install_linked_jailer(task, ctx, host, stage, arch, check).await {
            errors.push(error.to_string());
        }
    }
    Ok(errors)
}

#[cfg(all(target_os = "linux", feature = "firecracker"))]
async fn install_linked_jailer(
    task: &TaskContext,
    ctx: &foundation_context::Ctx,
    host: &SandboxHost,
    stage: &Path,
    arch: GuestArch,
    check: bool,
) -> InstallResult {
    if !check {
        install_firecracker(task, ctx, host, stage, arch, FirecrackerExecutable::Jailer).await?;
        return Ok(());
    }
    let files = super::driver_files::files(ctx)?;
    let path = host.config.cache_dir.join("tools/jailer");
    let release = artifact::firecracker_release(arch);
    if !artifact::matches_executable(&files, &path, release.jailer_sha256).await? {
        return Err(
            std::io::Error::other("the matching Firecracker jailer is missing or invalid").into(),
        );
    }
    message(
        task,
        format!("ok: verified Firecracker jailer at {}", path.display()),
    )
    .await
}

#[cfg(target_os = "linux")]
enum FirecrackerExecutable {
    Monitor,
    #[cfg(feature = "firecracker")]
    Jailer,
}

#[cfg(target_os = "linux")]
async fn install_firecracker(
    task: &TaskContext,
    ctx: &foundation_context::Ctx,
    host: &SandboxHost,
    stage: &Path,
    arch: GuestArch,
    executable: FirecrackerExecutable,
) -> InstallResult<PathBuf> {
    use crate::native::artifacts::{ArtifactKind, ArtifactSpec, ArtifactStore};
    let files = super::driver_files::files(ctx)?;

    let selected = artifact::firecracker_release(arch);
    let (program, description, path, checksum) = match executable {
        FirecrackerExecutable::Monitor => (
            "firecracker",
            "Firecracker",
            managed_firecracker(&host.config.cache_dir),
            selected.executable_sha256,
        ),
        #[cfg(feature = "firecracker")]
        FirecrackerExecutable::Jailer => (
            "jailer",
            "Firecracker jailer",
            host.config.cache_dir.join("tools/jailer"),
            selected.jailer_sha256,
        ),
    };
    if artifact::matches_executable(&files, &path, checksum).await? {
        message(
            task,
            format!("ok: verified {description} at {}", path.display()),
        )
        .await?;
        return Ok(path);
    }
    let version = selected.version;
    let arch = arch.as_str();
    let archive_name = format!("firecracker-v{version}-{arch}");
    let member = PathBuf::from(format!("release-v{version}-{arch}"))
        .join(format!("{program}-v{version}-{arch}"));
    let spec = ArtifactSpec {
        name: archive_name.clone(),
        url: format!(
            "https://github.com/firecracker-microvm/firecracker/releases/download/v{version}/{archive_name}.tgz"
        ),
        sha256: selected.archive_sha256.to_string(),
        kind: ArtifactKind::File,
    };
    let store = ArtifactStore::new(ctx.clone(), stage.join("downloads"));
    let archive = match futures::future::select(
        Box::pin(store.ensure(&spec)),
        Box::pin(task.cancellation().cancelled()),
    )
    .await
    {
        futures::future::Either::Left((result, _)) => result?,
        futures::future::Either::Right(_) => {
            return Err(foundation_tasks::TaskError::Cancelled.into());
        }
    };
    let extracted = stage.join("extracted");
    super::artifacts::tarball::unpack(&files, &archive, &extracted, &host.config.artifact_limits)
        .await?;
    let binary = extracted.join(member);
    artifact::activate_executable(&files, &binary, &path, checksum).await?;
    message(
        task,
        format!("ok: installed {description} at {}", path.display()),
    )
    .await?;
    Ok(path)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
async fn install_guest(
    task: &TaskContext,
    files: &foundation_nativeapis::native::vfs::NativeFs,
    host: &SandboxHost,
    stage: &Path,
    arch: GuestArch,
) -> InstallResult<Option<PathBuf>> {
    #[cfg(sandbox_embedded_guest)]
    let packaged = Some((
        include_bytes!(env!("FOUNDATION_SANDBOX_EMBED_GUEST")).as_slice(),
        env!("FOUNDATION_SANDBOX_GUEST_SHA256"),
    ));
    #[cfg(not(sandbox_embedded_guest))]
    let packaged: Option<(&[u8], &str)> = None;

    let Some((bytes, digest)) = packaged else {
        if let Some(path) = &host.config.slave_path {
            if super::driver_files::path_exists(files, path).await {
                return Ok(None);
            }
        }
        return Err(failure(
            "this build has no bundled Linux guest. Install the matching release package.",
        ));
    };
    let path = managed_guest(&host.config.cache_dir, arch);
    if artifact::matches_executable(files, &path, digest).await? {
        message(
            task,
            format!(
                "ok: verified Linux {} guest at {}",
                arch.as_str(),
                path.display()
            ),
        )
        .await?;
        return Ok(Some(path));
    }
    files
        .create_directory_tree_async(
            path.parent()
                .expect("managed guest has a parent")
                .to_path_buf(),
            0o700,
        )
        .await?;
    let temporary = stage.join("guest");
    let file = files.replace_path_async(temporary.clone(), 0o600).await?;
    let mut offset = 0;
    for chunk in bytes.chunks(host.config.artifact_limits.chunk_bytes.max(1)) {
        file.write_all_at_async(chunk.to_vec(), offset).await?;
        offset += chunk.len() as u64;
    }
    drop(file);
    artifact::activate_executable(files, &temporary, &path, digest).await?;
    message(
        task,
        format!(
            "ok: installed Linux {} guest at {}",
            arch.as_str(),
            path.display()
        ),
    )
    .await?;
    Ok(Some(path))
}

async fn print_report(task: &TaskContext, report: &HostReport) -> InstallResult {
    message(
        task,
        format!(
            "{} {}",
            report.driver,
            if report.usable {
                "ready"
            } else {
                "unavailable"
            }
        ),
    )
    .await?;
    for check in &report.checks {
        message(
            task,
            format!(
                "{}: {}: {}",
                if check.ok { "ok" } else { "missing" },
                check.name,
                check.message
            ),
        )
        .await?;
    }
    Ok(())
}

async fn message(task: &TaskContext, message: impl AsRef<str>) -> InstallResult {
    let env = task.require::<TaskEnv>()?;
    let line = format!("{}\n", message.as_ref());
    env.output
        .write(OutputStream::Stdout, line.as_bytes())
        .await?;
    Ok(())
}

fn failure(message: impl Into<String>) -> Box<dyn std::error::Error + Send + Sync> {
    std::io::Error::other(message.into()).into()
}
