//! The real side effects of the native control plane.
//!
//! Native adapters start processes and connect sockets.
//! The host entry point builds the [`SandboxHost`] bundle and installs its filesystem in [`Ctx`].
//!
//! - [`NativeProcessSpawner`] starts one host process on a dedicated thread, so
//!   `PR_SET_PDEATHSIG` names a thread that lives as long as the process.
//! - [`NativeConnector`] turns a slave endpoint into a Connect RPC transport.
//! - [`HostConfig::discover`] reads the host paths and the driver order from the
//!   environment.
//!
//! The module is native only. A Worker has no host file system.

#[cfg(unix)]
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
#[cfg(unix)]
use std::sync::{mpsc, Mutex, PoisonError};
#[cfg(unix)]
use std::task::Poll;

use crate::shared::limits::{ImageLimits, ImageVerification};
#[cfg(any(feature = "artifacts", feature = "slave", feature = "testing"))]
use foundation_connectrpc::shared::transport::Transport;
#[cfg(any(feature = "artifacts", feature = "slave", feature = "testing"))]
use foundation_connectrpc::H1Transport;
use foundation_context::Ctx;
#[cfg(unix)]
use foundation_core::valtron::{EventReadiness, ReadinessWaker, ResumeSignal};
use foundation_nativeapis::native::vfs::NativeFs as FoundationNativeFs;
use foundation_nativeapis::shared::vfs::dynfs::DynFs;
use foundation_nativeapis::shared::vfs::VfsFileType;
#[cfg(any(feature = "artifacts", feature = "slave", feature = "testing"))]
use foundation_netio::HttpClientBuilder;

use crate::shared::driver::SlaveEndpoint;
use crate::shared::error::{SandboxError, SandboxResult};
#[cfg(unix)]
use crate::shared::host::{ChildProcess, ProcessExit, ProcessSpawner, ProcessSpec};
use crate::shared::host::{HostConfig, SandboxHost, SlaveConnector};
use crate::shared::ids::DriverId;
use crate::shared::limits::SandboxLimits;
use crate::shared::spec::GuestArch;
#[cfg(unix)]
use crate::shared::BoxFuture;

#[cfg(any(
    all(feature = "firecracker", target_os = "linux"),
    all(feature = "libkrun", any(target_os = "linux", target_os = "macos"))
))]
pub(crate) fn terminate_grace(ctx: &Ctx) -> std::time::Duration {
    ctx.get::<SandboxHost>()
        .map_or_else(crate::shared::host::default_terminate_grace, |host| {
            host.config.terminate_grace
        })
}

/// Build a control plane from the configured native host and driver order.
///
/// # Errors
/// Returns a missing host or record store error.
#[cfg(feature = "control")]
pub async fn local_manager(
    ctx: &Ctx,
    order: Option<Vec<DriverId>>,
) -> SandboxResult<Arc<crate::shared::control::SandboxManager>> {
    local_manager_configured(ctx, order, crate::shared::control::ManagerConfig::default()).await
}

/// Build a native control plane with the supplied driver policy.
/// # Errors
/// Returns a missing host or record store error.
#[cfg(feature = "control")]
pub async fn local_manager_configured(
    ctx: &Ctx,
    order: Option<Vec<DriverId>>,
    config: crate::shared::control::ManagerConfig,
) -> SandboxResult<Arc<crate::shared::control::SandboxManager>> {
    #[cfg(all(unix, feature = "images"))]
    use crate::native::images::ImageStore;
    use crate::native::storage::NativeDeploymentManager;
    use crate::shared::control::SandboxManager;
    use crate::shared::driver::SandboxDriver;
    use foundation_storage::DeploymentStore;

    let host = SandboxHost::from_ctx(ctx)?;
    let order = if config.only_driver.is_some() {
        // Keep the other drivers available to restore their existing sandboxes.
        crate::shared::host::default_driver_order()
    } else {
        order.unwrap_or_else(|| host.config.driver_order.clone())
    };
    #[allow(
        unused_mut,
        reason = "a build with no compiled driver leaves the list untouched"
    )]
    let mut drivers: Vec<Arc<dyn SandboxDriver>> = Vec::new();
    for id in order {
        match id {
            DriverId::Firecracker => {
                #[cfg(all(feature = "firecracker", target_os = "linux"))]
                {
                    use crate::native::firecracker::{
                        driver::FirecrackerDriver, GuestNetworkConfig,
                    };

                    let mut driver = FirecrackerDriver::new();
                    if host.config.firecracker_net_path.is_some() {
                        driver = driver.with_network(
                            GuestNetworkConfig::default().with_public_tcp_egress(true),
                        );
                    }
                    drivers.push(Arc::new(driver));
                }
            }
            DriverId::Libkrun => {
                #[cfg(all(feature = "libkrun", any(target_os = "linux", target_os = "macos")))]
                drivers.push(Arc::new(
                    crate::native::libkrun::driver::LibkrunDriver::new(),
                ));
            }
            DriverId::Docker => {
                #[cfg(feature = "docker")]
                drivers.push(Arc::new(crate::native::docker::driver::DockerDriver::new()));
            }
            // The Cloudflare drivers are not part of a native local host.
            DriverId::Host
            | DriverId::None
            | DriverId::CloudflareContainer
            | DriverId::CloudflareDo
            | DriverId::CloudflareWorker => {}
        }
    }
    #[cfg(target_os = "linux")]
    if let Some(driver) = ctx.get::<crate::native::host_slave::HostSlaveDriver>() {
        drivers.push(driver);
    }
    let store = NativeDeploymentManager::from_ctx(ctx)?.open().await?;
    let records = Arc::clone(store.repository());
    ctx.store(store);
    if let Some(driver) = config.only_driver {
        if !drivers.iter().any(|registered| registered.id() == driver) {
            return Err(SandboxError::DriverUnavailable {
                driver,
                reason: "this build has no driver for the selected platform".into(),
            }
            .into());
        }
    }
    let manager = SandboxManager::new(
        ctx.clone(),
        drivers,
        host.connector.clone(),
        records,
        config,
    );
    // A local `run --image` needs the image store to resolve the reference
    // (feature 13, section 6.5).
    #[cfg(all(unix, feature = "images"))]
    let manager = manager.with_image_resolver(Arc::new(ImageStore::open(ctx.clone()).await?));
    Ok(Arc::new(manager))
}

