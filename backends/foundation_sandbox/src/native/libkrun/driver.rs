//! The libkrun driver (feature 09).
//!
//! One `agent_sandbox krun` process is one microVM. The driver writes the runner
//! configuration, starts the runner, and returns a
//! [`Substrate`](crate::shared::driver::Substrate) with the Unix domain socket
//! that libkrun makes for the slave.
//!
//! The driver never calls the library (invariant I1). The runner process calls
//! `krun_start_enter`, which does not return on success, so the virtual machine
//! cannot share a process with the control plane.
//!
//! A failed launch leaves no runner process and no run directory (invariant I7).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use foundation_compact::Instant;
use foundation_context::Ctx;
use foundation_core::valtron::{execute, task, TaskStatus};
use futures::future::{select, Either};

use crate::native::driver_files::{
    file_error, files, path_exists, remove_run_dir_logged, tail, writable_root_lock, write_run_file,
};
use crate::shared::driver::{
    Capabilities, CreateProgress, HostCheck, HostReport, LaunchStream, SandboxDriver,
    SlaveEndpoint, StoredRecord, Substrate, SubstrateExit, SubstrateHandle,
};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::host::{ChildProcess, ProcessExit, ProcessSpec, SandboxHost};
use crate::shared::ids::{check_socket_path, DriverId, SandboxId};
use crate::shared::krun_config::{
    KrunDisk, KrunMount, KrunProbe, KrunRunnerConfig, KRUN_LOG_LEVEL_WARN,
};
use crate::shared::limits::SandboxLimits;
use crate::shared::spec::{
    FsType, GuestArch, GuestMount, NetworkMode, RootFs, RootMode, RootSetup, RootSource,
    SandboxSpec,
};
use crate::shared::BoxFuture;
use foundation_nativeapis::native::vfs::{native_fs::NativeFileLock, NativeFs};

/// The vsock port that the slave listens on.
pub const SLAVE_VSOCK_PORT: u32 = 1024;

/// The virtio-fs tag of the caller's root directory.
pub const USER_ROOT_TAG: &str = "ewe-root";

/// The prefix of the tag of one extra host mount. The index follows the prefix.
pub const MOUNT_TAG_PREFIX: &str = "ewe-m";

/// The four directories of the boot root. The libkrun init needs `dev`, `proc`
/// and `sys`; `run` is the private writable directory of the guest.
pub const BOOT_ROOT_DIRS: [&str; 4] = ["dev", "proc", "sys", "run"];

/// The block device identifier of the ext4 root disk.
pub const KRUN_ROOT_DISK_ID: &str = "rootfs";
/// The guest device path of the ext4 root disk.
pub const KRUN_ROOT_DEVICE: &str = "/dev/vda";

/// The lifeline write end on macOS, and nothing on Linux.
#[cfg(target_os = "macos")]
pub type Lifeline = Option<std::os::fd::OwnedFd>;
/// The lifeline write end on macOS, and nothing on Linux.
#[cfg(not(target_os = "macos"))]
pub type Lifeline = ();

/// The libkrun driver.
pub struct LibkrunDriver {
    log_level: u32,
}

impl Default for LibkrunDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for LibkrunDriver {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("LibkrunDriver")
            .field("log_level", &self.log_level)
            .finish_non_exhaustive()
    }
}

impl LibkrunDriver {
    /// A driver with the default log level.
    #[must_use]
    pub fn new() -> Self {
        Self {
            log_level: KRUN_LOG_LEVEL_WARN,
        }
    }

    /// A driver with another libkrun log level.
    ///
    /// The values are the `KRUN_LOG_LEVEL_*` constants in
    /// [`crate::shared::krun_config`]. The default is
    /// [`KRUN_LOG_LEVEL_WARN`](crate::shared::krun_config::KRUN_LOG_LEVEL_WARN):
    /// it explains a failed start and keeps the log small.
    #[must_use]
    pub fn with_log_level(mut self, log_level: u32) -> Self {
        self.log_level = log_level;
        self
    }

    /// The libkrun log level of this driver.
    #[must_use]
    pub fn log_level(&self) -> u32 {
        self.log_level
    }
}

/// The capabilities of this driver (feature 09, section 4.4).
///
/// `max_vcpus` is the largest value accepted by the sandbox configuration.
/// `blk` is the block device support
/// of the installed library: an ext4 image is possible only when it is true,
/// and the writable root mode needs it too (feature 12, section 6.5).
#[must_use]
pub fn capabilities(max_vcpus: u8, blk: bool) -> Capabilities {
    let mut root_modes = vec![RootMode::Overlay, RootMode::ReadOnly];
    if blk {
        root_modes.push(RootMode::Writable);
    }
    Capabilities {
        rootfs_directory: true,
        rootfs_ext4: blk,
        rootfs_squashfs: false,
        rootfs_container_image: false,
        root_modes,
        host_mounts: true,
        network_none: true,
        network_host: true,
        max_vcpus,
    }
}

/// Every resolved path and value of one virtual machine.
///
/// The `Prepare` state builds it; the `Spawn` state starts the runner and then
/// builds the substrate.
pub struct KrunPlan {
    /// The sandbox identifier.
    pub id: SandboxId,
    /// The directory of this sandbox: sockets, logs and generated files.
    pub run_dir: PathBuf,
    /// The private boot root, with the four empty directories.
    pub boot_root: PathBuf,
    /// The `agent_sandbox krun` program.
    pub runner: PathBuf,
    /// The full runner description, as written to `krun.json`.
    pub config: KrunRunnerConfig,
    /// How writes to the root are handled.
    pub root_mode: RootMode,
    /// The root that the control plane sends in `Prepare`.
    pub root: RootSetup,
    /// The mount descriptions that the control plane sends in `Prepare`.
    pub mounts: Vec<GuestMount>,
    /// The environment of the runner process.
    pub env: Vec<(String, String)>,
    /// Every size and time limit of the sandbox.
    pub limits: SandboxLimits,
    /// The started runner, after the first `Spawn` step.
    pub started: Option<KrunStarted>,
    /// The exclusive lock on a writable image. It is held until `cleanup`.
    pub lock: Option<Arc<NativeFileLock>>,
}

