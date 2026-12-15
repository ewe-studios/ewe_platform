//! The Firecracker driver (feature 05).
//!
//! One `firecracker` process is one microVM. The driver starts the process,
//! configures the machine through the API client of feature 04, boots the slave
//! as PID 1 from the artifacts of feature 03, and returns a
//! [`Substrate`](crate::shared::driver::Substrate) with the vsock endpoint.
//!
//! The launch is one `#[task]` state machine. Every wait uses the injected
//! clock and timer. A failed launch leaves no process and no run directory
//! (invariant I5).
//!
//! The module is Linux only: Firecracker needs KVM and the Firecracker program.

use std::os::unix::net::UnixDatagram;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use foundation_compact::Instant;
use foundation_context::Ctx;
use foundation_core::valtron::{
    execute, from_future, send, task, Stream as ValtronStream, TaskStatus,
};
use futures::future::{select, Either};

use super::linked::{self, LinkedRuntime, MONITOR_CHANNEL, MONITOR_ROLE};
#[cfg(feature = "cli")]
use super::published;
use crate::native::artifacts::{
    firecracker_default_root, firecracker_default_root_with_progress, ArtifactStore,
};
use crate::native::driver_files::{
    check_linked_kvm, file_error, files, kvm_is_openable, path_exists, remove_run_dir_logged, tail,
    writable_root_lock, write_run_file,
};
use crate::native::firecracker::client::FirecrackerClient;
use crate::native::firecracker::generated::boot_source::BootSource;
use crate::native::firecracker::generated::default::{InstanceInfo, InstanceInfoState};
use crate::native::firecracker::generated::drives::Drive;
use crate::native::firecracker::generated::machine_config::MachineConfiguration;
use crate::native::firecracker::generated::network_interfaces::NetworkInterface;
use crate::native::firecracker::generated::vsock::Vsock;
use crate::native::firecracker_network::{
    GuestNetworkConfig, NetworkLogShutdown, NetworkRuntime, FRAME_DESCRIPTOR,
};
use crate::shared::driver::{
    Capabilities, CreateProgress, HostCheck, HostReport, LaunchStream, SandboxDriver,
    SlaveEndpoint, StoredRecord, Substrate, SubstrateExit, SubstrateHandle,
};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::host::{ChildProcess, ProcessSpec, SandboxHost};
use crate::shared::ids::{check_socket_path, DriverId, SandboxId};
use crate::shared::limits::SandboxLimits;
use crate::shared::spec::{
    FsType, GuestArch, KernelSource, NetworkMode, RootFs, RootMode, RootSetup, RootSource,
    SandboxSpec,
};
use crate::shared::BoxFuture;
use foundation_nativeapis::native::vfs::{native_fs::NativeFileLock, NativeFs};
use foundation_nativeapis::shared::vfs::{
    AsyncVfsDirectory as _, AsyncVfsFileSystem as _, VfsError, VfsFileType,
};

/// The lowest Firecracker version that this driver accepts.
///
/// The build script reads `ci/sandbox.toml` and sets this value. A packaged
/// build with no `ci/sandbox.toml` accepts every version: the API fields that
/// this driver sends are old and stable.
pub const MIN_FIRECRACKER_VERSION: &str =
    match option_env!("FOUNDATION_SANDBOX_MIN_FIRECRACKER_VERSION") {
        Some(version) => version,
        None => "0.0.0",
    };

/// The vsock port that the slave listens on.
pub const SLAVE_VSOCK_PORT: u32 = 1024;

/// The device name of the root image in the guest.
pub const ROOT_DEVICE: &str = "/dev/vda";

/// The largest guest context identifier that Firecracker accepts.
const MAX_GUEST_CID: u64 = (1_u64 << 31) - 1;

/// The most vCPUs that the driver gives one machine.
const MAX_VCPUS: u8 = 32;

/// One step of the API configuration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigStep {
    /// `PUT /machine-config`.
    MachineConfig,
    /// `PUT /boot-source`.
    BootSource,
    /// `PUT /drives/rootfs`.
    Drive,
    /// `PUT /network-interfaces/eth0`.
    Network,
    /// `PUT /vsock`.
    Vsock,
    /// `PUT /actions` with `InstanceStart`.
    Start,
}

/// Every resolved path and value of one virtual machine.
///
/// The `Prepare` state builds it; later states only read it.
#[derive(Clone, Debug)]
pub struct FcPlan {
    /// The sandbox identifier.
    pub id: SandboxId,
    /// The directory of this VM: sockets and logs.
    pub run_dir: PathBuf,
    /// The protected jail root that contains the host-facing sockets.
    pub jail_root: Option<PathBuf>,
    /// The `firecracker` program.
    pub firecracker: PathBuf,
    /// The guest kernel.
    pub kernel: PathBuf,
    /// The initramfs with the slave as `/init`.
    pub initramfs: PathBuf,
    /// The root image file.
    pub rootfs: PathBuf,
    /// The file system of the root image.
    pub rootfs_type: FsType,
    /// How writes to the root are handled.
    pub root_mode: RootMode,
    /// The number of virtual CPUs.
    pub vcpus: u8,
    /// The memory in mebibytes.
    pub memory_mib: u32,
    /// The guest context identifier.
    pub guest_cid: u32,
    /// The kernel boot arguments.
    pub boot_args: String,
    /// The guest network, when the caller enabled it and the spec asks for it.
    pub network: Option<GuestNetworkConfig>,
    /// Every size and time limit of the sandbox.
    pub limits: SandboxLimits,
    /// The exclusive lock on a writable image. It is held until `cleanup`.
    pub lock: Option<Arc<NativeFileLock>>,
}

impl FcPlan {
    #[cfg(feature = "cli")]
    fn persistent_network(&self) -> Option<&GuestNetworkConfig> {
        self.network
            .as_ref()
            .filter(|network| self.jail_root.is_none() && !network.published_tcp.is_empty())
    }

    /// The API socket path.
    #[must_use]
    pub fn api_socket(&self) -> PathBuf {
        self.jail_root
            .as_ref()
            .unwrap_or(&self.run_dir)
            .join("fc.sock")
    }

    /// The vsock socket path.
    #[must_use]
    pub fn vsock_socket(&self) -> PathBuf {
        self.jail_root
            .as_ref()
            .unwrap_or(&self.run_dir)
            .join("v.sock")
    }

    /// The serial console path.
    #[must_use]
    pub fn console_log(&self) -> PathBuf {
        self.run_dir.join("console.log")
    }

    /// The standard error of the `agent_sandbox fc_net` helper.
    ///
    /// The helper is the process that starts Firecracker, so Firecracker
    /// inherits this stream. A helper that refuses a step writes one line with
    /// the step name, and that line must stay apart from the guest console.
    #[must_use]
    pub fn helper_log(&self) -> PathBuf {
        self.run_dir.join("helper.log")
    }

    /// The VMM log path.
    #[must_use]
    pub fn vmm_log(&self) -> PathBuf {
        self.run_dir.join("vmm.log")
    }

    /// The pid file path.
    #[must_use]
    pub fn pid_file(&self) -> PathBuf {
        self.run_dir.join("pid")
    }
}

/// The boot arguments of one guest.
///
/// `console=ttyS0` puts the kernel and slave messages on the serial port, thus
/// into `console.log`. `reboot=k` and `panic=1` stop the VM when the guest
/// reboots or panics. `ewe.listen=vsock:1024` is the slave listen address.
#[must_use]
pub fn boot_args(arch: GuestArch) -> String {
    let mut args = String::from("console=ttyS0 reboot=k panic=1 quiet ewe.listen=vsock:1024");
    if arch == GuestArch::X86_64 {
        args.push_str(" pci=off i8042.noaux i8042.nomux i8042.dumbkbd");
    }
    args
}

/// Add guest network settings and the unified process role to a kernel line.
#[must_use]
pub fn guest_boot_args(base: &str, network: Option<&str>) -> String {
    let mut quoted = false;
    let mut start = 0;
    let mut delimiter = None;
    for (index, ch) in base.char_indices().chain([(base.len(), ' ')]) {
        if ch == '"' {
            quoted = !quoted;
        } else if !quoted && ch.is_ascii_whitespace() {
            let token = &base[start..index];
            if token == "--" || token == "\"--\"" {
                delimiter = Some((start, index));
                break;
            }
            start = index + ch.len_utf8();
        }
    }
    let (kernel, custom) = delimiter.map_or((base, None), |(start, end)| {
        (&base[..start], Some(&base[end..]))
    });
    let mut output = kernel.trim_end().to_string();
    if let Some(network) = network {
        output.push(' ');
        output.push_str(network);
    }
    output.push_str(" -- slave");
    output.push_str(custom.unwrap_or_default());
    output
}

/// The API of one Firecracker process, so a test can replace it.
pub trait FirecrackerApi: Send + Sync + 'static {
    /// `GET /`: general information about the instance.
    fn describe_instance(&self) -> BoxFuture<'_, SandboxResult<InstanceInfo>>;

    /// `PUT /machine-config`.
    fn put_machine_config<'a>(
        &'a self,
        body: &'a MachineConfiguration,
    ) -> BoxFuture<'a, SandboxResult<()>>;

    /// `PUT /boot-source`.
    fn put_boot_source<'a>(&'a self, body: &'a BootSource) -> BoxFuture<'a, SandboxResult<()>>;

    /// `PUT /drives/{drive_id}`.
    fn put_drive<'a>(&'a self, body: &'a Drive) -> BoxFuture<'a, SandboxResult<()>>;

    /// `PUT /network-interfaces/{iface_id}`.
    fn put_network_interface<'a>(
        &'a self,
        body: &'a NetworkInterface,
    ) -> BoxFuture<'a, SandboxResult<()>>;

    /// `PUT /vsock`.
    fn put_vsock<'a>(&'a self, body: &'a Vsock) -> BoxFuture<'a, SandboxResult<()>>;

    /// `PUT /actions` with `InstanceStart`.
    fn instance_start(&self) -> BoxFuture<'_, SandboxResult<()>>;
}

/// The type of a factory that makes the API client of one process.
#[allow(
    clippy::type_complexity,
    reason = "the factory type is the design of feature 05, section 6.5"
)]
pub type FirecrackerApiFactory = Arc<
    dyn Fn(&Ctx, &Path, &SandboxLimits) -> SandboxResult<Arc<dyn FirecrackerApi>> + Send + Sync,
>;