fn io_error(op: &str, path: &Path, error: &std::io::Error) -> SandboxError {
    SandboxError::Io {
        op: op.to_string(),
        message: format!("{}: {error}", path.display()),
    }
}

/// The real side effects of the native control plane.
///
/// Only a boundary builds this bundle. A library call reads it with
/// [`SandboxHost::from_ctx`].
impl SandboxHost {
    /// Select a run root where the default socket path fits.
    /// # Errors
    /// Returns an error if the private run directory cannot be opened.
    pub async fn run_root(&self, ctx: &Ctx) -> SandboxResult<PathBuf> {
        self.run_root_for(ctx, Path::new("000000000000/slave.sock"))
            .await
    }

    /// Select a run root where the given relative socket path fits.
    /// # Errors
    /// Returns an error if the private run directory cannot be opened.
    #[cfg(unix)]
    pub async fn run_root_for(&self, ctx: &Ctx, socket: &Path) -> SandboxResult<PathBuf> {
        let state = &self.config.state_dir;
        if crate::shared::ids::check_socket_path(&state.join(socket)).is_err() {
            use sha2::{Digest, Sha256};

            let files = ctx
                .get::<FoundationNativeFs>()
                .ok_or(SandboxError::HostNotConfigured)?;
            let absolute = std::path::absolute(state)
                .map_err(|error| io_error("resolve state path", state, &error))?;
            let digest = format!(
                "{:x}",
                Sha256::digest(absolute.as_os_str().as_encoded_bytes())
            );
            // SAFETY: geteuid reads this process's effective user identifier.
            let owner = unsafe { libc::geteuid() };
            let path = PathBuf::from(format!("/tmp/ewe-sbx-{owner}-{}", &digest[..16]));
            files
                .open_owned_directory_async(path.clone(), true, 0o077)
                .await
                .map_err(|error| SandboxError::Io {
                    op: "open the private run directory".into(),
                    message: format!("{}: {error}", path.display()),
                })?;
            return Ok(path);
        }
        Ok(state.clone())
    }

    /// Select the state directory as the run root.
    ///
    /// A non-Unix host has no socket-path limit. The method keeps the async
    /// shape of the Unix version.
    #[cfg(not(unix))]
    pub fn run_root_for(
        &self,
        _ctx: &Ctx,
        _socket: &Path,
    ) -> std::future::Ready<SandboxResult<PathBuf>> {
        std::future::ready(Ok(self.config.state_dir.clone()))
    }

    /// The real processes, connector and configuration.
    ///
    /// The process spawner starts one dedicated thread that outlives every
    /// child. The child of that thread dies with the host process, because
    /// `PR_SET_PDEATHSIG` follows the thread that started it.
    #[cfg(unix)]
    #[must_use]
    pub fn native(config: HostConfig) -> Self {
        Self {
            processes: Arc::new(NativeProcessSpawner::new()),
            connector: Arc::new(NativeConnector),
            config: Arc::new(config),
        }
    }

    /// The real connector and configuration.
    ///
    /// A non-Unix host has no process spawner. The CLI builds this bundle on
    /// Windows to check its configuration; it cannot start a sandbox there.
    #[cfg(not(unix))]
    #[must_use]
    pub fn native(config: HostConfig) -> Self {
        Self {
            connector: Arc::new(NativeConnector),
            config: Arc::new(config),
        }
    }
}