/// One started runner process.
pub struct KrunStarted {
    /// The runner process.
    pub child: Arc<dyn ChildProcess>,
    /// The write end of the macOS lifeline. The runner dies when it closes.
    pub lifeline: Lifeline,
}

impl KrunPlan {
    /// The runner configuration path.
    #[must_use]
    pub fn config_path(&self) -> PathBuf {
        self.run_dir.join("krun.json")
    }

    /// The Unix domain socket that libkrun makes for the slave port.
    #[must_use]
    pub fn slave_socket(&self) -> PathBuf {
        self.run_dir.join("slave.sock")
    }

    /// The standard output and standard error path of the runner.
    #[must_use]
    pub fn console_log(&self) -> PathBuf {
        self.run_dir.join("console.log")
    }
}

/// One step of the launch.
#[allow(
    clippy::large_enum_variant,
    reason = "the launch state machine carries the spec once; the size is the plan that the launch builds"
)]
pub enum KrunLaunch {
    /// Check the root, make the run directory and write `krun.json`.
    Prepare {
        /// The injected context.
        ctx: Ctx,
        /// The sandbox identifier.
        id: SandboxId,
        /// The caller's spec.
        spec: SandboxSpec,
        /// The libkrun log level.
        log_level: u32,
    },
    /// Start the runner, then build the substrate.
    Spawn {
        /// The injected context.
        ctx: Ctx,
        /// The resolved plan.
        plan: KrunPlan,
    },
    /// The launch is done.
    Done,
}

type Status = TaskStatus<SandboxResult<Substrate>, CreateProgress>;

/// One transition of the launch state machine.
///
/// The first `Spawn` starts the runner and emits `SubstrateStarted`. The second
/// `Spawn` builds the substrate and emits the one result. Two steps are
/// necessary: one transition emits one status, and the control plane ignores a
/// `Spread`.
#[task]
pub async fn krun_launch(
    ctx: Ctx,
    state: KrunLaunch,
) -> Option<(
    KrunLaunch,
    TaskStatus<SandboxResult<Substrate>, CreateProgress>,
)> {
    drop(ctx);
    let next = match state {
        KrunLaunch::Prepare {
            ctx,
            id,
            spec,
            log_level,
        } => prepare(ctx, id, spec, log_level).await,
        KrunLaunch::Spawn { ctx, plan } => spawn(ctx, plan).await,
        KrunLaunch::Done => return None,
    };
    Some(next)
}

async fn prepare(
    ctx: Ctx,
    id: SandboxId,
    spec: SandboxSpec,
    log_level: u32,
) -> (KrunLaunch, Status) {
    match prepare_plan(&ctx, &id, &spec, log_level).await {
        Ok(plan) => (
            KrunLaunch::Spawn { ctx, plan },
            TaskStatus::Pending(CreateProgress::Preparing),
        ),
        Err(error) => (KrunLaunch::Done, TaskStatus::Ready(Err(error))),
    }
}

async fn spawn(ctx: Ctx, mut plan: KrunPlan) -> (KrunLaunch, Status) {
    if plan.started.is_some() {
        return ready(&ctx, plan).await;
    }
    let Ok(host) = SandboxHost::from_ctx(&ctx) else {
        // The host bundle is gone, so no file system is left to clean up with.
        tracing::warn!(
            run_dir = %plan.run_dir.display(),
            "cannot remove the run directory: the sandbox host is not configured"
        );
        return (
            KrunLaunch::Done,
            TaskStatus::Ready(Err(SandboxError::HostNotConfigured.into())),
        );
    };
    match spawn_runner(&host, &mut plan).await {
        Ok(()) => (
            KrunLaunch::Spawn { ctx, plan },
            TaskStatus::Pending(CreateProgress::SubstrateStarted),
        ),
        Err(error) => {
            if let Ok(files) = files(&ctx) {
                remove_run_dir_logged(&files, plan.run_dir).await;
            }
            (KrunLaunch::Done, TaskStatus::Ready(Err(error)))
        }
    }
}

/// Builds the substrate after the runner started.
async fn ready(ctx: &Ctx, plan: KrunPlan) -> (KrunLaunch, Status) {
    let Ok(files) = files(ctx) else {
        tracing::warn!(
            run_dir = %plan.run_dir.display(),
            "cannot remove the run directory: the sandbox host is not configured"
        );
        return (
            KrunLaunch::Done,
            TaskStatus::Ready(Err(SandboxError::HostNotConfigured.into())),
        );
    };
    let KrunPlan {
        run_dir,
        root,
        mounts,
        started,
        lock,
        ..
    } = plan;
    let Some(started) = started else {
        remove_run_dir_logged(&files, run_dir).await;
        let error: SandboxResult<Substrate> = Err(SandboxError::Io {
            op: "build the substrate".to_string(),
            message: "the runner process is missing".to_string(),
        }
        .into());
        return (KrunLaunch::Done, TaskStatus::Ready(error));
    };
    #[cfg(target_os = "macos")]
    let handle = KrunHandle::new(
        ctx.clone(),
        started.child,
        files,
        run_dir.clone(),
        started.lifeline,
        lock,
    );
    #[cfg(not(target_os = "macos"))]
    let handle = KrunHandle::new(ctx.clone(), started.child, files, run_dir.clone(), lock);
    let substrate = Substrate {
        endpoint: SlaveEndpoint::Unix {
            path: run_dir.join("slave.sock"),
        },
        root,
        mounts,
        handle: Box::new(handle),
    };
    (KrunLaunch::Done, TaskStatus::Ready(Ok(substrate)))
}

impl SandboxDriver for LibkrunDriver {
    fn id(&self) -> DriverId {
        DriverId::Libkrun
    }