impl FirecrackerApi for FirecrackerClient {
    fn describe_instance(&self) -> BoxFuture<'_, SandboxResult<InstanceInfo>> {
        Box::pin(async move { FirecrackerClient::describe_instance(self).await })
    }

    fn put_machine_config<'a>(
        &'a self,
        body: &'a MachineConfiguration,
    ) -> BoxFuture<'a, SandboxResult<()>> {
        Box::pin(async move { FirecrackerClient::put_machine_config(self, body).await })
    }

    fn put_boot_source<'a>(&'a self, body: &'a BootSource) -> BoxFuture<'a, SandboxResult<()>> {
        Box::pin(async move { FirecrackerClient::put_boot_source(self, body).await })
    }

    fn put_drive<'a>(&'a self, body: &'a Drive) -> BoxFuture<'a, SandboxResult<()>> {
        Box::pin(async move { FirecrackerClient::put_drive(self, body).await })
    }

    fn put_network_interface<'a>(
        &'a self,
        body: &'a NetworkInterface,
    ) -> BoxFuture<'a, SandboxResult<()>> {
        Box::pin(async move { FirecrackerClient::put_network_interface(self, body).await })
    }

    fn put_vsock<'a>(&'a self, body: &'a Vsock) -> BoxFuture<'a, SandboxResult<()>> {
        Box::pin(async move { FirecrackerClient::put_vsock(self, body).await })
    }

    fn instance_start(&self) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(async move { FirecrackerClient::instance_start(self).await })
    }
}

/// The Firecracker driver.
pub struct FirecrackerDriver {
    api_factory: FirecrackerApiFactory,
    min_version: String,
    boot_args: Option<String>,
    /// The guest network. `None` keeps the driver without one, and a spec that asks
    /// for [`NetworkMode::Host`] is refused.
    network: Option<GuestNetworkConfig>,
}

impl Default for FirecrackerDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for FirecrackerDriver {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("FirecrackerDriver")
            .field("min_version", &self.min_version)
            .finish_non_exhaustive()
    }
}

impl FirecrackerDriver {
    /// A driver with the real API client.
    #[must_use]
    pub fn new() -> Self {
        Self {
            api_factory: Arc::new(|ctx, socket, limits| {
                let client = FirecrackerClient::new(ctx, socket, limits)?;
                Ok(Arc::new(client) as Arc<dyn FirecrackerApi>)
            }),
            min_version: MIN_FIRECRACKER_VERSION.to_string(),
            boot_args: None,
            network: None,
        }
    }

    /// A driver with a factory for the API client. Tests use it.
    #[must_use]
    pub fn with_api_factory(factory: FirecrackerApiFactory) -> Self {
        Self {
            api_factory: factory,
            min_version: MIN_FIRECRACKER_VERSION.to_string(),
            boot_args: None,
            network: None,
        }
    }

    /// Give the driver a guest network with `config`.
    ///
    /// A sandbox with [`NetworkMode::Host`] then gets an Ethernet interface on a TAP
    /// device in a private network namespace. The guest reaches the Transmission
    /// Control Protocol (TCP) and User Datagram Protocol (UDP) ports in `config`
    /// through the user-space stack of this process; it has no other host route. A
    /// host that cannot make a user and network namespace, or that has no
    /// `agent_sandbox fc_net` program, fails the launch with a clear error.
    #[must_use]
    pub fn with_network(mut self, config: GuestNetworkConfig) -> Self {
        self.network = Some(config);
        self
    }

    /// Whether this driver has a guest network configuration.
    #[must_use]
    pub fn has_network(&self) -> bool {
        self.network.is_some()
    }

    /// A driver that boots the guest with `args` instead of the default line.
    ///
    /// A guest that cannot start test uses it, for example with
    /// `ewe.listen=bad`.
    #[must_use]
    pub fn with_boot_args(mut self, args: impl Into<String>) -> Self {
        self.boot_args = Some(args.into());
        self
    }

    /// The lowest accepted Firecracker version.
    #[must_use]
    pub fn min_version(&self) -> &str {
        &self.min_version
    }
}

/// The capabilities of this driver (feature section 6.6).
#[must_use]
pub fn capabilities() -> Capabilities {
    Capabilities {
        rootfs_directory: false,
        rootfs_ext4: true,
        rootfs_squashfs: true,
        rootfs_container_image: false,
        root_modes: vec![RootMode::Overlay, RootMode::ReadOnly, RootMode::Writable],
        host_mounts: false,
        network_none: true,
        network_host: false,
        max_vcpus: MAX_VCPUS,
    }
}

impl SandboxDriver for FirecrackerDriver {
    fn id(&self) -> DriverId {
        DriverId::Firecracker
    }

    fn default_root(&self, ctx: Ctx) -> BoxFuture<'_, SandboxResult<RootFs>> {
        Box::pin(async move {
            firecracker_default_root(&ctx)
                .await
                .map(RootFs::SquashfsImage)
        })
    }

    fn default_root_with_progress<'a>(
        &'a self,
        ctx: Ctx,
        progress: &'a mut futures::channel::mpsc::Sender<CreateProgress>,
    ) -> BoxFuture<'a, SandboxResult<RootFs>> {
        Box::pin(async move {
            firecracker_default_root_with_progress(&ctx, Some(progress))
                .await
                .map(RootFs::SquashfsImage)
        })
    }

    fn check_kernel(
        &self,
        ctx: Ctx,
        kernel: Option<KernelSource>,
    ) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(async move {
            // Resolve the default before the manager starts the VM boot deadline.
            let host = SandboxHost::from_ctx(&ctx)?;
            let files = files(&ctx)?;
            let store = ArtifactStore::new(ctx, host.config.cache_dir.clone())
                .with_limits(host.config.artifact_limits.clone());
            resolve_kernel(&store, &files, kernel.as_ref()).await?;
            Ok(())
        })
    }

    fn check_kernel_with_progress<'a>(
        &'a self,
        ctx: Ctx,
        kernel: Option<KernelSource>,
        progress: &'a mut futures::channel::mpsc::Sender<CreateProgress>,
    ) -> BoxFuture<'a, SandboxResult<()>> {
        if kernel.is_some() {
            return self.check_kernel(ctx, kernel);
        }
        Box::pin(async move {
            use crate::native::artifacts::{manifest, prepare_firecracker_artifact};
            use crate::shared::driver::CreateArtifact;

            let host = SandboxHost::from_ctx(&ctx)?;
            let store = ArtifactStore::new(ctx, host.config.cache_dir.clone())
                .with_limits(host.config.artifact_limits.clone());
            prepare_firecracker_artifact(
                &store,
                manifest::firecracker_kernel(GuestArch::host()).spec(),
                CreateArtifact::Kernel,
                progress,
            )
            .await?;
            Ok(())
        })
    }

    fn probe(&self, ctx: Ctx) -> BoxFuture<'static, HostReport> {
        let min_version = self.min_version.clone();
        let network = self.network.is_some();
        Box::pin(async move {
            let mut capabilities = capabilities();
            // The guest network needs a user and network namespace and `/dev/net/tun`.
            // The driver reports it only when the caller configured it.
            capabilities.network_host = network;
            let (Ok(host), Ok(files)) = (SandboxHost::from_ctx(&ctx), files(&ctx)) else {
                return HostReport {
                    driver: DriverId::Firecracker,
                    usable: false,
                    checks: vec![HostCheck {
                        name: "host".to_string(),
                        ok: false,
                        message: "the sandbox host is not configured".to_string(),
                    }],
                    capabilities,
                };
            };
            let mut checks = Vec::new();

            let linked = ctx.get::<LinkedRuntime>();
            let kvm = probe_kvm(&files, linked.is_some()).await;
            let kvm_ok = kvm.ok;
            checks.push(kvm);

            let program = linked.as_ref().map_or_else(
                || host.config.firecracker_path.clone(),
                |value| Some(value.program.clone()),
            );
            let present = match &program {
                Some(path) => path_exists(&files, path).await,
                None => false,
            };
            let version = if let Some(linked) = &linked {
                present.then(|| linked.version.to_string())
            } else if present {
                probe_version(&ctx, &host).await
            } else {
                None
            };
            let firecracker_ok = present && version.is_some();
            checks.push(HostCheck {
                name: "firecracker".to_string(),
                ok: firecracker_ok,
                message: match (&program, &version) {
                    (_, Some(version)) if linked.is_some() => {
                        format!("linked Firecracker {version}")
                    }
                    (_, Some(version)) => format!("Firecracker {version}"),
                    (Some(path), None) if present => {
                        format!("{} did not print a version", path.display())
                    }
                    (Some(path), None) => format!("{} does not exist", path.display()),
                    (None, None) => "no firecracker program on PATH".to_string(),
                },
            });

            let version_ok = version
                .as_deref()
                .is_some_and(|found| version_at_least(found, &min_version));
            checks.push(HostCheck {
                name: "firecracker_version".to_string(),
                ok: version_ok,
                message: match &version {
                    Some(found) => format!("{found} is at least {min_version}"),
                    None => format!("no version to compare with {min_version}"),
                },
            });

            let slave = match &host.config.slave_path {
                Some(path) => path_exists(&files, path).await,
                None => false,
            };
            checks.push(HostCheck {
                name: "slave".to_string(),
                ok: slave,
                message: match &host.config.slave_path {
                    Some(path) if slave => format!("the slave is at {}", path.display()),
                    Some(path) => format!("no slave at {}", path.display()),
                    None => "no slave program configured".to_string(),
                },
            });

            checks.push(HostCheck {
                name: "vcpu_rule".to_string(),
                ok: true,
                message: "1 vCPU or an even number".to_string(),
            });

            HostReport {
                driver: DriverId::Firecracker,
                usable: kvm_ok && firecracker_ok && version_ok && slave,
                checks,
                capabilities,
            }
        })
    }

    fn launch(
        &self,
        ctx: Ctx,
        id: SandboxId,
        spec: SandboxSpec,
        deadline: Instant,
    ) -> LaunchStream {
        let guard = Arc::new(LaunchGuard {
            #[cfg(all(feature = "images", feature = "cli"))]
            build_snapshot: spec.build_snapshot,
            inner: Mutex::new(None),
            #[cfg(feature = "cli")]
            publication: Mutex::new(None),
        });
        let state = FcState {
            launch: FcLaunch::Prepare {
                ctx,
                id,
                spec,
                deadline,
                boot_args: self.boot_args.clone(),
                network: self.network.clone(),
            },
            guard,
            api_factory: Arc::clone(&self.api_factory),
        };
        match execute(fc_launch::new(state), None) {
            Ok(iterator) => Box::new(iterator),
            Err(error) => {
                let error: SandboxResult<Substrate> = Err(SandboxError::Io {
                    op: "launch firecracker".to_string(),
                    message: error.to_string(),
                }
                .into());
                Box::new(std::iter::once(ValtronStream::Next(error)))
            }
        }
    }

    fn attach(
        &self,
        ctx: Ctx,
        record: &StoredRecord,
    ) -> BoxFuture<'_, SandboxResult<Option<Substrate>>> {
        let record = record.clone();
        Box::pin(async move {
            if record.driver != DriverId::Firecracker {
                return Ok(None);
            }
            let host = SandboxHost::from_ctx(&ctx)?;
            let run_dir = host.run_root(&ctx).await?.join(record.id.as_str());
            let fs = files(&ctx)?;
            // The jail supervisor still owns its original controller channel.
            #[cfg(feature = "cli")]
            if super::jailer::policy(&ctx, record.spec.firecracker_launch)?.is_some() {
                return Ok(None);
            }
            #[cfg(not(feature = "cli"))]
            if !record.spec.firecracker_launch.is_default() {
                return Ok(None);
            }
            let endpoint = SlaveEndpoint::FirecrackerVsock {
                uds: run_dir.join("v.sock"),
                port: SLAVE_VSOCK_PORT,
            };
            let api_path = run_dir.join("fc.sock");
            let limits = &record.spec.limits;
            #[cfg(feature = "cli")]
            let published =
                record.spec.network == NetworkMode::Host && !record.spec.published_tcp.is_empty();
            #[cfg(not(feature = "cli"))]
            let published = false;
            let ready = record.state == crate::shared::control::SandboxState::Ready;
            if published && ready && record.endpoint.as_ref() != Some(&endpoint) {
                return Err(
                    publication_identity_error("the published guest endpoint has changed").into(),
                );
            }

            #[cfg(feature = "cli")]
            let publication = if published {
                let Some(owner) = published::recover(&ctx, &host, &run_dir, &record).await? else {
                    return Ok(None);
                };
                Some((owner.helper, owner.monitor, owner.dns_proxy))
            } else {
                None
            };
            #[cfg(not(feature = "cli"))]
            let publication = None;

            let (process, monitor, dns_proxy) = if let Some(owner) = publication {
                owner
            } else {
                let Some(monitor) =
                    recover_direct(&ctx, &host, &fs, &run_dir, &record, &endpoint).await?
                else {
                    return Ok(None);
                };
                (Arc::clone(&monitor), monitor, None)
            };
            let api = (self.api_factory)(&ctx, &api_path, limits)?;
            if !matches_runtime(&ctx, api.as_ref(), &record, !published || ready).await?
                || monitor.try_wait()?.is_some()
                || process.try_wait()?.is_some()
            {
                if published {
                    return Err(publication_identity_error(
                        "cannot confirm the live guest matches the saved record",
                    )
                    .into());
                }
                return Ok(None);
            }
            let (image, fstype) = match &record.spec.rootfs {
                RootFs::Ext4Image(path) => (path, FsType::Ext4),
                RootFs::SquashfsImage(path) => (path, FsType::Squashfs),
                _ if published => {
                    return Err(publication_identity_error(
                        "the published guest root image has changed",
                    )
                    .into());
                }
                _ => return Ok(None),
            };
            let mode = record.spec.root_mode;
            let lock = if mode == RootMode::Writable && !published {
                let image = child_path(&fs, image.clone()).await?;
                Some(writable_root_lock(&fs, &image).await?)
            } else {
                None
            };
            let handle = FcHandle::new(ctx, process, fs, run_dir, lock, None)
                .with_publication(dns_proxy, published.then_some(limits.shutdown_grace));
            Ok(Some(Substrate {
                endpoint,
                root: RootSetup {
                    source: RootSource::BlockDevice {
                        device: ROOT_DEVICE.to_string(),
                        fstype,
                    },
                    mode,
                },
                mounts: Vec::new(),
                handle: Box::new(handle),
            }))
        })
    }
}