/// Starts host processes through a dedicated thread.
///
/// WHY: `prctl(PR_SET_PDEATHSIG, SIGKILL)` sends the signal when the **thread**
/// that made the child ends. A child made on an executor thread would die when
/// that thread is retired. Every child therefore comes from one thread that
/// starts at construction and lives as long as the spawner.
///
/// WHAT: [`ProcessSpawner::spawn`] prepares the child descriptors asynchronously.
/// The dedicated thread receives a prepared process and sends its start result.
///
/// HOW: `Command::env_clear()`, then the spec environment; standard input from
/// `/dev/null`; standard output and standard error to the two files, in append
/// mode.
#[cfg(unix)]
pub struct NativeProcessSpawner {
    requests: mpsc::Sender<SpawnRequest>,
    files: Result<FoundationNativeFs, SandboxError>,
}

#[cfg(unix)]
struct SpawnRequest {
    prepared: PreparedProcess,
    reply: futures::channel::oneshot::Sender<SandboxResult<UnclaimedChild>>,
}

/// A process whose output descriptors are ready for its launch thread.
#[cfg(unix)]
pub struct PreparedProcess {
    spec: ProcessSpec,
    stdout: std::process::Stdio,
    stderr: std::process::Stdio,
}

/// The pending delivery of a process. Dropping it cancels an unclaimed child.
#[cfg(unix)]
pub struct ProcessDelivery {
    reply: futures::channel::oneshot::Receiver<SandboxResult<UnclaimedChild>>,
}

#[cfg(unix)]
impl ProcessDelivery {
    /// Claim the started process.
    ///
    /// # Errors
    /// Returns an error when the launch thread stops or the process cannot start.
    pub async fn child(self) -> SandboxResult<Box<dyn ChildProcess>> {
        let mut delivery = self.reply.await.map_err(|_| spawn_thread_error())??;
        let child = delivery.0.take().ok_or_else(spawn_thread_error)?;
        Ok(Box::new(child))
    }
}

#[cfg(unix)]
struct UnclaimedChild(Option<NativeChild>);

#[cfg(unix)]
impl Drop for UnclaimedChild {
    fn drop(&mut self) {
        if let Some(child) = &self.0 {
            if let Err(error) = child.signal(libc::SIGKILL) {
                tracing::debug!(%error, "cannot stop an unclaimed child");
            }
        }
    }
}

#[cfg(unix)]
fn spawn_thread_error() -> SandboxError {
    SandboxError::Io {
        op: "spawn process".to_string(),
        message: "the spawner thread ended".to_string(),
    }
}

#[cfg(unix)]
impl NativeProcessSpawner {
    /// A spawner with its one dedicated thread.
    ///
    /// # Panics
    /// When the operating system cannot start the thread.
    #[must_use]
    pub fn new() -> Self {
        let (requests, incoming) = mpsc::channel::<SpawnRequest>();
        let files =
            FoundationNativeFs::for_host(Path::new("/")).map_err(|error| SandboxError::Io {
                op: "open the child log filesystem".into(),
                message: error.to_string(),
            });
        std::thread::Builder::new()
            .name("ewe-sandbox-spawn".to_string())
            .spawn(move || {
                while let Ok(request) = incoming.recv() {
                    if request.reply.is_canceled() {
                        continue;
                    }
                    let result =
                        spawn_process(request.prepared).map(|child| UnclaimedChild(Some(child)));
                    // A failed send drops the owned delivery and stops the child.
                    let _ = request.reply.send(result);
                }
            })
            .expect("the sandbox spawner thread starts");
        Self { requests, files }
    }

    /// Open the child output descriptors through the native filesystem.
    ///
    /// # Errors
    /// Returns an error when the filesystem or either log cannot be opened.
    pub async fn prepare(&self, spec: ProcessSpec) -> SandboxResult<PreparedProcess> {
        let files = self.files.as_ref().map_err(Clone::clone)?;
        let stdout = open_append(files, &spec.stdout).await?;
        let stderr = open_append(files, &spec.stderr).await?;
        Ok(PreparedProcess {
            spec,
            stdout,
            stderr,
        })
    }

    /// Submit a prepared process to the synchronous launch thread.
    ///
    /// # Errors
    /// Returns an error when the launch thread is unavailable.
    pub fn launch(&self, prepared: PreparedProcess) -> SandboxResult<ProcessDelivery> {
        let (reply, result) = futures::channel::oneshot::channel();
        self.requests
            .send(SpawnRequest { prepared, reply })
            .map_err(|_| spawn_thread_error())?;
        Ok(ProcessDelivery { reply: result })
    }
}

#[cfg(unix)]
impl Default for NativeProcessSpawner {
    fn default() -> Self {
        Self::new()
    }
}

/// Whether the child lost the process that spawned it before it set the
/// parent-death signal.
///
/// The child compares its parent identifier with the identifier of the process
/// that spawned it. A parent at process identifier 1 is normal in a micro
/// virtual machine (VM) or a container, so it is not a dead parent.
#[cfg(unix)]
#[must_use]
pub fn parent_is_gone(spawner: libc::pid_t, current_parent: libc::pid_t) -> bool {
    current_parent != spawner
}