    #[cfg(feature = "artifacts")]
    fn default_root(&self, ctx: Ctx) -> BoxFuture<'_, SandboxResult<RootFs>> {
        Box::pin(async move {
            let host = SandboxHost::from_ctx(&ctx)?;
            let store =
                crate::native::artifacts::ArtifactStore::new(ctx, host.config.cache_dir.clone())
                    .with_limits(host.config.artifact_limits.clone());
            store
                .alpine_rootfs_dir(GuestArch::host())
                .await
                .map(RootFs::Directory)
        })
    }

    fn check_kernel(
        &self,
        ctx: Ctx,
        kernel: Option<crate::shared::spec::KernelSource>,
    ) -> BoxFuture<'_, SandboxResult<()>> {
        use crate::shared::spec::KernelSource;
        Box::pin(async move {
            if matches!(kernel, Some(KernelSource::Path(_) | KernelSource::Named(_))) {
                let host = SandboxHost::from_ctx(&ctx)?;
                resolve_kernel(&ctx, &host, kernel.as_ref()).await?;
            }
            Ok(())
        })
    }

    fn probe(&self, ctx: Ctx) -> BoxFuture<'static, HostReport> {
        Box::pin(async move {
            let (Ok(host), Ok(files)) = (SandboxHost::from_ctx(&ctx), files(&ctx)) else {
                return HostReport {
                    driver: DriverId::Libkrun,
                    usable: false,
                    checks: vec![HostCheck {
                        name: "host".to_string(),
                        ok: false,
                        message: "the sandbox host is not configured".to_string(),
                    }],
                    capabilities: capabilities(0, false),
                };
            };
            let started = ctx.clock().now();
            let deadline = started
                .checked_add(host.config.libkrun_probe_timeout)
                .unwrap_or(started);
            let mut checks = Vec::new();

            let hypervisor = check_hypervisor(&ctx, &host, deadline).await;
            checks.push(hypervisor);

            let runner_path = host.config.krun_runner_path.clone();
            let runner_present = match &runner_path {
                Some(path) => path_exists(&files, path).await,
                None => false,
            };
            checks.push(HostCheck {
                name: "runner".to_string(),
                ok: runner_present,
                message: match &runner_path {
                    Some(path) if runner_present => format!("the runner is at {}", path.display()),
                    Some(path) => format!("no runner at {}", path.display()),
                    None => "no runner program configured".to_string(),
                },
            });

            checks.push(check_runner_signed(&ctx, &host, deadline).await);

            let probe = if runner_present {
                probe_library(&ctx, &host, deadline).await
            } else {
                Err("no runner program to probe".to_string())
            };
            let mut max_vcpus = 0_u8;
            let mut blk = false;
            checks.push(HostCheck {
                name: "libkrun".to_string(),
                ok: probe.is_ok(),
                message: match &probe {
                    Ok((found, elapsed_ms)) => {
                        max_vcpus = u8::try_from(found.max_vcpus).unwrap_or(u8::MAX);
                        blk = found.blk;
                        format!(
                            "{} with at most {} vCPUs ({elapsed_ms} ms)",
                            found.library, found.max_vcpus
                        )
                    }
                    Err(reason) => reason.clone(),
                },
            });

            // Block support decides the ext4 root and the writable mode. It
            // does not make the driver unusable: a directory root needs none.
            checks.push(HostCheck {
                name: "blk".to_string(),
                ok: blk,
                message: match &probe {
                    Ok((found, _)) if found.blk => {
                        "the library has block device support".to_string()
                    }
                    Ok(_) => "the library has no block device support: build libkrun with `BLK=1`"
                        .to_string(),
                    Err(_) => "block device support is unknown because the library probe failed"
                        .to_string(),
                },
            });

            let slave_present = match &host.config.slave_path {
                Some(path) => path_exists(&files, path).await,
                None => false,
            };
            let arch = GuestArch::host();
            checks.push(HostCheck {
                name: "slave".to_string(),
                ok: slave_present,
                message: match &host.config.slave_path {
                    Some(path) if slave_present => {
                        format!("the {} slave is at {}", arch.as_str(), path.display())
                    }
                    Some(path) => format!("no {} slave at {}", arch.as_str(), path.display()),
                    None => format!("no {} slave configured", arch.as_str()),
                },
            });

            // The block support check reports a capability, not a reason to
            // refuse the driver: a directory root works without it.
            let usable = checks
                .iter()
                .filter(|check| check.name != "blk")
                .all(|check| check.ok);
            HostReport {
                driver: DriverId::Libkrun,
                usable,
                checks,
                capabilities: capabilities(max_vcpus, blk),
            }
        })
    }

    fn launch(
        &self,
        ctx: Ctx,
        id: SandboxId,
        spec: SandboxSpec,
        _deadline: Instant,
    ) -> LaunchStream {
        let state = KrunLaunch::Prepare {
            ctx,
            id,
            spec,
            log_level: self.log_level,
        };
        match execute(krun_launch::new(state), None) {
            Ok(iterator) => Box::new(iterator),
            Err(error) => {
                let error: SandboxResult<Substrate> = Err(SandboxError::Io {
                    op: "launch libkrun".to_string(),
                    message: error.to_string(),
                }
                .into());
                Box::new(std::iter::once(foundation_core::valtron::Stream::Next(
                    error,
                )))
            }
        }
    }

    fn attach(
        &self,
        ctx: Ctx,
        record: &StoredRecord,
    ) -> BoxFuture<'_, SandboxResult<Option<Substrate>>> {
        let id = record.id.clone();
        Box::pin(async move {
            let host = SandboxHost::from_ctx(&ctx)?;
            let run_dir = host.run_root(&ctx).await?.join(id.as_str());
            files(&ctx)?
                .remove_directory_tree_async(run_dir)
                .await
                .map_err(|error| file_error("remove libkrun run directory", error))?;
            Ok(None)
        })
    }
}