async fn recover_direct(
    ctx: &Ctx,
    host: &SandboxHost,
    fs: &NativeFs,
    run_dir: &Path,
    record: &StoredRecord,
    endpoint: &SlaveEndpoint,
) -> SandboxResult<Option<Arc<dyn ChildProcess>>> {
    if record.spec.network != NetworkMode::None || !record.spec.published_tcp.is_empty() {
        return Ok(None);
    }
    let Some(pid) = live_monitor_pid(host, fs, run_dir).await? else {
        return Ok(None);
    };
    if record.endpoint.as_ref() != Some(endpoint) {
        return Ok(None);
    }
    host.processes.recover(
        ctx.clone(),
        pid,
        &[&run_dir.join("fc.sock"), &run_dir.join("v.sock")],
        record.spec.limits.start_retry_backoff,
    )
}

async fn matches_runtime(
    ctx: &Ctx,
    api: &dyn FirecrackerApi,
    record: &StoredRecord,
    require_running: bool,
) -> SandboxResult<bool> {
    let timer = ctx
        .require_env()
        .ok()
        .and_then(|env| env.timer())
        .ok_or(SandboxError::HostNotConfigured)?;
    let timeout = timer.sleep_until(
        ctx.clone(),
        ctx.clock().now() + record.spec.limits.rpc_timeout,
    );
    let Either::Left((result, _)) = select(api.describe_instance(), timeout).await else {
        return Ok(false);
    };
    let info = result?;
    Ok(info.app_name.eq_ignore_ascii_case("firecracker")
        && info.id == record.id.as_str()
        && (!require_running || matches!(info.state, InstanceInfoState::Running)))
}

fn publication_identity_error(message: &str) -> SandboxError {
    SandboxError::Io {
        op: "verify the published Firecracker guest".into(),
        message: message.into(),
    }
}

/// Only remove a dead monitor directory when neither socket remains.
async fn live_monitor_pid(
    host: &SandboxHost,
    fs: &NativeFs,
    run_dir: &Path,
) -> SandboxResult<Option<u32>> {
    let path = run_dir.join("pid");
    let missing = |error: &VfsError| {
        matches!(error, VfsError::NotFound { .. })
            || matches!(error, VfsError::Io { source } if source.kind() == std::io::ErrorKind::NotFound)
    };
    // Read one byte beyond the longest decimal process identifier.
    let bytes = match fs
        .read_file_prefix_async(path, u64::from(u32::MAX.ilog10()) + 2)
        .await
    {
        Ok(bytes) => bytes,
        Err(error) if missing(error.current_context()) => return Ok(None),
        Err(error) => return Err(file_error("read Firecracker process identifier", error).into()),
    };
    let Some(pid) = std::str::from_utf8(&bytes)
        .ok()
        .and_then(|text| text.parse::<u32>().ok())
        .filter(|pid| *pid != 0 && pid.to_string().as_bytes() == bytes)
    else {
        return Ok(None);
    };
    if host.processes.is_running(pid) {
        return Ok(Some(pid));
    }
    for socket in ["fc.sock", "v.sock"] {
        match fs.stat_path_async(run_dir.join(socket)).await {
            Ok(_) => return Ok(None),
            Err(error) if missing(error.current_context()) => {}
            Err(error) => return Err(file_error("check Firecracker socket", error).into()),
        }
    }
    fs.remove_directory_tree_async(run_dir.to_owned())
        .await
        .map_err(|error| file_error("remove dead Firecracker run directory", error))?;
    Ok(None)
}

/// One step of the launch.
pub enum FcLaunch {
    /// Resolve the artifacts and make the run directory.
    Prepare {
        /// The injected context.
        ctx: Ctx,
        /// The sandbox identifier.
        id: SandboxId,
        /// The caller's spec.
        spec: SandboxSpec,
        /// The one deadline of the create.
        deadline: Instant,
        /// Boot arguments that replace the default line, when a test sets them.
        boot_args: Option<String>,
        /// The guest network configuration, when the driver has one.
        network: Option<GuestNetworkConfig>,
    },
    /// Start the `firecracker` process.
    Spawn {
        /// The injected context.
        ctx: Ctx,
        /// The resolved plan.
        plan: FcPlan,
        /// The one deadline of the create.
        deadline: Instant,
    },
    /// Wait for the API socket to answer.
    AwaitApi {
        /// The injected context.
        ctx: Ctx,
        /// The resolved plan.
        plan: FcPlan,
        /// The VMM process.
        vmm: Arc<dyn ChildProcess>,
        /// The API client.
        api: Arc<dyn FirecrackerApi>,
        /// The guest link, when the plan has one.
        network: Option<NetworkRuntime>,
        /// The one deadline of the create.
        deadline: Instant,
        /// How many API attempts already failed.
        attempt: u32,
    },
    /// Send the next API call.
    Configure {
        /// The injected context.
        ctx: Ctx,
        /// The resolved plan.
        plan: FcPlan,
        /// The VMM process.
        vmm: Arc<dyn ChildProcess>,
        /// The API client.
        api: Arc<dyn FirecrackerApi>,
        /// The guest link, when the plan has one.
        network: Option<NetworkRuntime>,
        /// The next call.
        step: ConfigStep,
    },
    /// Give the ready substrate on the next step, after the boot progress.
    EmitReady {
        /// The ready substrate.
        substrate: Substrate,
    },
    /// The launch is done.
    Done,
}

/// The state of the launch task: the step, the clean-up guard and the factory.
pub struct FcState {
    /// The current step.
    pub launch: FcLaunch,
    /// The guard that kills the process when the task ends before the result.
    pub guard: Arc<LaunchGuard>,
    /// The factory that makes the API client of this process.
    pub api_factory: FirecrackerApiFactory,
}

type Status = TaskStatus<SandboxResult<Substrate>, CreateProgress>;