#[cfg(unix)]
impl std::fmt::Debug for NativeProcessSpawner {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("NativeProcessSpawner")
    }
}

#[cfg(unix)]
impl ProcessSpawner for NativeProcessSpawner {
    fn spawn(&self, spec: ProcessSpec) -> BoxFuture<'_, SandboxResult<Box<dyn ChildProcess>>> {
        Box::pin(async move {
            let prepared = self.prepare(spec).await?;
            self.launch(prepared)?.child().await
        })
    }

    #[cfg(all(target_os = "linux", feature = "firecracker"))]
    fn recover(
        &self,
        ctx: Ctx,
        pid: u32,
        sockets: &[&Path],
        interval: std::time::Duration,
    ) -> SandboxResult<Option<Arc<dyn ChildProcess>>> {
        super::recovered_process::RecoveredProcess::open(ctx, pid, sockets, interval)
    }

    fn is_running(&self, pid: u32) -> bool {
        let Ok(pid) = libc::pid_t::try_from(pid) else {
            // A process identifier that does not fit: do not report it dead.
            return true;
        };
        // SAFETY: signal 0 checks for the process and sends nothing.
        let result = unsafe { libc::kill(pid, 0) };
        result == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
    }
}

/// Starts one process from `spec` on the calling thread.
#[cfg(unix)]
fn spawn_process(prepared: PreparedProcess) -> SandboxResult<NativeChild> {
    let PreparedProcess {
        mut spec,
        stdout,
        stderr,
    } = prepared;
    let extra_fds = std::mem::take(&mut spec.extra_fds);
    let mut command = std::process::Command::new(&spec.program);
    command
        .args(&spec.args)
        .env_clear()
        .envs(spec.env.iter().map(|(key, value)| (key, value)))
        .current_dir(&spec.cwd)
        .stdin(std::process::Stdio::null())
        .stdout(stdout)
        .stderr(stderr);

    #[cfg(unix)]
    if !extra_fds.is_empty() || (cfg!(target_os = "linux") && spec.kill_with_parent) {
        let kill_with_parent = spec.kill_with_parent;
        // The process that calls `spawn`. A child that has a different parent
        // when `pre_exec` runs lost its parent before the parent-death signal
        // was set. A parent at process identifier 1 is normal in a micro
        // virtual machine (VM) or a container, so the child must compare with
        // this identifier, not with 1.
        #[cfg(target_os = "linux")]
        let parent = libc::pid_t::try_from(std::process::id()).unwrap_or(-1);
        // SAFETY: `pre_exec` runs in the child after `fork`, so the closure
        // must call only async-signal-safe system calls. It reads memory that
        // the parent owns and the child inherits.
        unsafe {
            command.pre_exec(move || {
                for (number, fd) in &extra_fds {
                    use std::os::fd::AsRawFd as _;
                    let source = fd.as_raw_fd();
                    let result = if source == *number {
                        // dup2 leaves close-on-exec set when both descriptors are equal.
                        libc::fcntl(source, libc::F_SETFD, 0)
                    } else {
                        libc::dup2(source, *number)
                    };
                    if result < 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                }
                #[cfg(target_os = "linux")]
                if kill_with_parent {
                    if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0) != 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    // The host process already died: no parent remains to
                    // receive the death signal.
                    if parent_is_gone(parent, libc::getppid()) {
                        libc::_exit(1);
                    }
                }
                #[cfg(not(target_os = "linux"))]
                let _ = kill_with_parent;
                Ok(())
            });
        }
    }

    let child = command.spawn().map_err(|error| SandboxError::Io {
        op: "spawn process".to_string(),
        message: format!("{}: {error}", spec.program.display()),
    })?;
    NativeChild::start(child)
}

/// Opens a log file in append mode, and creates it when it is absent.
#[cfg(unix)]
async fn open_append(
    files: &FoundationNativeFs,
    path: &Path,
) -> SandboxResult<std::process::Stdio> {
    let absolute = std::path::absolute(path)
        .map_err(|error| io_error("resolve the process log", path, &error))?;
    files
        .open_append_stdio_async(absolute)
        .await
        .map_err(|error| {
            SandboxError::Io {
                op: "open process log".into(),
                message: format!("{}: {error}", path.display()),
            }
            .into()
        })
}

/// One started process with a helper thread that reaps it.
#[cfg(unix)]
pub struct NativeChild {
    pid: u32,
    state: Arc<ChildState>,
}

#[cfg(unix)]
struct ChildState {
    exit: Mutex<Option<ProcessExit>>,
    signal: ResumeSignal,
}