/// The root of one sandbox: a shared directory or a raw ext4 disk.
///
/// A directory arrives as the virtio-fs share `ewe-root`, always read-only. An
/// ext4 image arrives as the raw disk `rootfs`. A writable image takes an
/// exclusive lock now, before the runner starts.
#[allow(
    clippy::type_complexity,
    reason = "the four values are the root of the design, and a named record would only rename them"
)]
async fn resolve_root(
    files: &NativeFs,
    spec: &SandboxSpec,
) -> SandboxResult<(
    Option<KrunMount>,
    Vec<KrunDisk>,
    RootSetup,
    Option<Arc<NativeFileLock>>,
)> {
    match &spec.rootfs {
        RootFs::Directory(path) => {
            if spec.root_mode == RootMode::Writable {
                return Err(SandboxError::InvalidSpec {
                    field: "root_mode".to_string(),
                    reason: "the writable mode needs an ext4 image root".to_string(),
                }
                .into());
            }
            if !path_exists(files, path).await {
                return Err(SandboxError::InvalidSpec {
                    field: "rootfs".to_string(),
                    reason: format!("the root directory {} does not exist", path.display()),
                }
                .into());
            }
            Ok((
                Some(KrunMount {
                    tag: USER_ROOT_TAG.to_string(),
                    host_path: path.clone(),
                    read_only: true,
                }),
                Vec::new(),
                RootSetup {
                    source: RootSource::VirtioFs {
                        tag: USER_ROOT_TAG.to_string(),
                    },
                    mode: spec.root_mode,
                },
                None,
            ))
        }
        RootFs::Ext4Image(path) => {
            if !path_exists(files, path).await {
                return Err(SandboxError::BinaryNotFound {
                    name: path.display().to_string(),
                }
                .into());
            }
            let lock = if spec.root_mode == RootMode::Writable {
                Some(writable_root_lock(files, path).await?)
            } else {
                None
            };
            Ok((
                None,
                vec![KrunDisk {
                    id: KRUN_ROOT_DISK_ID.to_string(),
                    path: path.clone(),
                    read_only: spec.root_mode != RootMode::Writable,
                }],
                RootSetup {
                    source: RootSource::BlockDevice {
                        device: KRUN_ROOT_DEVICE.to_string(),
                        fstype: FsType::Ext4,
                    },
                    mode: spec.root_mode,
                },
                lock,
            ))
        }
        RootFs::HostDefault
        | RootFs::SquashfsImage(_)
        | RootFs::ContainerImage(_)
        | RootFs::Image(_) => Err(SandboxError::UnsupportedRootFs.into()),
    }
}

async fn resolve_kernel(
    ctx: &Ctx,
    host: &SandboxHost,
    source: Option<&crate::shared::spec::KernelSource>,
) -> SandboxResult<Option<PathBuf>> {
    use crate::shared::spec::{GuestArch, KernelSource};

    let files = files(ctx)?;
    let path = match source {
        Some(KernelSource::Path(path)) => path.clone(),
        Some(KernelSource::Named(name)) => named_kernel(ctx, host, name).await?,
        None | Some(KernelSource::Default) => return Ok(None),
    };
    let header = files
        .read_file_prefix_async(path.clone(), 64)
        .await
        .map_err(|error| file_error("read libkrun kernel header", error))?;
    let matches_format = match GuestArch::host() {
        GuestArch::Aarch64 => header.get(56..60) == Some(b"ARM\x64"),
        GuestArch::X86_64 => {
            header.starts_with(b"\x7fELF\x02\x01") && header.get(18..20) == Some(&[62, 0])
        }
    };
    if !matches_format {
        return Err(SandboxError::InvalidSpec {
            field: "kernel".to_string(),
            reason: format!(
                "{} is not a libkrun kernel for {}",
                path.display(),
                GuestArch::host().as_str()
            ),
        }
        .into());
    }
    files
        .canonicalize_path_async(path)
        .await
        .map(Some)
        .map_err(|error| file_error("resolve libkrun kernel path", error).into())
}

#[cfg(feature = "artifacts")]
async fn named_kernel(ctx: &Ctx, host: &SandboxHost, name: &str) -> SandboxResult<PathBuf> {
    use crate::native::artifacts::{kernelfile::KernelDriver, ArtifactStore};
    use crate::shared::spec::GuestArch;

    let store = ArtifactStore::new(ctx.clone(), host.config.cache_dir.clone());
    store
        .named_kernel(name, KernelDriver::Libkrun, GuestArch::host())
        .await?
        .map(|(path, _)| path)
        .ok_or_else(|| {
            SandboxError::BinaryNotFound {
                name: name.to_string(),
            }
            .into()
        })
}

#[cfg(not(feature = "artifacts"))]
async fn named_kernel(_ctx: &Ctx, _host: &SandboxHost, name: &str) -> SandboxResult<PathBuf> {
    std::future::ready(Err(SandboxError::InvalidSpec {
        field: "kernel".to_string(),
        reason: format!("this build cannot resolve the named kernel {name}; give a file path"),
    }
    .into()))
    .await
}

/// Resolves every file of one virtual machine and makes its run directory.
async fn prepare_plan(
    ctx: &Ctx,
    id: &SandboxId,
    spec: &SandboxSpec,
    log_level: u32,
) -> SandboxResult<KrunPlan> {
    let host = SandboxHost::from_ctx(ctx)?;
    let files = files(ctx)?;
    let kernel = resolve_kernel(ctx, &host, spec.kernel.as_ref()).await?;
    let (user_root, disks, root, lock) = resolve_root(&files, spec).await?;
    let runner = resolve_program(
        &files,
        host.config.krun_runner_path.as_deref(),
        "agent_sandbox krun",
    )
    .await?;
    let slave = resolve_program(
        &files,
        host.config.slave_path.as_deref(),
        "agent_sandbox guest",
    )
    .await?;
    let run_dir = host.run_root(ctx).await?.join(id.as_str());
    let boot_root = run_dir.join("root");

    let prepared = async {
        files
            .create_directory_tree_async(boot_root.clone(), 0o700)
            .await
            .map_err(|error| file_error("create libkrun boot root", error))?;
        for directory in BOOT_ROOT_DIRS {
            files
                .create_directory_tree_async(boot_root.join(directory), 0o755)
                .await
                .map_err(|error| file_error("create libkrun boot directory", error))?;
        }
        check_socket_path(&run_dir.join("slave.sock"))?;

        let (krun_mounts, guest_mounts) = mount_specs(spec);

        #[cfg(all(
            feature = "control",
            any(feature = "libkrun-runner", feature = "installer-runtime")
        ))]
        let firmware_path = private_firmware(ctx, &host).map_err(|reason| {
            SandboxError::InvalidSpec {
                field: "libkrun firmware".to_string(),
                reason,
            }
        })?;
        #[cfg(not(all(
            feature = "control",
            any(feature = "libkrun-runner", feature = "installer-runtime")
        )))]
        let firmware_path = None;

        let config = KrunRunnerConfig {
            firmware_path,
            libkrun_path: host.config.libkrun_path.clone(),
            libkrun_dependencies: private_dependencies(ctx),
            kernel,
            vcpus: spec.vcpus,
            memory_mib: spec.memory_mib,
            boot_root: boot_root.clone(),
            user_root,
            slave_path: slave.clone(),
            slave_socket: run_dir.join("slave.sock"),
            slave_port: SLAVE_VSOCK_PORT,
            tsi_inet: spec.network == NetworkMode::Host,
            mounts: krun_mounts,
            disks: disks.clone(),
            log_level,
            slave_log_level: ctx
                .get::<crate::native::SlaveLogLevel>()
                .map(|level| level.0.to_string()),
            lifeline_fd: lifeline_fd(),
        };
        let json = serde_json::to_vec_pretty(&config).map_err(|error| SandboxError::Io {
            op: "encode krun.json".to_string(),
            message: error.to_string(),
        })?;
        write_run_file(&files, &run_dir.join("krun.json"), json).await?;
        Ok::<_, foundation_errstacks::ErrorTrace<SandboxError>>((config, guest_mounts))
    }
    .await;

    match prepared {
        Ok((config, mounts)) => Ok(KrunPlan {
            id: id.clone(),
            run_dir,
            boot_root,
            runner,
            config,
            root_mode: spec.root_mode,
            root,
            mounts,
            env: Vec::new(),
            limits: spec.limits.clone(),
            started: None,
            lock,
        }),
        Err(error) => {
            remove_run_dir_logged(&files, run_dir).await;
            Err(error)
        }
    }
}