/// One transition of the launch state machine.
#[task]
pub async fn fc_launch(
    ctx: Ctx,
    state: FcState,
) -> Option<(
    FcState,
    TaskStatus<SandboxResult<Substrate>, CreateProgress>,
)> {
    // The executor gives its own context. Every clock and timer read must use
    // the context that the driver injected, which the state holds.
    drop(ctx);
    let FcState {
        launch,
        guard,
        api_factory,
    } = state;
    let next = match launch {
        FcLaunch::Prepare {
            ctx,
            id,
            spec,
            deadline,
            boot_args,
            network,
        } => {
            prepare(
                ctx,
                guard,
                api_factory,
                id,
                spec,
                deadline,
                boot_args,
                network,
            )
            .await
        }
        FcLaunch::Spawn {
            ctx,
            plan,
            deadline,
        } => spawn(ctx, guard, api_factory, plan, deadline).await,
        FcLaunch::AwaitApi {
            ctx,
            plan,
            vmm,
            api,
            network,
            deadline,
            attempt,
        } => {
            await_api(
                ctx,
                guard,
                api_factory,
                plan,
                vmm,
                api,
                network,
                deadline,
                attempt,
            )
            .await
        }
        FcLaunch::Configure {
            ctx,
            plan,
            vmm,
            api,
            network,
            step,
        } => configure(ctx, guard, api_factory, plan, vmm, api, network, step).await,
        FcLaunch::EmitReady { substrate } => (
            FcState {
                launch: FcLaunch::Done,
                guard,
                api_factory,
            },
            TaskStatus::Ready(Ok(substrate)),
        ),
        FcLaunch::Done => return None,
    };
    Some(next)
}

#[allow(
    clippy::too_many_arguments,
    reason = "one transition carries the state fields that the design names"
)]
async fn prepare(
    ctx: Ctx,
    guard: Arc<LaunchGuard>,
    api_factory: FirecrackerApiFactory,
    id: SandboxId,
    spec: SandboxSpec,
    deadline: Instant,
    boot_args: Option<String>,
    network: Option<GuestNetworkConfig>,
) -> (FcState, Status) {
    let Some(timer) = ctx.require_env().ok().and_then(|env| env.timer()) else {
        return fail(guard, api_factory, SandboxError::HostNotConfigured, &ctx).await;
    };
    let work = prepare_plan(
        &ctx,
        &guard,
        &id,
        &spec,
        boot_args.as_deref(),
        network.as_ref(),
    );
    let outcome = match select(Box::pin(work), timer.sleep_until(ctx.clone(), deadline)).await {
        Either::Left((result, _)) => Some(result),
        Either::Right(_) => None,
    };
    match outcome {
        Some(Ok(plan)) => (
            FcState {
                launch: FcLaunch::Spawn {
                    ctx,
                    plan,
                    deadline,
                },
                guard,
                api_factory,
            },
            TaskStatus::Pending(CreateProgress::Preparing),
        ),
        Some(Err(error)) => fail(guard, api_factory, error.current_context().clone(), &ctx).await,
        None => {
            fail(
                guard,
                api_factory,
                SandboxError::BootTimeout {
                    stage: "artifacts".to_string(),
                    log_tail: Vec::new(),
                },
                &ctx,
            )
            .await
        }
    }
}

#[allow(
    clippy::too_many_lines,
    reason = "the spawn steps run in order and share the launch guard and API factory"
)]
async fn spawn(
    ctx: Ctx,
    guard: Arc<LaunchGuard>,
    api_factory: FirecrackerApiFactory,
    plan: FcPlan,
    deadline: Instant,
) -> (FcState, Status) {
    let host = match SandboxHost::from_ctx(&ctx) {
        Ok(host) => host,
        Err(error) => {
            return fail(guard, api_factory, error.current_context().clone(), &ctx).await;
        }
    };
    let files = match files(&ctx) {
        Ok(files) => files,
        Err(error) => return fail(guard, api_factory, error.current_context().clone(), &ctx).await,
    };
    let mut vmm_args = vec![
        "--api-sock".to_string(),
        plan.api_socket().display().to_string(),
        "--id".to_string(),
        plan.id.to_string(),
        "--log-path".to_string(),
        plan.vmm_log().display().to_string(),
        "--level".to_string(),
        "Warning".to_string(),
    ];
    let linked = ctx.get::<LinkedRuntime>().is_some();
    let jailed = plan.jail_root.is_some();
    #[cfg(feature = "cli")]
    let (jail_control, mut jail_fd) = if jailed {
        match super::jailer::Control::pair() {
            Ok((control, fd)) => (Some(control), Some((super::jailer::CONTROL_DESCRIPTOR, fd))),
            Err(error) => {
                let error = SandboxError::Io {
                    op: "make the Firecracker jail control channel".to_string(),
                    message: error.to_string(),
                };
                return fail(guard, api_factory, error, &ctx).await;
            }
        }
    } else {
        (None, None)
    };
    let (vmm, network): (Arc<dyn ChildProcess>, Option<NetworkRuntime>) = if let Some(config) =
        &plan.network
    {
        let helper = if jailed {
            Some(plan.firecracker.clone())
        } else {
            host.config.firecracker_net_path.clone()
        };
        let Some(helper) = helper else {
            let error = SandboxError::BinaryNotFound {
                name: "agent_sandbox fc_net".to_string(),
            };
            return fail(guard, api_factory, error, &ctx).await;
        };
        if !path_exists(&files, &helper).await {
            let error = SandboxError::BinaryNotFound {
                name: helper.display().to_string(),
            };
            return fail(guard, api_factory, error, &ctx).await;
        }
        #[cfg(feature = "cli")]
        let persistent = if plan.persistent_network().is_some() {
            match spawn_published(
                &ctx,
                &host,
                &plan,
                &guard,
                helper.clone(),
                &vmm_args,
                deadline,
            )
            .await
            {
                Ok(process) => Some(process),
                Err(error) => {
                    return fail(guard, api_factory, error.current_context().clone(), &ctx).await
                }
            }
        } else {
            None
        };
        #[cfg(not(feature = "cli"))]
        let persistent: Option<Arc<dyn ChildProcess>> = None;
        if let Some(process) = persistent {
            (process, None)
        } else {
            let (frames, child_end) = match UnixDatagram::pair() {
                Ok(pair) => pair,
                Err(error) => {
                    let error = SandboxError::Io {
                        op: "make the frame channel".to_string(),
                        message: error.to_string(),
                    };
                    return fail(guard, api_factory, error, &ctx).await;
                }
            };
            let child_fd: std::os::fd::OwnedFd = child_end.into();
            let mut args = config.helper_args();
            args.insert(0, "fc_net".to_string());
            args.push(plan.firecracker.display().to_string());
            if jailed {
                #[cfg(feature = "cli")]
                args.push(super::jailer::SUPERVISOR_ROLE.to_string());
            } else {
                if linked {
                    args.push(MONITOR_ROLE.to_string());
                }
                args.extend(vmm_args);
            }
            let extra_fds = vec![(FRAME_DESCRIPTOR, child_fd)];
            #[cfg(feature = "cli")]
            let extra_fds = extra_fds.into_iter().chain(jail_fd.take()).collect();
            let spec = ProcessSpec {
                program: helper,
                args,
                env: Vec::new(),
                cwd: plan.run_dir.clone(),
                stdout: plan.console_log(),
                // The helper names the step that the runner refused on this stream.
                stderr: plan.helper_log(),
                kill_with_parent: true,
                extra_fds,
            };
            match host.processes.spawn(spec).await {
                Ok(child) => match NetworkRuntime::start(
                    config,
                    frames,
                    &ctx,
                    Some(plan.run_dir.join("network.log")),
                ) {
                    Ok(runtime) => (Arc::from(child), Some(runtime)),
                    Err(error) => {
                        let _ = child.signal(libc::SIGKILL);
                        let _ = child.wait().await;
                        return fail(guard, api_factory, error.current_context().clone(), &ctx)
                            .await;
                    }
                },
                Err(error) => {
                    return fail(guard, api_factory, error.current_context().clone(), &ctx).await;
                }
            }
        }
    } else {
        let extra_fds = if jailed {
            #[cfg(feature = "cli")]
            {
                vmm_args = vec![super::jailer::SUPERVISOR_ROLE.to_string()];
                jail_fd.take().into_iter().collect()
            }
            #[cfg(not(feature = "cli"))]
            Vec::new()
        } else if linked {
            match linked::channel(&vmm_args) {
                Ok(channel) => {
                    vmm_args = vec![MONITOR_ROLE.to_string()];
                    vec![(MONITOR_CHANNEL, channel)]
                }
                Err(error) => {
                    let error = SandboxError::Io {
                        op: "make the linked Firecracker launch channel".into(),
                        message: error.to_string(),
                    };
                    return fail(guard, api_factory, error, &ctx).await;
                }
            }
        } else {
            Vec::new()
        };
        let spec = ProcessSpec {
            program: plan.firecracker.clone(),
            args: vmm_args,
            env: Vec::new(),
            cwd: plan.run_dir.clone(),
            stdout: plan.console_log(),
            stderr: plan.console_log(),
            kill_with_parent: !jailed,
            extra_fds,
        };
        match host.processes.spawn(spec).await {
            Ok(vmm) => (Arc::from(vmm), None),
            Err(error) => {
                return fail(guard, api_factory, error.current_context().clone(), &ctx).await;
            }
        }
    };
    #[cfg(feature = "cli")]
    let vmm = if let Some(control) = jail_control {
        let policy = ctx
            .get::<LinkedRuntime>()
            .and_then(|runtime| runtime.jailer.as_ref().ok().cloned())
            .expect("jail policy selected during preparation");
        let launch = super::jailer::Launch {
            id: plan.id.clone(),
            policy,
            jailer: host.config.cache_dir.join("tools/jailer"),
            jailer_sha256: super::jailer::digest().to_string(),
            kernel: plan.kernel.clone(),
            initramfs: plan.initramfs.clone(),
            disk: plan.rootfs.clone(),
            writable: plan.root_mode == RootMode::Writable,
            #[cfg(feature = "images")]
            build_snapshot: guard.build_snapshot,
            console: plan.console_log(),
            tap: plan.network.as_ref().map(|network| network.tap.clone()),
            memory_mib: plan.memory_mib,
            vcpus: plan.vcpus,
        };
        let patience = deadline.saturating_duration_since(ctx.clock().now());
        match control.start(Arc::clone(&vmm), launch, patience).await {
            Ok(child) => child,
            Err(error) => {
                let _ = vmm.wait().await;
                return fail(guard, api_factory, error.current_context().clone(), &ctx).await;
            }
        }
    } else {
        vmm
    };
    guard.arm_vmm(Arc::clone(&vmm), network.as_ref(), plan.lock.clone());
    if let Err(error) =
        write_run_file(&files, &plan.pid_file(), vmm.pid().to_string().into_bytes()).await
    {
        return fail(guard, api_factory, error.current_context().clone(), &ctx).await;
    }
    let api = match (api_factory)(&ctx, &plan.api_socket(), &plan.limits) {
        Ok(api) => api,
        Err(error) => {
            return fail(guard, api_factory, error.current_context().clone(), &ctx).await;
        }
    };
    (
        FcState {
            launch: FcLaunch::AwaitApi {
                ctx,
                plan,
                vmm,
                api,
                network,
                deadline,
                attempt: 0,
            },
            guard,
            api_factory,
        },
        TaskStatus::Pending(CreateProgress::SubstrateStarted),
    )
}