#[cfg(unix)]
impl NativeChild {
    /// Starts the helper thread that waits for `child`.
    fn start(child: std::process::Child) -> SandboxResult<Self> {
        let pid = child.id();
        let state = Arc::new(ChildState {
            exit: Mutex::new(None),
            signal: ResumeSignal::new(false),
        });
        let waiter = Arc::clone(&state);
        let (send_child, receive_child) = mpsc::channel::<std::process::Child>();
        let started = std::thread::Builder::new()
            .name(format!("ewe-sandbox-wait-{pid}"))
            .spawn(move || {
                let Ok(mut child) = receive_child.recv() else {
                    return;
                };
                let status = child.wait();
                let exit = match status {
                    Ok(status) => {
                        use std::os::unix::process::ExitStatusExt as _;
                        ProcessExit {
                            code: status.code(),
                            signal: status.signal(),
                        }
                    }
                    Err(_) => ProcessExit {
                        code: None,
                        signal: None,
                    },
                };
                *waiter.exit.lock().unwrap_or_else(PoisonError::into_inner) = Some(exit);
                waiter.signal.set(true);
            });
        if started.is_err() {
            let mut child = child;
            let _ = child.kill();
            let _ = child.wait();
            return Err(SandboxError::Io {
                op: "spawn process".to_string(),
                message: "the wait thread did not start".to_string(),
            }
            .into());
        }
        let _ = send_child.send(child);
        Ok(Self { pid, state })
    }
}

#[cfg(unix)]
impl ChildProcess for NativeChild {
    fn pid(&self) -> u32 {
        self.pid
    }

    fn signal(&self, signal: i32) -> SandboxResult<()> {
        let recorded = self
            .state
            .exit
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some();
        if recorded {
            return Ok(());
        }
        let pid = libc::pid_t::try_from(self.pid).map_err(|_| SandboxError::Io {
            op: "signal process".to_string(),
            message: "the process identifier does not fit a signal call".to_string(),
        })?;
        // SAFETY: `pid` is the child that this value started, and the exit is
        // checked above under the lock that the wait thread writes.
        let result = unsafe { libc::kill(pid, signal) };
        if result != 0 {
            return Err(SandboxError::Io {
                op: "signal process".to_string(),
                message: std::io::Error::last_os_error().to_string(),
            }
            .into());
        }
        Ok(())
    }

    fn wait(&self) -> BoxFuture<'_, SandboxResult<ProcessExit>> {
        let state = Arc::clone(&self.state);
        Box::pin(futures::future::poll_fn(move |context| {
            let exit = *state.exit.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(exit) = exit {
                return Poll::Ready(Ok(exit));
            }
            state
                .signal
                .register(&ReadinessWaker::from_waker(context.waker().clone()));
            let exit = *state.exit.lock().unwrap_or_else(PoisonError::into_inner);
            match exit {
                Some(exit) => Poll::Ready(Ok(exit)),
                None => Poll::Pending,
            }
        }))
    }

    fn try_wait(&self) -> SandboxResult<Option<ProcessExit>> {
        Ok(*self
            .state
            .exit
            .lock()
            .unwrap_or_else(PoisonError::into_inner))
    }
}

/// Turns a slave endpoint into a Connect RPC transport.
///
/// The client read timeout is [`SandboxLimits::rpc_timeout`]. A streaming call
/// ends when the slave or the substrate ends it.
#[derive(Clone, Copy, Debug, Default)]
pub struct NativeConnector;

#[cfg(any(feature = "artifacts", feature = "slave", feature = "testing"))]
impl SlaveConnector for NativeConnector {
    fn connect(
        &self,
        _ctx: &Ctx,
        endpoint: &SlaveEndpoint,
        limits: &SandboxLimits,
    ) -> SandboxResult<Arc<dyn Transport>> {
        let timeout = limits.rpc_timeout;
        let client = match endpoint {
            SlaveEndpoint::Unix { path } => {
                #[cfg(unix)]
                {
                    HttpClientBuilder::new()
                        .unix_socket(path)
                        .unix_read_timeout(timeout)
                        .read_timeout(timeout)
                        // The slave is local: the 100-continue handshake only adds a wait.
                        .expect_continue(false)
                        .build()
                }
                #[cfg(not(unix))]
                {
                    let _ = path;
                    return Err(SandboxError::InvalidSpec {
                        field: "endpoint".to_string(),
                        reason: "a Unix domain socket needs a Unix host".to_string(),
                    }
                    .into());
                }
            }
            SlaveEndpoint::Tcp { host, port } => {
                let address = resolve_address(host, *port)?;
                HttpClientBuilder::new()
                    .resolve_to(address)
                    .read_timeout(timeout)
                    .expect_continue(false)
                    .build()
            }
            SlaveEndpoint::FirecrackerVsock { uds, port } => {
                #[cfg(unix)]
                {
                    let preamble = format!("CONNECT {port}\n").into_bytes();
                    HttpClientBuilder::new()
                        .unix_socket(uds)
                        .unix_read_timeout(timeout)
                        .unix_socket_preamble(preamble, b"OK ".to_vec(), 32)
                        .read_timeout(timeout)
                        .expect_continue(false)
                        .build()
                }
                #[cfg(not(unix))]
                {
                    let _ = (uds, port);
                    return Err(SandboxError::InvalidSpec {
                        field: "endpoint".to_string(),
                        reason: "a Firecracker vsock needs a Unix host".to_string(),
                    }
                    .into());
                }
            }
            SlaveEndpoint::CloudflarePort { .. } => {
                return Err(SandboxError::InvalidSpec {
                    field: "endpoint".to_string(),
                    reason: "a Cloudflare container port is not reachable from a native host"
                        .to_string(),
                }
                .into());
            }
            SlaveEndpoint::CloudflareDo { .. } => {
                return Err(SandboxError::PlatformMismatch {
                    expected: crate::shared::platform::PlatformKind::Cloudflare,
                    actual: crate::shared::platform::PlatformKind::Native,
                }
                .into());
            }
        };
        Ok(Arc::new(H1Transport::new(client)))
    }
}