fn mount_specs(spec: &SandboxSpec) -> (Vec<KrunMount>, Vec<GuestMount>) {
    let mut krun_mounts = Vec::with_capacity(spec.mounts.len());
    let mut guest_mounts = Vec::with_capacity(spec.mounts.len());
    for (index, mount) in spec.mounts.iter().enumerate() {
        let tag = format!("{MOUNT_TAG_PREFIX}{index}");
        krun_mounts.push(KrunMount {
            tag: tag.clone(),
            host_path: mount.host_path.clone(),
            read_only: mount.read_only,
        });
        guest_mounts.push(GuestMount {
            tag,
            guest_path: mount.guest_path.clone(),
            read_only: mount.read_only,
        });
    }
    (krun_mounts, guest_mounts)
}

/// The lifeline descriptor of this system.
fn lifeline_fd() -> Option<i32> {
    if cfg!(target_os = "macos") {
        // The driver passes the read end of a pipe as descriptor 3.
        Some(3)
    } else {
        None
    }
}

/// Resolves one configured program and checks that it exists.
async fn resolve_program(
    files: &NativeFs,
    configured: Option<&Path>,
    name: &str,
) -> SandboxResult<PathBuf> {
    let path = configured
        .map(Path::to_path_buf)
        .ok_or_else(|| SandboxError::BinaryNotFound {
            name: name.to_string(),
        })?;
    if !path_exists(files, &path).await {
        return Err(SandboxError::BinaryNotFound {
            name: path.display().to_string(),
        }
        .into());
    }
    Ok(path)
}

/// Starts the runner process of one plan.
async fn spawn_runner(host: &SandboxHost, plan: &mut KrunPlan) -> SandboxResult<()> {
    let (extra_fds, lifeline) = make_lifeline()?;
    let args = vec!["krun".to_string(), plan.config_path().display().to_string()];
    let spec = ProcessSpec {
        program: plan.runner.clone(),
        args,
        env: plan.env.clone(),
        cwd: plan.run_dir.clone(),
        stdout: plan.console_log(),
        stderr: plan.console_log(),
        // Linux uses the parent-death signal. macOS uses the lifeline pipe.
        kill_with_parent: cfg!(target_os = "linux"),
        extra_fds,
    };
    let child = host.processes.spawn(spec).await?;
    plan.started = Some(KrunStarted {
        child: Arc::from(child),
        lifeline,
    });
    Ok(())
}

/// Makes the macOS lifeline pipe and returns its two ends.
///
/// The read end goes to the runner as descriptor 3. The write end stays with
/// the handle. Both ends are close-on-exec, so no other child keeps the write
/// end open after a new program starts.
#[cfg(target_os = "macos")]
fn make_lifeline() -> SandboxResult<(Vec<(i32, std::os::fd::OwnedFd)>, Lifeline)> {
    use std::os::fd::{AsRawFd as _, FromRawFd as _, OwnedFd};

    let mut fds = [0_i32; 2];
    // SAFETY: `fds` is a two-element array that `pipe` fills on success.
    if unsafe { libc::pipe(fds.as_mut_ptr()) } != 0 {
        return Err(SandboxError::Io {
            op: "make the lifeline pipe".to_string(),
            message: std::io::Error::last_os_error().to_string(),
        }
        .into());
    }
    // SAFETY: each descriptor is open and owned once by these values.
    let read = unsafe { OwnedFd::from_raw_fd(fds[0]) };
    // SAFETY: as above for the second descriptor.
    let write = unsafe { OwnedFd::from_raw_fd(fds[1]) };
    for fd in [&read, &write] {
        // SAFETY: `fd` is an open descriptor of this process.
        if unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) } < 0 {
            return Err(SandboxError::Io {
                op: "mark the lifeline pipe close-on-exec".to_string(),
                message: std::io::Error::last_os_error().to_string(),
            }
            .into());
        }
    }
    Ok((vec![(3, read)], Some(write)))
}

/// A host without the macOS lifeline has no pipe.
#[cfg(not(target_os = "macos"))]
#[allow(
    clippy::unnecessary_wraps,
    reason = "the macOS twin fails when the pipe cannot be made; one signature serves both"
)]
fn make_lifeline() -> SandboxResult<(Vec<(i32, std::os::fd::OwnedFd)>, Lifeline)> {
    Ok((Vec::new(), ()))
}