#[cfg(feature = "cli")]
async fn spawn_published(
    ctx: &Ctx,
    host: &SandboxHost,
    plan: &FcPlan,
    guard: &LaunchGuard,
    helper: PathBuf,
    vmm_args: &[String],
    deadline: Instant,
) -> SandboxResult<Arc<dyn ChildProcess>> {
    let Some(config) = plan.persistent_network() else {
        return Err(SandboxError::UnsupportedNetwork.into());
    };
    let mut args = Vec::new();
    if ctx.get::<LinkedRuntime>().is_some() {
        args.push(MONITOR_ROLE.to_string());
    }
    args.extend(vmm_args.iter().cloned());
    let launch = published::Launch {
        id: plan.id.clone(),
        config: config.clone(),
        program: plan.firecracker.clone(),
        args,
        writable_root: (plan.root_mode == RootMode::Writable).then(|| plan.rootfs.clone()),
        limits: plan.limits.clone(),
    };
    let start = published::prepare(
        ctx,
        launch,
        helper,
        plan.run_dir.clone(),
        plan.console_log(),
        plan.helper_log(),
        deadline.saturating_duration_since(ctx.clock().now()),
    )?;
    let child: Arc<dyn ChildProcess> = Arc::from(host.processes.spawn(start.spec).await?);
    let startup: Arc<dyn ChildProcess> = Arc::new(published::PublishedProcess {
        child: Arc::clone(&child),
        identity: Arc::clone(&child),
        monitor: None,
    });
    guard.arm_publication(startup, ctx.clone(), plan.limits.shutdown_grace);
    let channel = published::wait_for_start(
        start.channel,
        start.body,
        deadline.saturating_duration_since(ctx.clock().now()),
    )
    .await?;
    let socket = plan.run_dir.join(published::SOCKET);
    let Some(identity) = host.processes.recover(
        ctx.clone(),
        child.pid(),
        &[&socket],
        plan.limits.start_retry_backoff,
    )?
    else {
        return Err(publication_identity_error(
            "the publication socket differs from the launched child",
        )
        .into());
    };
    let monitor = published::pin_starting_monitor(
        ctx,
        host,
        &plan.run_dir,
        &plan.id,
        child.pid(),
        &plan.limits,
    )
    .await?;
    let helper: Arc<dyn ChildProcess> = Arc::new(published::PublishedProcess {
        child,
        identity,
        monitor: Some(monitor),
    });
    guard.arm_publication(Arc::clone(&helper), ctx.clone(), plan.limits.shutdown_grace);
    guard.set_publication(channel);
    Ok(helper)
}

/// One candidate of the API wait.
enum ApiWait {
    /// The API answered.
    Describe(SandboxResult<InstanceInfo>),
    /// The VMM process ended.
    Exit(Option<crate::shared::host::ProcessExit>),
    /// The launch deadline passed.
    Deadline,
}

#[allow(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    reason = "one transition carries the state fields and the three racing waits that the design names"
)]
async fn await_api(
    ctx: Ctx,
    guard: Arc<LaunchGuard>,
    api_factory: FirecrackerApiFactory,
    plan: FcPlan,
    vmm: Arc<dyn ChildProcess>,
    api: Arc<dyn FirecrackerApi>,
    network: Option<NetworkRuntime>,
    deadline: Instant,
    attempt: u32,
) -> (FcState, Status) {
    if let Ok(Some(exit)) = vmm.try_wait() {
        let log_tail = log_tail(&ctx, &plan).await;
        let error = SandboxError::SubstrateExited {
            code: exit.code,
            log_tail,
        };
        return fail(guard, api_factory, error, &ctx).await;
    }
    if ctx.clock().now() >= deadline {
        let error = SandboxError::BootTimeout {
            stage: "api".to_string(),
            log_tail: log_tail(&ctx, &plan).await,
        };
        return fail(guard, api_factory, error, &ctx).await;
    }
    let Some(timer) = ctx.require_env().ok().and_then(|env| env.timer()) else {
        return fail(guard, api_factory, SandboxError::HostNotConfigured, &ctx).await;
    };
    let describe: std::pin::Pin<Box<dyn std::future::Future<Output = ApiWait> + Send>> = {
        let api = Arc::clone(&api);
        Box::pin(async move { ApiWait::Describe(api.describe_instance().await) })
    };
    let exit: std::pin::Pin<Box<dyn std::future::Future<Output = ApiWait> + Send>> = {
        let vmm = Arc::clone(&vmm);
        Box::pin(async move { ApiWait::Exit(vmm.wait().await.ok()) })
    };
    let deadline_wait: std::pin::Pin<Box<dyn std::future::Future<Output = ApiWait> + Send>> = {
        let ctx = ctx.clone();
        Box::pin(async move {
            timer.sleep_until(ctx, deadline).await;
            ApiWait::Deadline
        })
    };
    let (candidate, _index, _rest) =
        futures::future::select_all(vec![describe, exit, deadline_wait]).await;
    match candidate {
        ApiWait::Describe(Ok(_)) => (
            FcState {
                launch: FcLaunch::Configure {
                    ctx,
                    plan,
                    vmm,
                    api,
                    network,
                    step: ConfigStep::MachineConfig,
                },
                guard,
                api_factory,
            },
            TaskStatus::Ignore,
        ),
        ApiWait::Describe(Err(_)) => {
            let backoff = retry_backoff(
                attempt,
                Duration::from_millis(5),
                Duration::from_millis(100),
            );
            let Some(timer) = ctx.require_env().ok().and_then(|env| env.timer()) else {
                return fail(guard, api_factory, SandboxError::HostNotConfigured, &ctx).await;
            };
            let wait_until = ctx.clock().now() + backoff;
            timer.sleep_until(ctx.clone(), wait_until).await;
            (
                FcState {
                    launch: FcLaunch::AwaitApi {
                        ctx,
                        plan,
                        vmm,
                        api,
                        network,
                        deadline,
                        attempt: attempt.saturating_add(1),
                    },
                    guard,
                    api_factory,
                },
                TaskStatus::Ignore,
            )
        }
        ApiWait::Exit(exit) => {
            let exit = exit.unwrap_or(crate::shared::host::ProcessExit {
                code: None,
                signal: None,
            });
            let error = SandboxError::SubstrateExited {
                code: exit.code,
                log_tail: log_tail(&ctx, &plan).await,
            };
            fail(guard, api_factory, error, &ctx).await
        }
        ApiWait::Deadline => {
            let error = SandboxError::BootTimeout {
                stage: "api".to_string(),
                log_tail: log_tail(&ctx, &plan).await,
            };
            fail(guard, api_factory, error, &ctx).await
        }
    }
}

#[allow(
    clippy::too_many_arguments,
    reason = "the launch state passes the VMM, API and network handles it already owns"
)]
async fn configure(
    ctx: Ctx,
    guard: Arc<LaunchGuard>,
    api_factory: FirecrackerApiFactory,
    plan: FcPlan,
    vmm: Arc<dyn ChildProcess>,
    api: Arc<dyn FirecrackerApi>,
    network: Option<NetworkRuntime>,
    step: ConfigStep,
) -> (FcState, Status) {
    if let Ok(Some(exit)) = vmm.try_wait() {
        let log_tail = log_tail(&ctx, &plan).await;
        let error = SandboxError::SubstrateExited {
            code: exit.code,
            log_tail,
        };
        return fail(guard, api_factory, error, &ctx).await;
    }
    if step == ConfigStep::Start {
        match api.instance_start().await {
            Ok(()) => {
                match make_substrate(&ctx, &plan, Arc::clone(&vmm), network, Arc::clone(&guard)) {
                    Ok(substrate) => (
                        FcState {
                            launch: FcLaunch::EmitReady { substrate },
                            guard,
                            api_factory,
                        },
                        TaskStatus::Pending(CreateProgress::Booting),
                    ),
                    Err(error) => {
                        fail(guard, api_factory, error.current_context().clone(), &ctx).await
                    }
                }
            }
            Err(error) => {
                let error = configure_error(error.current_context().clone(), &plan, &ctx).await;
                fail(guard, api_factory, error, &ctx).await
            }
        }
    } else {
        let result = match step {
            ConfigStep::MachineConfig => api.put_machine_config(&machine_config(&plan)).await,
            ConfigStep::BootSource => api.put_boot_source(&boot_source(&plan)).await,
            ConfigStep::Drive => api.put_drive(&drive(&plan)).await,
            ConfigStep::Network => match network_interface(&plan) {
                Some(body) => api.put_network_interface(&body).await,
                None => Ok(()),
            },
            ConfigStep::Vsock => api.put_vsock(&vsock(&plan)).await,
            ConfigStep::Start => unreachable!("handled above"),
        };
        match result {
            Ok(()) => {
                let next_step = match step {
                    ConfigStep::MachineConfig => ConfigStep::BootSource,
                    ConfigStep::BootSource => ConfigStep::Drive,
                    ConfigStep::Drive => {
                        if plan.network.is_some() {
                            ConfigStep::Network
                        } else {
                            ConfigStep::Vsock
                        }
                    }
                    ConfigStep::Network => ConfigStep::Vsock,
                    ConfigStep::Vsock => ConfigStep::Start,
                    ConfigStep::Start => unreachable!("handled above"),
                };
                let status = if step == ConfigStep::Vsock {
                    TaskStatus::Pending(CreateProgress::SubstrateConfigured)
                } else {
                    TaskStatus::Ignore
                };
                (
                    FcState {
                        launch: FcLaunch::Configure {
                            ctx,
                            plan,
                            vmm,
                            api,
                            network,
                            step: next_step,
                        },
                        guard,
                        api_factory,
                    },
                    status,
                )
            }
            Err(error) => {
                let error = configure_error(error.current_context().clone(), &plan, &ctx).await;
                fail(guard, api_factory, error, &ctx).await
            }
        }
    }
}