/// A connector for a build with no network feature.
///
/// The host file system and the process spawner are useful without the network
/// stack. A build with no artifact, Firecracker, slave or testing feature has no
/// client to dial with, so the connector gives a typed error.
#[cfg(not(any(feature = "artifacts", feature = "slave", feature = "testing")))]
impl SlaveConnector for NativeConnector {
    fn connect(
        &self,
        _ctx: &Ctx,
        _endpoint: &SlaveEndpoint,
        _limits: &SandboxLimits,
    ) -> SandboxResult<Arc<dyn foundation_connectrpc::shared::transport::Transport>> {
        Err(SandboxError::Io {
            op: "connect".to_string(),
            message: "this build has no network feature".to_string(),
        }
        .into())
    }
}

/// Resolves `host:port` to one socket address.
#[cfg(any(feature = "artifacts", feature = "slave", feature = "testing"))]
fn resolve_address(host: &str, port: u16) -> SandboxResult<std::net::SocketAddr> {
    use std::net::ToSocketAddrs as _;
    let mut addresses = (host, port)
        .to_socket_addrs()
        .map_err(|error| SandboxError::Io {
            op: "resolve slave address".to_string(),
            message: error.to_string(),
        })?;
    addresses.next().ok_or_else(|| {
        SandboxError::Io {
            op: "resolve slave address".to_string(),
            message: format!("{host}:{port} resolved to no address"),
        }
        .into()
    })
}

/// Opens the foundation filesystem at the native process boundary.
///
/// # Errors
/// Returns an error when the process directory or filesystem is unavailable.
pub fn host_file_system() -> SandboxResult<DynFs> {
    native_host_file_system().map(DynFs::from_async)
}

/// Opens the native foundation filesystem before starting host services.
/// # Errors
/// Returns an error when the process directory or filesystem is unavailable.
pub fn native_host_file_system() -> SandboxResult<FoundationNativeFs> {
    let working_directory = std::env::current_dir()
        .map_err(|error| io_error("open filesystem", Path::new("."), &error))?;
    FoundationNativeFs::for_host(working_directory).map_err(|error| {
        SandboxError::Io {
            op: "open filesystem".to_string(),
            message: error.to_string(),
        }
        .into()
    })
}

/// Default and effective locations for native sandbox data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SandboxPaths {
    /// The default data root for this user.
    pub root: PathBuf,
    /// Durable service state and sandbox records.
    pub state: PathBuf,
    /// Downloaded tools and artifacts.
    pub cache: PathBuf,
    /// Named hosts, routes and credentials.
    pub registry: PathBuf,
}