/// Maps a runner exit code to its error (feature 09, section 3.5).
#[must_use]
pub fn krun_exit_error(code: Option<i32>, log_tail: Vec<u8>) -> SandboxError {
    match code {
        Some(64) => SandboxError::InvalidSpec {
            field: "spec".to_string(),
            reason: format!(
                "the runner rejected the configuration: {}",
                String::from_utf8_lossy(&log_tail)
            ),
        },
        Some(71) => {
            let text = String::from_utf8_lossy(&log_tail);
            match text
                .lines()
                .find(|line| line.contains("libkrun has no symbol "))
                .and_then(|line| line.split("libkrun has no symbol ").nth(1))
                .map(str::trim)
                .filter(|symbol| !symbol.is_empty())
            {
                Some(symbol) => SandboxError::LibraryTooOld {
                    symbol: symbol.to_string(),
                },
                None => SandboxError::LibraryNotFound {
                    name: "libkrun".to_string(),
                },
            }
        }
        _ => SandboxError::SubstrateExited { code, log_tail },
    }
}

/// The last `max` bytes of `console.log`.
pub async fn read_log_tail(fs: &NativeFs, run_dir: &Path, max: usize) -> Vec<u8> {
    tail(fs, run_dir.join("console.log"), max).await
}

/// The handle of one runner process.
pub struct KrunHandle {
    ctx: Ctx,
    child: Arc<dyn ChildProcess>,
    fs: Arc<NativeFs>,
    run_dir: PathBuf,
    forced: AtomicBool,
    terminate_grace: Duration,
    lock: Mutex<Option<Arc<NativeFileLock>>>,
    #[cfg(target_os = "macos")]
    lifeline: Mutex<Option<std::os::fd::OwnedFd>>,
}

impl KrunHandle {
    /// The handle of one started runner, with its macOS lifeline.
    #[cfg(target_os = "macos")]
    #[must_use]
    pub fn new(
        ctx: Ctx,
        child: Arc<dyn ChildProcess>,
        fs: Arc<NativeFs>,
        run_dir: PathBuf,
        lifeline: Lifeline,
        lock: Option<Arc<NativeFileLock>>,
    ) -> Self {
        let terminate_grace = super::super::host::terminate_grace(&ctx);
        Self {
            ctx,
            child,
            fs,
            run_dir,
            forced: AtomicBool::new(false),
            terminate_grace,
            lock: Mutex::new(lock),
            lifeline: Mutex::new(lifeline),
        }
    }

    /// The handle of one started runner. Linux has no lifeline: the runner
    /// dies with its parent.
    #[cfg(not(target_os = "macos"))]
    #[must_use]
    pub fn new(
        ctx: Ctx,
        child: Arc<dyn ChildProcess>,
        fs: Arc<NativeFs>,
        run_dir: PathBuf,
        lock: Option<Arc<NativeFileLock>>,
    ) -> Self {
        let terminate_grace = super::super::host::terminate_grace(&ctx);
        Self {
            ctx,
            child,
            fs,
            run_dir,
            forced: AtomicBool::new(false),
            terminate_grace,
            lock: Mutex::new(lock),
        }
    }

    fn exit(&self, exit: ProcessExit) -> SubstrateExit {
        SubstrateExit {
            code: exit.code,
            signal: exit.signal,
            forced: self.forced.load(Ordering::SeqCst),
        }
    }

    async fn wait_with_timeout(&self, timeout: Duration) -> Option<ProcessExit> {
        let timer = self.ctx.require_env().ok()?.timer()?;
        let deadline = self.ctx.clock().now() + timeout;
        match select(
            self.child.wait(),
            timer.sleep_until(self.ctx.clone(), deadline),
        )
        .await
        {
            Either::Left((exit, _)) => exit.ok(),
            Either::Right(_) => None,
        }
    }

    /// Closes the lifeline, when this system has one.
    #[allow(
        clippy::unused_self,
        reason = "the macOS body reads the lifeline field; Linux has no lifeline"
    )]
    fn close_lifeline(&self) {
        #[cfg(target_os = "macos")]
        {
            let _ = self
                .lifeline
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take();
        }
    }
}

impl SubstrateHandle for KrunHandle {
    fn exited(&self) -> BoxFuture<'_, SubstrateExit> {
        Box::pin(async move {
            match self.child.wait().await {
                Ok(exit) => self.exit(exit),
                Err(_) => SubstrateExit {
                    code: None,
                    signal: None,
                    forced: self.forced.load(Ordering::SeqCst),
                },
            }
        })
    }

    fn terminate(&self, grace: Duration) -> BoxFuture<'_, SandboxResult<SubstrateExit>> {
        Box::pin(async move {
            if let Some(exit) = self.child.try_wait()? {
                return Ok(self.exit(exit));
            }
            if let Some(exit) = self.wait_with_timeout(grace).await {
                return Ok(self.exit(exit));
            }
            self.forced.store(true, Ordering::SeqCst);
            self.child.signal(libc::SIGTERM)?;
            if let Some(exit) = self.wait_with_timeout(self.terminate_grace).await {
                return Ok(self.exit(exit));
            }
            self.child.signal(libc::SIGKILL)?;
            let exit = self.child.wait().await?;
            Ok(self.exit(exit))
        })
    }

    fn kill(&self) -> BoxFuture<'_, SandboxResult<SubstrateExit>> {
        Box::pin(async move {
            if let Some(exit) = self.child.try_wait()? {
                return Ok(self.exit(exit));
            }
            self.forced.store(true, Ordering::SeqCst);
            self.child.signal(libc::SIGKILL)?;
            let exit = self.child.wait().await?;
            Ok(self.exit(exit))
        })
    }

    fn log_tail(&self, max: usize) -> BoxFuture<'_, Vec<u8>> {
        Box::pin(read_log_tail(&self.fs, &self.run_dir, max))
    }

    fn cleanup(&self) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(async move {
            if self.child.try_wait()?.is_none() {
                let _ = self.kill().await;
            }
            self.close_lifeline();
            // Release the writable image lock before the run directory goes.
            let _lock = self
                .lock
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take();
            self.fs
                .remove_directory_tree_async(self.run_dir.clone())
                .await
                .map_err(|error| file_error("remove libkrun run directory", error).into())
        })
    }

    fn exit_error(&self, exit: &SubstrateExit, log_tail: Vec<u8>) -> SandboxError {
        krun_exit_error(exit.code, log_tail)
    }
}