/// Maps an API time-out to the boot-stage error of the fault table.
async fn configure_error(error: SandboxError, plan: &FcPlan, ctx: &Ctx) -> SandboxError {
    match error {
        SandboxError::ApiTimeout { .. } => SandboxError::BootTimeout {
            stage: "api".to_string(),
            log_tail: log_tail(ctx, plan).await,
        },
        other => other,
    }
}

/// Fails the launch: kills the process, waits for its exit, removes the run
/// directory, and emits the one error result.
async fn fail(
    guard: Arc<LaunchGuard>,
    api_factory: FirecrackerApiFactory,
    error: SandboxError,
    ctx: &Ctx,
) -> (FcState, Status) {
    let _ = ctx;
    if let Some(parts) = guard.take() {
        parts.cleanup().await;
    }
    (
        FcState {
            launch: FcLaunch::Done,
            guard,
            api_factory,
        },
        TaskStatus::Ready(Err(error.into())),
    )
}

/// Resolves every file of one VM and makes its run directory.
#[allow(
    clippy::too_many_lines,
    reason = "the plan resolves each artifact in order and shares the host handle"
)]
async fn prepare_plan(
    ctx: &Ctx,
    guard: &LaunchGuard,
    id: &SandboxId,
    spec: &SandboxSpec,
    boot_args_override: Option<&str>,
    network_config: Option<&GuestNetworkConfig>,
) -> SandboxResult<FcPlan> {
    check_spec(spec, network_config.is_some())?;
    let host = SandboxHost::from_ctx(ctx)?;
    let files = files(ctx)?;
    let (rootfs, rootfs_type) = match &spec.rootfs {
        crate::shared::spec::RootFs::Ext4Image(path) => (path.clone(), FsType::Ext4),
        crate::shared::spec::RootFs::SquashfsImage(path) => (path.clone(), FsType::Squashfs),
        _ => return Err(SandboxError::UnsupportedRootFs.into()),
    };
    if !path_exists(&files, &rootfs).await {
        return Err(SandboxError::BinaryNotFound {
            name: rootfs.display().to_string(),
        }
        .into());
    }
    // The Firecracker child starts in its run directory.
    let rootfs = child_path(&files, rootfs).await?;
    #[cfg(feature = "cli")]
    let jail_root =
        super::jailer::policy(ctx, spec.firecracker_launch)?.map(|policy| policy.root_for(id));
    #[cfg(not(feature = "cli"))]
    let jail_root: Option<PathBuf> = {
        if !spec.firecracker_launch.is_default() {
            return Err(SandboxError::UnsupportedCapability {
                capability: "unjailed linked Firecracker".to_string(),
            }
            .into());
        }
        None
    };
    let firecracker = if jail_root.is_some() {
        PathBuf::from("/proc/self/exe")
    } else if let Some(linked) = ctx.get::<LinkedRuntime>() {
        resolve_program(&files, Some(&linked.program), "linked Firecracker").await?
    } else {
        resolve_program(
            &files,
            host.config.firecracker_path.as_deref(),
            "firecracker",
        )
        .await?
    };
    let slave = resolve_program(
        &files,
        host.config.slave_path.as_deref(),
        "agent_sandbox guest",
    )
    .await?;
    let store = ArtifactStore::new(ctx.clone(), host.config.cache_dir.clone());
    let (kernel, kernel_checksum) = resolve_kernel(&store, &files, spec.kernel.as_ref()).await?;
    let kernel = child_path(&files, kernel).await?;
    let initramfs = child_path(&files, store.slave_initramfs(&slave).await?).await?;
    // A writable image has one writer. The lock is taken before the VM starts,
    // so a second writable sandbox on the same file fails here.
    let persistent_network = cfg!(feature = "cli")
        && jail_root.is_none()
        && spec.network == NetworkMode::Host
        && !spec.published_tcp.is_empty();
    let lock = if spec.root_mode == RootMode::Writable && !persistent_network {
        Some(writable_root_lock(&files, &rootfs).await?)
    } else {
        None
    };
    let guest_cid = {
        use foundation_compact::rng::Rng as _;
        let rng = ctx.rng();
        let mut rng = rng.lock().expect("the Ctx RNG lock is not poisoned");
        let value = 3 + rng.next_u64() % (MAX_GUEST_CID - 2);
        u32::try_from(value).unwrap_or(3)
    };
    // A host network needs the configured link. The spec DNS list becomes the UDP
    // forwards of guest port 53, so the guest resolver names the stack address.
    let network = match (spec.network, network_config) {
        (NetworkMode::Host, Some(config)) => {
            let mut config = config.clone();
            config.published_tcp.clone_from(&spec.published_tcp);
            for server in &spec.dns {
                let address = server.parse::<std::net::Ipv4Addr>().map_err(|_| {
                    SandboxError::InvalidSpec {
                        field: "dns".to_string(),
                        reason: format!("{server} is not an IPv4 address"),
                    }
                })?;
                if !config.dns.contains(&address) {
                    config.dns.push(address);
                }
            }
            Some(config)
        }
        _ => None,
    };
    let run_root = host.run_root(ctx).await?;
    let run_dir = run_root.join(id.as_str());
    let sockets = jail_root.as_ref().unwrap_or(&run_dir);
    check_socket_path(&sockets.join("v.sock"))?;
    check_socket_path(&sockets.join("fc.sock"))?;
    #[cfg(feature = "cli")]
    if persistent_network {
        check_socket_path(&run_dir.join(published::SOCKET))?;
        files
            .create_directory_tree_async(run_root, 0o700)
            .await
            .map_err(|error| file_error("create the Firecracker run root", error))?;
        published::create_run_dir(run_dir.clone()).await?;
    }
    if !persistent_network {
        files
            .create_directory_tree_async(run_dir.clone(), 0o700)
            .await
            .map_err(|error| file_error("create Firecracker run directory", error))?;
    }
    guard.arm_path(Arc::clone(&files), run_dir.clone());
    write_run_file(&files, &run_dir.join("vmm.log"), Vec::new()).await?;
    if let Some(checksum) = &kernel_checksum {
        write_run_file(
            &files,
            &run_dir.join("kernel.sha256"),
            checksum.as_bytes().to_vec(),
        )
        .await?;
    }
    let base = boot_args_override.map_or_else(|| boot_args(GuestArch::host()), ToString::to_string);
    let net_args = network.as_ref().map(GuestNetworkConfig::boot_args);
    let mut boot_line = guest_boot_args(&base, net_args.as_deref());
    if let Some(level) = ctx.get::<crate::native::SlaveLogLevel>() {
        use std::fmt::Write as _;
        let _ = write!(boot_line, " ewe.log-level={}", level.0);
    }
    Ok(FcPlan {
        id: id.clone(),
        run_dir,
        jail_root,
        firecracker,
        kernel,
        initramfs,
        rootfs,
        rootfs_type,
        root_mode: spec.root_mode,
        vcpus: spec.vcpus,
        memory_mib: spec.memory_mib,
        guest_cid,
        boot_args: boot_line,
        network,
        limits: spec.limits.clone(),
        lock,
    })
}

async fn child_path(files: &NativeFs, path: PathBuf) -> SandboxResult<PathBuf> {
    if path.is_absolute() {
        return Ok(path);
    }
    files
        .canonicalize_path_async(path)
        .await
        .map_err(|error| file_error("resolve Firecracker child path", error).into())
}

async fn resolve_kernel(
    store: &ArtifactStore,
    files: &NativeFs,
    kernel: Option<&KernelSource>,
) -> SandboxResult<(PathBuf, Option<String>)> {
    match kernel {
        Some(KernelSource::Path(path)) => {
            if !path_exists(files, path).await {
                return Err(SandboxError::BinaryNotFound {
                    name: path.display().to_string(),
                }
                .into());
            }
            Ok((path.clone(), None))
        }
        Some(KernelSource::Named(name)) => {
            store
                .resolve_firecracker_kernel(name, GuestArch::host())
                .await
        }
        _ => store
            .firecracker_kernel(GuestArch::host())
            .await
            .map(|path| (path, None)),
    }
}