impl SandboxPaths {
    /// Resolve the paths from the host environment.
    ///
    /// Explicit overrides take precedence. Existing installations continue
    /// to use their data in place when the new location is empty.
    #[must_use]
    pub fn discover(fs: &DynFs, env: impl Fn(&str) -> Option<String>) -> Self {
        let path = |name| setting_path(&env, name);
        let home = home_directory(&env);
        let explicit_root = path("EWE_SANDBOX_CONFIG_DIR");
        let root = explicit_root
            .clone()
            .unwrap_or_else(|| home.join("config/ewe_sandbox"));
        let legacy_state = path("XDG_RUNTIME_DIR").map_or_else(
            || PathBuf::from(format!("/tmp/ewe-sbx-{}", user_id(&env))),
            |dir| dir.join("ewe-sbx"),
        );
        let legacy_cache = path("XDG_CACHE_HOME")
            .unwrap_or_else(|| home.join(".cache"))
            .join("ewe-sandbox");
        let legacy_registry = path("XDG_CONFIG_HOME")
            .or_else(|| path("LOCALAPPDATA"))
            .unwrap_or_else(|| home.join(".config"))
            .join("ewe-sandbox");
        let state = path("EWE_SANDBOX_STATE_DIR")
            .or_else(|| explicit_root.as_ref().map(|dir| dir.join("state")))
            .unwrap_or_else(|| {
                installed_path(root.join("state"), legacy_state, |dir| {
                    is_directory(fs, &dir.join("records"))
                        || is_directory(fs, &dir.join("sandbox-enrollment"))
                        || fs
                            .stat(&dir.join(".native-storage-state.toml").to_string_lossy())
                            .is_ok()
                })
            });
        let cache = path("EWE_SANDBOX_CACHE_DIR")
            .or_else(|| explicit_root.as_ref().map(|dir| dir.join("cache")))
            .unwrap_or_else(|| {
                installed_path(root.join("cache"), legacy_cache, |dir| {
                    fs.open_dir(&dir.to_string_lossy())
                        .and_then(|directory| directory.list())
                        .is_ok_and(|entries| !entries.is_empty())
                })
            });
        let registry = path("EWE_SANDBOX_REGISTRY_DIR")
            .or_else(|| explicit_root.as_ref().map(|dir| dir.join("registry")))
            .unwrap_or_else(|| {
                installed_path(root.join("registry"), legacy_registry, |dir| {
                    is_directory(fs, &dir.join("sandbox-hosts"))
                        || is_directory(fs, &dir.join("sandbox-host-credentials"))
                })
            });
        Self {
            root,
            state,
            cache,
            registry,
        }
    }
}

impl SandboxPaths {
    /// Reads the configured root without inspecting the filesystem.
    #[must_use]
    pub fn root_from_env(env: impl Fn(&str) -> Option<String>) -> PathBuf {
        setting_path(&env, "EWE_SANDBOX_CONFIG_DIR")
            .unwrap_or_else(|| home_directory(&env).join("config/ewe_sandbox"))
    }
}