/// The host check of the hypervisor (feature 09, section 5).
#[allow(
    clippy::unused_async,
    reason = "the macOS branch runs a host program; the Linux branch reads one file"
)]
async fn check_hypervisor(ctx: &Ctx, host: &SandboxHost, deadline: Instant) -> HostCheck {
    #[cfg(target_os = "linux")]
    {
        let _ = (host, deadline);
        let ok = match files(ctx) {
            Ok(files) => crate::native::driver_files::kvm_is_openable(&files).await,
            Err(_) => false,
        };
        HostCheck {
            name: "hypervisor".to_string(),
            ok,
            message: if ok {
                "/dev/kvm can be opened for reading and writing".to_string()
            } else {
                "cannot open /dev/kvm for reading and writing: join the kvm group, or run \
                 `setfacl -m u:$USER:rw /dev/kvm`"
                    .to_string()
            },
        }
    }
    #[cfg(target_os = "macos")]
    {
        let result = if cfg!(target_arch = "aarch64") {
            let args = vec!["-n".to_string(), "kern.hv_support".to_string()];
            run_capture(
                ctx,
                host,
                "hypervisor",
                PathBuf::from("/usr/sbin/sysctl"),
                args,
                deadline,
            )
            .await
            .and_then(|capture| {
                if capture.code != Some(0) {
                    return Err(format!(
                        "hypervisor probe exited with {:?} after {} ms",
                        capture.code, capture.elapsed_ms
                    ));
                }
                let supported = String::from_utf8_lossy(&capture.output).trim() == "1";
                let message = if supported {
                    "the hypervisor is available"
                } else {
                    "sysctl kern.hv_support is not 1"
                };
                Ok((supported, format!("{message} ({} ms)", capture.elapsed_ms)))
            })
        } else {
            Err("libkrun needs Apple silicon on macOS".to_string())
        };
        let (ok, message) = result.unwrap_or_else(|reason| (false, reason));
        HostCheck {
            name: "hypervisor".to_string(),
            ok,
            message,
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = (ctx, host, deadline);
        HostCheck {
            name: "hypervisor".to_string(),
            ok: false,
            message: "libkrun runs on Linux and macOS only".to_string(),
        }
    }
}

/// The host check of the runner signature (feature 09, section 5).
#[allow(
    clippy::unused_async,
    reason = "the macOS branch runs codesign; the Linux branch has nothing to do"
)]
async fn check_runner_signed(ctx: &Ctx, host: &SandboxHost, deadline: Instant) -> HostCheck {
    #[cfg(target_os = "linux")]
    {
        let _ = (ctx, host, deadline);
        HostCheck {
            name: "runner_signed".to_string(),
            ok: true,
            message: "not applicable on Linux".to_string(),
        }
    }
    #[cfg(target_os = "macos")]
    {
        let Some(runner) = host.config.krun_runner_path.clone() else {
            return HostCheck {
                name: "runner_signed".to_string(),
                ok: false,
                message: "no runner program configured".to_string(),
            };
        };
        let present = match files(ctx) {
            Ok(files) => path_exists(&files, &runner).await,
            Err(_) => false,
        };
        if !present {
            return HostCheck {
                name: "runner_signed".to_string(),
                ok: false,
                message: format!("no runner at {}", runner.display()),
            };
        }
        let args = vec![
            "-d".to_string(),
            "--entitlements".to_string(),
            "-".to_string(),
            runner.display().to_string(),
        ];
        let result = run_capture(
            ctx,
            host,
            "runner_signed",
            PathBuf::from("/usr/bin/codesign"),
            args,
            deadline,
        )
        .await;
        let (ok, message) = match result {
            Ok(capture) if capture.code != Some(0) => (
                false,
                format!(
                    "runner signature probe exited with {:?} after {} ms",
                    capture.code, capture.elapsed_ms,
                ),
            ),
            Ok(capture) => {
                let signed = String::from_utf8_lossy(&capture.output)
                    .contains("com.apple.security.hypervisor");
                let message = if signed {
                    format!(
                        "the runner has the hypervisor entitlement ({} ms)",
                        capture.elapsed_ms
                    )
                } else {
                    format!(
                        "{} has no hypervisor entitlement: run `mise run sandbox:krun` ({} ms)",
                        runner.display(),
                        capture.elapsed_ms,
                    )
                };
                (signed, message)
            }
            Err(reason) => (false, reason),
        };
        HostCheck {
            name: "runner_signed".to_string(),
            ok,
            message,
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = (ctx, host, deadline);
        HostCheck {
            name: "runner_signed".to_string(),
            ok: false,
            message: "libkrun runs on Linux and macOS only".to_string(),
        }
    }
}

#[cfg(all(
    feature = "control",
    any(feature = "libkrun-runner", feature = "installer-runtime")
))]
fn private_firmware(ctx: &Ctx, host: &SandboxHost) -> Result<Option<PathBuf>, String> {
    use crate::native::operator::package::{RuntimeLibrary, RuntimeLocation};
    if let Some(runtime) = ctx.get::<RuntimeLibrary>() {
        return Ok(Some(runtime.firmware.clone()));
    }
    if ctx.get::<RuntimeLocation>().is_some() && host.config.libkrun_path.is_none() {
        return Err("private libkrun firmware is missing. Run ewe_sandbox install".to_string());
    }
    Ok(None)
}

fn private_dependencies(ctx: &Ctx) -> Vec<PathBuf> {
    #[cfg(all(
        feature = "control",
        any(feature = "libkrun-runner", feature = "installer-runtime")
    ))]
    {
        ctx.get::<crate::native::operator::package::RuntimeLibrary>()
            .map_or_else(Vec::new, |runtime| runtime.dependencies.clone())
    }
    #[cfg(not(all(
        feature = "control",
        any(feature = "libkrun-runner", feature = "installer-runtime")
    )))]
    {
        let _ = ctx;
        Vec::new()
    }
}