/// Rejects a spec that Firecracker cannot run, before any process starts.
///
/// `network_enabled` is true when the driver has a guest network configuration. A
/// driver without one keeps the host network unsupported.
fn check_spec(spec: &SandboxSpec, network_enabled: bool) -> SandboxResult<()> {
    if spec.network == NetworkMode::Host && !network_enabled {
        return Err(SandboxError::UnsupportedNetwork.into());
    }
    if !spec.mounts.is_empty() {
        return Err(SandboxError::UnsupportedMount.into());
    }
    if spec.vcpus > MAX_VCPUS || (spec.vcpus > 1 && spec.vcpus % 2 == 1) {
        return Err(SandboxError::InvalidSpec {
            field: "vcpus".to_string(),
            reason: "Firecracker accepts 1 vCPU or an even number, at most 32".to_string(),
        }
        .into());
    }
    Ok(())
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

/// Builds the substrate of a started VM.
fn make_substrate(
    ctx: &Ctx,
    plan: &FcPlan,
    vmm: Arc<dyn ChildProcess>,
    network: Option<NetworkRuntime>,
    launch_guard: Arc<LaunchGuard>,
) -> SandboxResult<Substrate> {
    let mut handle = FcHandle::new(
        ctx.clone(),
        vmm,
        files(ctx)?,
        plan.run_dir.clone(),
        plan.lock.clone(),
        network,
    );
    #[cfg(feature = "cli")]
    if let Some(config) = plan.persistent_network() {
        let dns = config.dns_proxy_address();
        handle = handle.with_publication(dns, Some(plan.limits.shutdown_grace));
    }
    // The result can drop before the controller registers the guest.
    handle.launch_guard = Some(launch_guard);
    Ok(Substrate {
        endpoint: SlaveEndpoint::FirecrackerVsock {
            uds: plan.vsock_socket(),
            port: SLAVE_VSOCK_PORT,
        },
        root: RootSetup {
            source: RootSource::BlockDevice {
                device: ROOT_DEVICE.to_string(),
                fstype: plan.rootfs_type,
            },
            mode: plan.root_mode,
        },
        mounts: Vec::new(),
        handle: Box::new(handle),
    })
}

/// The machine configuration body.
#[must_use]
pub fn machine_config(plan: &FcPlan) -> MachineConfiguration {
    MachineConfiguration {
        vcpu_count: i64::from(plan.vcpus),
        mem_size_mib: i64::from(plan.memory_mib),
        smt: Some(false),
        ..MachineConfiguration::default()
    }
}

/// The boot source body.
#[must_use]
pub fn boot_source(plan: &FcPlan) -> BootSource {
    BootSource {
        kernel_image_path: guest_path(plan, &plan.kernel, "/vmlinux"),
        initrd_path: Some(guest_path(plan, &plan.initramfs, "/initramfs")),
        boot_args: Some(plan.boot_args.clone()),
    }
}

/// The root drive body.
#[must_use]
pub fn drive(plan: &FcPlan) -> Drive {
    Drive {
        drive_id: "rootfs".to_string(),
        path_on_host: Some(guest_path(plan, &plan.rootfs, "/rootfs")),
        is_root_device: false,
        is_read_only: Some(plan.root_mode != RootMode::Writable),
        ..Drive::default()
    }
}

/// The vsock body.
#[must_use]
pub fn vsock(plan: &FcPlan) -> Vsock {
    Vsock {
        guest_cid: i64::from(plan.guest_cid),
        uds_path: guest_path(plan, &plan.vsock_socket(), "/v.sock"),
        ..Vsock::default()
    }
}

fn guest_path(plan: &FcPlan, host: &Path, jailed: &str) -> String {
    if plan.jail_root.is_some() {
        jailed.to_string()
    } else {
        host.display().to_string()
    }
}

/// The network interface body, or `None` when the plan has no network.
///
/// The TAP device already exists in the private namespace, so Firecracker attaches it
/// by name.
///
/// The request leaves `mtu` unset. Firecracker 1.15.0, the pinned and minimum
/// version, rejects the unknown `mtu` field with status 400 (issue #1446). The
/// guest-network helper sets the TAP MTU, and the guest interface keeps its
/// default.
#[must_use]
pub fn network_interface(plan: &FcPlan) -> Option<NetworkInterface> {
    let network = plan.network.as_ref()?;
    Some(NetworkInterface {
        iface_id: network.interface.clone(),
        host_dev_name: network.tap.clone(),
        guest_mac: Some(network.guest_mac_address()),
        // Firecracker 1.15.0, the pinned and minimum version, rejects an
        // unknown `mtu` field. The helper sets the TAP MTU, and the guest
        // interface keeps the 1500 byte default, so the request leaves it
        // unset.
        ..NetworkInterface::default()
    })
}

/// The back-off of one API attempt: `min(base * 2^attempt, cap)`.
fn retry_backoff(attempt: u32, base: Duration, cap: Duration) -> Duration {
    let factor = 1_u32.checked_shl(attempt.min(16)).unwrap_or(u32::MAX);
    base.saturating_mul(factor).min(cap)
}

/// The log tail of one plan.
async fn log_tail(ctx: &Ctx, plan: &FcPlan) -> Vec<u8> {
    match files(ctx) {
        Ok(files) => read_log_tail(&files, &plan.run_dir, plan.limits.max_error_message).await,
        Err(_) => Vec::new(),
    }
}

async fn probe_kvm(files: &NativeFs, linked: bool) -> HostCheck {
    if linked {
        let result = check_linked_kvm(files).await;
        return HostCheck {
            name: "kvm".into(),
            ok: result.is_ok(),
            message: match result {
                Ok(()) => "/dev/kvm supports kernel virtual machines".into(),
                Err(error) => format!("cannot open /dev/kvm or create an empty VM: {error}"),
            },
        };
    }

    let ok = kvm_is_openable(files).await;
    HostCheck {
        name: "kvm".into(),
        ok,
        message: if ok {
            "/dev/kvm can be opened for reading and writing".into()
        } else {
            "cannot open /dev/kvm for reading and writing: join the kvm group, or run \
             `setfacl -m u:$USER:rw /dev/kvm`"
                .into()
        },
    }
}

/// Read the version from the external Firecracker executable.
async fn probe_version(ctx: &Ctx, host: &SandboxHost) -> Option<String> {
    let program = host.config.firecracker_path.clone()?;
    let files = files(ctx).ok()?;
    let suffix = {
        use foundation_compact::rng::Rng as _;
        let rng = ctx.rng();
        let mut rng = rng.lock().ok()?;
        format!("{:016x}", rng.next_u64())
    };
    let dir = host
        .run_root(ctx)
        .await
        .ok()?
        .join(format!("probe-{suffix}"));
    files
        .create_directory_tree_async(dir.clone(), 0o700)
        .await
        .ok()?;
    let stdout = dir.join("version.out");
    let stderr = dir.join("version.err");
    let spec = ProcessSpec {
        program,
        args: vec!["--version".to_string()],
        env: Vec::new(),
        cwd: dir.clone(),
        stdout: stdout.clone(),
        stderr: stderr.clone(),
        kill_with_parent: true,
        extra_fds: Vec::new(),
    };
    let child = host.processes.spawn(spec).await.ok()?;
    let timer = ctx.require_env().ok()?.timer()?;
    let deadline = ctx.clock().now() + SandboxLimits::default().rpc_timeout;
    let timed_out = match select(child.wait(), timer.sleep_until(ctx.clone(), deadline)).await {
        Either::Left((_exit, _)) => false,
        Either::Right(_) => true,
    };
    if timed_out {
        let _ = child.signal(libc::SIGKILL);
        let _ = child.wait().await;
        remove_run_dir_logged(&files, dir).await;
        return None;
    }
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
    remove_run_dir_logged(&files, dir).await;
    parse_version(&output)
}

/// Compares two dotted version strings.
#[must_use]
pub fn version_at_least(actual: &str, minimum: &str) -> bool {
    let parse = |version: &str| -> Option<(u64, u64, u64)> {
        let text = version.trim().trim_start_matches('v');
        let mut parts = text.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next()?.parse().ok()?;
        let patch = parts
            .next()
            .and_then(|part| part.split(['-', '+']).next())
            .unwrap_or("0")
            .parse()
            .ok()?;
        Some((major, minor, patch))
    };
    match (parse(actual), parse(minimum)) {
        (Some(actual), Some(minimum)) => actual >= minimum,
        _ => false,
    }
}

/// The version string that a `firecracker --version` line carries.
#[must_use]
pub fn parse_version(output: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(output);
    text.split_whitespace()
        .map(|token| token.trim_start_matches('v'))
        .find(|token| {
            let mut parts = token.split('.');
            parts.next().is_some_and(|part| part.parse::<u64>().is_ok())
                && parts.next().is_some_and(|part| part.parse::<u64>().is_ok())
                && parts.next().is_some_and(|part| part.parse::<u64>().is_ok())
        })
        .map(ToString::to_string)
}

/// The guard that kills the VMM and removes the run directory when a launch
/// ends before its result.
#[derive(Default)]
pub struct LaunchGuard {
    inner: Mutex<Option<GuardParts>>,
    #[cfg(all(feature = "images", feature = "cli"))]
    build_snapshot: Option<super::jailer::BuildSnapshot>,
    #[cfg(feature = "cli")]
    publication: Mutex<Option<published::BootstrapChannel>>,
}

struct GuardParts {
    fs: Arc<NativeFs>,
    vmm: Option<Arc<dyn ChildProcess>>,
    run_dir: PathBuf,
    network_diagnostics: Option<NetworkLogShutdown>,
    writable_root_lock: Option<Arc<NativeFileLock>>,
    shutdown_timeout: Option<(Ctx, Duration)>,
}

impl GuardParts {
    async fn cleanup(self) {
        if let Some(vmm) = self.vmm {
            if let Err(error) = vmm.signal(libc::SIGKILL) {
                if !matches!(vmm.try_wait(), Ok(Some(_))) {
                    tracing::warn!(%error, "cannot stop the Firecracker launch process");
                    return;
                }
            }
            let settled = if let Some((ctx, budget)) = self.shutdown_timeout {
                wait_for_process(&ctx, vmm.as_ref(), budget).await.is_some()
            } else {
                vmm.wait().await.is_ok()
            };
            if !settled {
                tracing::warn!("cannot verify Firecracker launch process exit");
                return;
            }
        }
        drop(self.writable_root_lock);
        if let Some(done) = self.network_diagnostics {
            if let Err(error) = done.finish().await {
                tracing::debug!(%error, "the Firecracker diagnostic writer did not finish cleanly");
            }
        }
        remove_run_dir_logged(&self.fs, self.run_dir).await;
    }
}

impl LaunchGuard {
    /// An unarmed guard.
    #[must_use]
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// Records the run directory, before any process exists.
    fn arm_path(&self, fs: Arc<NativeFs>, run_dir: PathBuf) {
        *self.inner.lock().unwrap_or_else(PoisonError::into_inner) = Some(GuardParts {
            fs,
            vmm: None,
            run_dir,
            network_diagnostics: None,
            writable_root_lock: None,
            shutdown_timeout: None,
        });
    }

    #[cfg(feature = "cli")]
    fn set_publication(&self, channel: published::BootstrapChannel) {
        *self
            .publication
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(channel);
    }

    #[cfg(feature = "cli")]
    fn take_publication(&self) -> Option<published::BootstrapChannel> {
        self.publication
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }

    #[cfg(feature = "cli")]
    fn arm_publication(&self, process: Arc<dyn ChildProcess>, ctx: Ctx, budget: Duration) {
        let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(parts) = inner.as_mut() {
            parts.vmm = Some(process);
            parts.shutdown_timeout = Some((ctx, budget));
        }
    }

    /// Records the started process.
    fn arm_vmm(
        &self,
        vmm: Arc<dyn ChildProcess>,
        network: Option<&NetworkRuntime>,
        writable_root_lock: Option<Arc<NativeFileLock>>,
    ) {
        let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(parts) = inner.as_mut() {
            parts.vmm = Some(vmm);
            parts.network_diagnostics = network.and_then(NetworkRuntime::diagnostics);
            parts.writable_root_lock = writable_root_lock;
        }
    }

    fn disarm(&self) {
        let _ = self
            .inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
    }

    fn take(&self) -> Option<GuardParts> {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }
}

impl Drop for LaunchGuard {
    fn drop(&mut self) {
        let parts = self
            .inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let Some(parts) = parts else {
            return;
        };
        if let Err(error) = send(from_future(parts.cleanup())) {
            tracing::warn!(error = %error, "could not start the launch clean-up task");
        }
    }
}

/// The handle of one Firecracker process.
pub struct FcHandle {
    ctx: Ctx,
    vmm: Arc<dyn ChildProcess>,
    fs: Arc<NativeFs>,
    run_dir: PathBuf,
    forced: AtomicBool,
    terminate_grace: Duration,
    lock: std::sync::Mutex<Option<Arc<NativeFileLock>>>,
    /// The guest link. It stops when this handle stops it or drops.
    network: Mutex<Option<NetworkRuntime>>,
    network_diagnostics: Option<NetworkLogShutdown>,
    dns_proxy: Option<std::net::IpAddr>,
    shutdown_budget: Option<Duration>,
    launch_guard: Option<Arc<LaunchGuard>>,
}

impl FcHandle {
    /// The handle of one started VMM.
    #[must_use]
    pub fn new(
        ctx: Ctx,
        vmm: Arc<dyn ChildProcess>,
        fs: Arc<NativeFs>,
        run_dir: PathBuf,
        lock: Option<Arc<NativeFileLock>>,
        network: Option<NetworkRuntime>,
    ) -> Self {
        let terminate_grace = super::super::host::terminate_grace(&ctx);
        Self {
            ctx,
            vmm,
            fs,
            run_dir,
            forced: AtomicBool::new(false),
            terminate_grace,
            lock: std::sync::Mutex::new(lock),
            network_diagnostics: network.as_ref().and_then(NetworkRuntime::diagnostics),
            dns_proxy: network.as_ref().and_then(NetworkRuntime::dns_proxy),
            shutdown_budget: None,
            network: Mutex::new(network),
            launch_guard: None,
        }
    }

    fn with_publication(
        mut self,
        address: Option<std::net::IpAddr>,
        budget: Option<Duration>,
    ) -> Self {
        self.dns_proxy = address.or(self.dns_proxy);
        self.shutdown_budget = budget;
        self
    }

    /// Stop the guest link, if it is still running.
    async fn stop_network(&self) {
        let network = self
            .network
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        drop(network);
        // Concurrent exit and cleanup wait for the same diagnostic writer.
        if let Some(done) = &self.network_diagnostics {
            if let Err(error) = done.finish().await {
                tracing::debug!(%error, "the Firecracker diagnostic writer did not finish cleanly");
            }
        }
    }

    fn exit(&self, exit: crate::shared::host::ProcessExit) -> SubstrateExit {
        SubstrateExit {
            code: exit.code,
            signal: exit.signal,
            forced: self.forced.load(Ordering::SeqCst),
        }
    }

    async fn wait_with_timeout(
        &self,
        timeout: Duration,
    ) -> Option<crate::shared::host::ProcessExit> {
        wait_for_process(&self.ctx, self.vmm.as_ref(), timeout).await
    }

    async fn wait_after_signal(&self) -> SandboxResult<crate::shared::host::ProcessExit> {
        if let Some(budget) = self.shutdown_budget {
            self.wait_with_timeout(budget).await.ok_or_else(|| {
                SandboxError::Io {
                    op: "stop the published Firecracker guest".into(),
                    message: "the guest processes did not exit within the shutdown limit".into(),
                }
                .into()
            })
        } else {
            self.vmm.wait().await
        }
    }
}

async fn wait_for_process(
    ctx: &Ctx,
    process: &dyn ChildProcess,
    budget: Duration,
) -> Option<crate::shared::host::ProcessExit> {
    let timer = ctx.require_env().ok()?.timer()?;
    let deadline = ctx.clock().now() + budget;
    match select(process.wait(), timer.sleep_until(ctx.clone(), deadline)).await {
        Either::Left((exit, _)) => exit.ok(),
        Either::Right(_) => None,
    }
}

impl SubstrateHandle for FcHandle {
    fn exited(&self) -> BoxFuture<'_, SubstrateExit> {
        Box::pin(async move {
            let result = match self.vmm.wait().await {
                Ok(exit) => self.exit(exit),
                Err(_) => SubstrateExit {
                    code: None,
                    signal: None,
                    forced: self.forced.load(Ordering::SeqCst),
                },
            };
            // The guest is gone, so its link has no peer.
            self.stop_network().await;
            result
        })
    }

    fn terminate(&self, grace: Duration) -> BoxFuture<'_, SandboxResult<SubstrateExit>> {
        Box::pin(async move {
            // Keep the guest link open while the guest shuts down: closing it ends
            // the helper, and the helper then ends the VM. The link stops when the
            // VM exits, because the helper exits with it.
            if let Some(exit) = self.vmm.try_wait()? {
                self.stop_network().await;
                return Ok(self.exit(exit));
            }
            if let Some(exit) = self.wait_with_timeout(grace).await {
                self.stop_network().await;
                return Ok(self.exit(exit));
            }
            self.forced.store(true, Ordering::SeqCst);
            self.vmm.signal(libc::SIGTERM)?;
            if let Some(exit) = self.wait_with_timeout(self.terminate_grace).await {
                self.stop_network().await;
                return Ok(self.exit(exit));
            }
            self.vmm.signal(libc::SIGKILL)?;
            let exit = self.wait_after_signal().await?;
            self.stop_network().await;
            Ok(self.exit(exit))
        })
    }

    fn kill(&self) -> BoxFuture<'_, SandboxResult<SubstrateExit>> {
        Box::pin(async move {
            let result = async {
                if let Some(exit) = self.vmm.try_wait()? {
                    return Ok(self.exit(exit));
                }
                self.forced.store(true, Ordering::SeqCst);
                self.vmm.signal(libc::SIGKILL)?;
                let exit = self.wait_after_signal().await?;
                Ok(self.exit(exit))
            }
            .await;
            self.stop_network().await;
            result
        })
    }

    fn log_tail(&self, max: usize) -> BoxFuture<'_, Vec<u8>> {
        Box::pin(read_log_tail(&self.fs, &self.run_dir, max))
    }

    fn cleanup(&self) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(async move {
            if self.vmm.try_wait()?.is_none() {
                self.kill().await?;
            }
            self.stop_network().await;
            // Release the writable image lock before the run directory goes,
            // so a later writable sandbox on the same file can start.
            let _lock = self
                .lock
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .take();
            self.fs
                .remove_directory_tree_async(self.run_dir.clone())
                .await
                .map_err(|error| file_error("remove Firecracker run directory", error))?;
            if let Some(guard) = &self.launch_guard {
                guard.disarm();
            }
            Ok(())
        })
    }

    #[cfg(feature = "cli")]
    fn commit_launch(&self) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(async move {
            if let Some(guard) = &self.launch_guard {
                if let Some(channel) = guard.take_publication() {
                    published::commit(&self.ctx, &self.run_dir, channel, self.terminate_grace)
                        .await?;
                    guard.disarm();
                }
            }
            Ok(())
        })
    }

    fn dns_proxy(&self) -> Option<std::net::IpAddr> {
        self.dns_proxy.or_else(|| {
            self.network
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .as_ref()
                .and_then(NetworkRuntime::dns_proxy)
        })
    }

    fn exit_error(&self, exit: &SubstrateExit, log_tail: Vec<u8>) -> SandboxError {
        SandboxError::SubstrateExited {
            code: exit.code,
            log_tail,
        }
    }
}