fn setting_path(env: &impl Fn(&str) -> Option<String>, name: &str) -> Option<PathBuf> {
    env(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn home_directory(env: &impl Fn(&str) -> Option<String>) -> PathBuf {
    #[cfg(windows)]
    let home = setting_path(env, "USERPROFILE").or_else(|| setting_path(env, "HOME"));
    #[cfg(not(windows))]
    let home = setting_path(env, "HOME");
    home.unwrap_or_default()
}

fn is_directory(fs: &DynFs, path: &Path) -> bool {
    fs.stat(&path.to_string_lossy())
        .is_ok_and(|metadata| metadata.file_type == VfsFileType::Directory)
}

fn installed_path(current: PathBuf, legacy: PathBuf, has_data: impl Fn(&Path) -> bool) -> PathBuf {
    if !has_data(&current) && has_data(&legacy) {
        legacy
    } else {
        current
    }
}

impl HostConfig {
    /// Reads the host paths and the driver order.
    ///
    /// `env` maps a name to its value. A boundary passes the real environment
    /// reader; a test passes a map. `exe_dir` is the directory of the host
    /// program, for the programs that ship beside it.
    ///
    /// Sources, in order:
    ///
    /// | Field | Sources |
    /// |---|---|
    /// | `state_dir` | `EWE_SANDBOX_STATE_DIR`; existing state; `config/ewe_sandbox/state` under the home directory |
    /// | `registry_dir` | `EWE_SANDBOX_REGISTRY_DIR`; the configured local registry |
    /// | `cache_dir` | `EWE_SANDBOX_CACHE_DIR`; existing cache; `config/ewe_sandbox/cache` under the home directory |
    /// | `slave_path` | `EWE_SANDBOX_SLAVE`; managed guest; legacy guest; `<exe_dir>/agent_sandbox-<guest_arch>` |
    /// | `firecracker_path` | `EWE_FIRECRACKER`; managed runtime; `firecracker` on `PATH` |
    /// | `krun_runner_path` | `EWE_SANDBOX_KRUN`; `<exe_dir>/agent_sandbox` |
    /// | `libkrun_path` | `EWE_LIBKRUN`; none |
    /// | `libkrun_probe_timeout` | `EWE_SANDBOX_LIBKRUN_PROBE_TIMEOUT_SECONDS`; 30 seconds |
    /// | `terminate_grace` | `EWE_SANDBOX_TERMINATE_GRACE_MS`. The default is one second. |
    /// | `driver_order` | `EWE_SANDBOX_DRIVERS` (comma list); platform preference |
    #[must_use]
    pub fn discover(fs: &DynFs, env: impl Fn(&str) -> Option<String>, exe_dir: &Path) -> Self {
        let SandboxPaths {
            state: state_dir,
            cache: cache_dir,
            registry: registry_dir,
            ..
        } = SandboxPaths::discover(fs, &env);
        let arch = GuestArch::host();
        let managed_guest = crate::shared::host::managed_guest(&cache_dir, arch);
        let slave_path = env("EWE_SANDBOX_SLAVE")
            .map(PathBuf::from)
            .or_else(|| existing_program(fs, managed_guest.clone()))
            .or_else(|| existing_program(fs, managed_guest.with_file_name("agent_sandbox")))
            .or_else(|| sibling_program(fs, exe_dir, &format!("agent_sandbox-{}", arch.as_str())))
            .unwrap_or(managed_guest);
        let firecracker_path = env("EWE_FIRECRACKER")
            .map(PathBuf::from)
            .or_else(|| existing_program(fs, crate::shared::host::managed_firecracker(&cache_dir)))
            .or_else(|| find_on_path(fs, &env, "firecracker"));
        let unified_host = sibling_program(fs, exe_dir, "agent_sandbox");
        let firecracker_net_path = env("EWE_FIRECRACKER_NET").map(PathBuf::from).or_else(|| {
            unified_host
                .clone()
                .filter(|_| cfg!(all(feature = "firecracker", target_os = "linux")))
        });
        let krun_runner_path = env("EWE_SANDBOX_KRUN")
            .map(PathBuf::from)
            .or_else(|| unified_host.filter(|_| cfg!(feature = "libkrun-runner")));
        let libkrun_path = env("EWE_LIBKRUN").map(PathBuf::from);
        let libkrun_probe_timeout = env("EWE_SANDBOX_LIBKRUN_PROBE_TIMEOUT_SECONDS")
            .and_then(|value| value.parse::<std::num::NonZeroU32>().ok())
            .map_or_else(
                crate::shared::host::default_libkrun_probe_timeout,
                |seconds| std::time::Duration::from_secs(u64::from(seconds.get())),
            );
        let terminate_grace = env("EWE_SANDBOX_TERMINATE_GRACE_MS")
            .and_then(|value| value.parse::<u64>().ok())
            .map_or_else(
                crate::shared::host::default_terminate_grace,
                std::time::Duration::from_millis,
            );
        let mkfs_ext4_path = env("EWE_MKFS_EXT4")
            .map(PathBuf::from)
            .or_else(|| find_on_path(fs, &env, "mkfs.ext4"))
            .or_else(|| existing_program(fs, PathBuf::from("/usr/sbin/mkfs.ext4")));
        let image_verification = match env("EWE_SANDBOX_IMAGE_VERIFICATION").as_deref() {
            None | Some("on-change") => ImageVerification::OnChange,
            Some("manual") => ImageVerification::Manual,
            Some("always") => ImageVerification::Always,
            Some(_) => {
                tracing::warn!("unknown image verification policy; verifying every use");
                ImageVerification::Always
            }
        };
        let driver_order = env("EWE_SANDBOX_DRIVERS")
            .map(|list| parse_driver_order(&list))
            .filter(|order| !order.is_empty())
            .unwrap_or_else(crate::shared::host::default_driver_order);
        Self {
            state_dir,
            cache_dir,
            registry_dir,
            slave_path: Some(slave_path),
            firecracker_path,
            firecracker_net_path,
            krun_runner_path,
            libkrun_path,
            libkrun_probe_timeout,
            terminate_grace,
            mkfs_ext4_path,
            driver_order,
            artifact_limits: crate::shared::limits::ArtifactLimits::default(),
            image_limits: ImageLimits::default().with_verification(image_verification),
        }
    }
}

/// The user identifier for the state-directory fallback.
fn user_id(env: &impl Fn(&str) -> Option<String>) -> u32 {
    if let Some(uid) = env("UID").and_then(|value| value.parse().ok()) {
        return uid;
    }
    #[cfg(unix)]
    {
        // SAFETY: `getuid` reads the process credential and has no side effect.
        unsafe { libc::getuid() }
    }
    #[cfg(not(unix))]
    {
        0
    }
}

fn existing_program(fs: &DynFs, path: PathBuf) -> Option<PathBuf> {
    fs.stat(&path.to_string_lossy())
        .is_ok_and(|metadata| metadata.file_type == VfsFileType::Regular)
        .then_some(path)
}

/// Finds a program on `PATH`.
fn find_on_path(
    fs: &DynFs,
    env: &impl Fn(&str) -> Option<String>,
    program: &str,
) -> Option<PathBuf> {
    let path = env("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(program))
        .find_map(|candidate| existing_program(fs, candidate))
}

/// Finds `program` next to `exe_dir`, or one directory above it.
///
/// A Cargo test binary sits in `target/<profile>/deps`, and the binary of the same
/// package sits in `target/<profile>`.
fn sibling_program(fs: &DynFs, exe_dir: &Path, program: &str) -> Option<PathBuf> {
    existing_program(fs, exe_dir.join(program)).or_else(|| {
        let above = exe_dir.parent()?.join(program);
        existing_program(fs, above)
    })
}

/// Parses a comma list of driver identifiers.
fn parse_driver_order(list: &str) -> Vec<DriverId> {
    use std::str::FromStr as _;
    list.split(',')
        .filter_map(|entry| DriverId::from_str(entry.trim()).ok())
        .collect()
}