/// Runs `agent_sandbox krun --probe` and reads its one JSON line.
async fn probe_library(
    ctx: &Ctx,
    host: &SandboxHost,
    deadline: Instant,
) -> Result<(KrunProbe, u128), String> {
    let runner = host
        .config
        .krun_runner_path
        .clone()
        .ok_or_else(|| "no runner program configured".to_string())?;
    let mut args = vec!["krun".to_string(), "--probe".to_string()];
    if let Some(library) = &host.config.libkrun_path {
        args.push("--libkrun".to_string());
        args.push(library.display().to_string());
    }
    #[cfg(all(
        feature = "control",
        any(feature = "libkrun-runner", feature = "installer-runtime")
    ))]
    if let Some(firmware) = private_firmware(ctx, host)? {
        args.push("--firmware".to_string());
        args.push(firmware.display().to_string());
    }
    for dependency in private_dependencies(ctx) {
        args.push("--dependency".to_string());
        args.push(dependency.display().to_string());
    }
    let capture = run_capture(ctx, host, "libkrun", runner.clone(), args, deadline).await?;
    if capture.code != Some(0) {
        return Err(format!(
            "{} --probe exited with {:?} after {} ms: {}",
            runner.display(),
            capture.code,
            capture.elapsed_ms,
            String::from_utf8_lossy(&capture.output),
        ));
    }
    let probe = String::from_utf8_lossy(&capture.output)
        .lines()
        .find_map(|line| serde_json::from_str::<KrunProbe>(line.trim()).ok())
        .ok_or_else(|| {
            format!(
                "{} --probe printed no JSON line after {} ms",
                runner.display(),
                capture.elapsed_ms
            )
        })?;
    #[cfg(all(
        feature = "control",
        any(feature = "libkrun-runner", feature = "installer-runtime")
    ))]
    if let Some(runtime) = ctx.get::<crate::native::operator::package::RuntimeLibrary>() {
        let expected = runtime.library.as_deref();
        let matches = expected.map_or_else(
            || probe.library == "statically linked libkrun",
            |path| Path::new(&probe.library) == path,
        );
        if !matches {
            return Err(format!(
                "the private runner reports an unverified library path: {}",
                probe.library
            ));
        }
    }
    Ok((probe, capture.elapsed_ms))
}

struct CapturedProbe {
    code: Option<i32>,
    output: Vec<u8>,
    elapsed_ms: u128,
}

/// Run one host check and report the time and any failure at that stage.
async fn run_capture(
    ctx: &Ctx,
    host: &SandboxHost,
    check: &'static str,
    program: PathBuf,
    args: Vec<String>,
    deadline: Instant,
) -> Result<CapturedProbe, String> {
    let started = ctx.clock().now();
    let result = capture_output(ctx, host, program, args, deadline).await;
    let elapsed_ms = ctx
        .clock()
        .now()
        .saturating_duration_since(started)
        .as_millis();
    result
        .map(|(code, output)| CapturedProbe {
            code,
            output,
            elapsed_ms,
        })
        .map_err(|failure| format!("{check} {failure} after {elapsed_ms} ms"))
}

async fn capture_output(
    ctx: &Ctx,
    host: &SandboxHost,
    program: PathBuf,
    args: Vec<String>,
    deadline: Instant,
) -> Result<(Option<i32>, Vec<u8>), &'static str> {
    let files = files(ctx).map_err(|_| "could not open the host filesystem")?;
    let dir = probe_dir(ctx, host)
        .await
        .ok_or("could not prepare the probe directory")?;
    let result = run_in(ctx, host, program, args, deadline, &dir).await;
    remove_run_dir_logged(&files, dir).await;
    result
}

/// Runs one host program in `dir`.
async fn run_in(
    ctx: &Ctx,
    host: &SandboxHost,
    program: PathBuf,
    args: Vec<String>,
    deadline: Instant,
    dir: &Path,
) -> Result<(Option<i32>, Vec<u8>), &'static str> {
    let timed_out = "did not finish before the probe deadline";
    if deadline <= ctx.clock().now() {
        return Err(timed_out);
    }
    let stdout = dir.join("stdout");
    let stderr = dir.join("stderr");
    let spec = ProcessSpec {
        program,
        args,
        env: Vec::new(),
        cwd: dir.to_path_buf(),
        stdout: stdout.clone(),
        stderr: stderr.clone(),
        kill_with_parent: true,
        extra_fds: Vec::new(),
    };
    let timer = ctx
        .require_env()
        .map_err(|_| "could not load the probe timer")?
        .timer()
        .ok_or("could not load the probe timer")?;
    let (child, sleep) = match select(
        host.processes.spawn(spec),
        timer.sleep_until(ctx.clone(), deadline),
    )
    .await
    {
        Either::Left((result, sleep)) => (
            result.map_err(|_| "could not start the probe process")?,
            sleep,
        ),
        Either::Right(_) => return Err(timed_out),
    };
    let exit = match select(child.wait(), sleep).await {
        Either::Left((result, _)) => result.map_err(|_| "could not wait for the probe process")?,
        Either::Right(_) => {
            let _ = child.signal(libc::SIGKILL);
            let _ = child.wait().await;
            return Err(timed_out);
        }
    };
    let files = files(ctx).map_err(|_| "could not open the host filesystem")?;
    let mut output = files
        .read_file_prefix_async(stdout, 4096)
        .await
        .unwrap_or_default();
    output.extend_from_slice(
        &files
            .read_file_prefix_async(stderr, 4096)
            .await
            .unwrap_or_default(),
    );
    Ok((exit.code, output))
}

/// A new private directory for one probe program.
async fn probe_dir(ctx: &Ctx, host: &SandboxHost) -> Option<PathBuf> {
    use foundation_compact::rng::Rng as _;
    let suffix = {
        let rng = ctx.rng();
        let mut rng = rng.lock().ok()?;
        format!("{:016x}", rng.next_u64())
    };
    let dir = host
        .run_root(ctx)
        .await
        .ok()?
        .join(format!("probe-{suffix}"));
    files(ctx)
        .ok()?
        .create_directory_tree_async(dir.clone(), 0o700)
        .await
        .ok()?;
    Some(dir)
}