/// The last `max / 2` bytes of `console.log` and `vmm.log`, joined with a
/// separator line.
pub async fn read_log_tail(fs: &NativeFs, run_dir: &Path, max: usize) -> Vec<u8> {
    let share = max / 3;
    let mut bytes = tail(fs, run_dir.join("console.log"), share).await;
    // The helper names the step that the runner refused, before Firecracker
    // starts. Without this tail a TAP or packet-socket failure shows only as a
    // missing API socket.
    let helper = tail(fs, run_dir.join("helper.log"), share).await;
    if !helper.is_empty() {
        bytes.extend_from_slice(b"\n--- helper.log ---\n");
        bytes.extend_from_slice(&helper);
    }
    let vmm = tail(fs, run_dir.join("vmm.log"), share).await;
    if !vmm.is_empty() {
        bytes.extend_from_slice(b"\n--- vmm.log ---\n");
        bytes.extend_from_slice(&vmm);
    }
    bytes
}

/// Remove stale Firecracker run directories. Each has a sandbox identifier
/// and a Firecracker log. Keep the directory if its process still runs.
///
/// A control plane that crashes with a record store in memory cannot call
/// `attach`, so its run directories stay. `agent_sandbox` calls this before it
/// serves.
///
/// # Errors
/// The error of the host file system.
pub async fn sweep_stale_run_dirs(ctx: &Ctx, limits: &SandboxLimits) -> SandboxResult<()> {
    let host = SandboxHost::from_ctx(ctx)?;
    let files = files(ctx)?;
    let now = ctx.clock().wall_now();
    let run_root = host.run_root(ctx).await?;
    let scoped = files
        .scope_directory_async(run_root.clone())
        .await
        .map_err(|error| file_error("open Firecracker run root", error))?;
    let directory = scoped
        .open_directory_async("/".to_owned())
        .await
        .map_err(|error| file_error("open Firecracker run root", error))?;
    let entries = directory
        .list_async()
        .await
        .map_err(|error| file_error("list Firecracker run root", error))?;
    for entry in entries {
        if entry.file_type != VfsFileType::Directory || entry.name.parse::<SandboxId>().is_err() {
            continue;
        }
        let directory = run_root.join(entry.name);
        if !path_exists(&files, &directory.join("vmm.log")).await {
            continue;
        }
        #[cfg(feature = "cli")]
        if path_exists(&files, &directory.join(published::IDENTITY)).await
            || path_exists(&files, &directory.join(published::STARTING)).await
            || path_exists(&files, &directory.join(published::SOCKET)).await
        {
            // Only recovery can confirm that all processes and sockets have gone.
            continue;
        }
        let pid = files
            .read_file_prefix_async(directory.join("pid"), 32)
            .await
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .and_then(|text| text.trim().parse::<u32>().ok());
        let stale = match pid {
            Some(pid) => !host.processes.is_running(pid),
            None => files
                .stat_path_async(directory.clone())
                .await
                .ok()
                .and_then(|meta| meta.modified)
                .is_some_and(|modified| {
                    now.duration_since(modified)
                        .is_ok_and(|age| age > limits.boot_timeout)
                }),
        };
        if stale {
            files
                .remove_directory_tree_async(directory)
                .await
                .map_err(|error| file_error("remove stale Firecracker run directory", error))?;
        }
    }
    Ok(())
}
