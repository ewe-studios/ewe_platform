//! The side-effect bundles of the native roles.
//!
//! Only a boundary builds a bundle and puts it in the
//! [`Ctx`](foundation_context::Ctx). Library code reads it with
//! [`SandboxHost::from_ctx`] or [`SlaveHost::from_ctx`] and never falls back to
//! the real system.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use foundation_connectrpc::shared::transport::Transport;
use foundation_context::Ctx;
#[cfg(unix)]
use serde::{Deserialize, Serialize};

use crate::shared::driver::SlaveEndpoint;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::ids::DriverId;
use crate::shared::limits::{ArtifactLimits, SandboxLimits};
#[cfg(unix)]
use crate::shared::BoxFuture;

/// The platform preference for compatible native drivers.
#[must_use]
pub fn default_driver_order() -> Vec<DriverId> {
    #[cfg(target_os = "linux")]
    {
        vec![DriverId::Firecracker, DriverId::Libkrun, DriverId::Docker]
    }
    #[cfg(target_os = "macos")]
    {
        vec![DriverId::Libkrun, DriverId::Docker]
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        vec![DriverId::Docker]
    }
}

/// The Firecracker executable installed under the given cache.
#[must_use]
pub fn managed_firecracker(cache: &Path) -> PathBuf {
    cache.join("tools/firecracker")
}

/// The Linux guest executable installed for the given architecture.
#[must_use]
pub fn managed_guest(cache: &Path, arch: crate::shared::spec::GuestArch) -> PathBuf {
    cache
        .join("tools/guest")
        .join(arch.as_str())
        .join("ewe_sandbox_slave")
}

/// The side effects of the native control plane.
#[derive(Clone)]
pub struct SandboxHost {
    /// Starts host processes.
    #[cfg(unix)]
    pub processes: Arc<dyn ProcessSpawner>,
    /// Turns a slave endpoint into an RPC transport.
    pub connector: Arc<dyn SlaveConnector>,
    /// The host paths and driver order.
    pub config: Arc<HostConfig>,
}

impl SandboxHost {
    /// Reads the bundle from `ctx`.
    ///
    /// # Errors
    /// [`SandboxError::HostNotConfigured`] when the context holds no bundle.
    pub fn from_ctx(ctx: &Ctx) -> SandboxResult<Self> {
        ctx.get::<Self>()
            .map(|host| (*host).clone())
            .ok_or_else(|| SandboxError::HostNotConfigured.into())
    }
}

/// Turns a slave endpoint into an RPC transport.
pub trait SlaveConnector: Send + Sync + 'static {
    /// Connects to `endpoint` with the limits of the sandbox.
    ///
    /// # Errors
    /// [`crate::shared::error::SandboxError::Io`] or
    /// [`crate::shared::error::SandboxError::Rpc`] when the transport fails.
    fn connect(
        &self,
        ctx: &Ctx,
        endpoint: &SlaveEndpoint,
        limits: &SandboxLimits,
    ) -> SandboxResult<Arc<dyn Transport>>;
}

/// The host paths and the driver order of the native control plane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostConfig {
    /// The directory for durable state and run files.
    pub state_dir: PathBuf,
    /// The directory for downloaded and built files.
    pub cache_dir: PathBuf,
    /// The local registry that provides the native host identity.
    pub registry_dir: PathBuf,
    /// The path of the Linux `agent_sandbox` guest executable.
    pub slave_path: Option<PathBuf>,
    /// The path of the Firecracker program.
    pub firecracker_path: Option<PathBuf>,
    /// The path of `agent_sandbox` for the `fc_net` role, which makes the private network
    /// namespace and the TAP device of a Firecracker guest network (spec 92).
    pub firecracker_net_path: Option<PathBuf>,
    /// The path of the libkrun runner program.
    pub krun_runner_path: Option<PathBuf>,
    /// The path of the libkrun library.
    pub libkrun_path: Option<PathBuf>,
    /// The deadline for all host programs in one libkrun probe.
    ///
    /// Default 30 seconds. A cold signed Apple Silicon runner can need 14 seconds to load.
    pub libkrun_probe_timeout: Duration,
    /// The time a host process can exit after a termination signal.
    /// The default is one second, the existing Firecracker and libkrun grace.
    pub terminate_grace: Duration,
    /// The path of `mkfs.ext4` (feature 12). `None` searches the host.
    pub mkfs_ext4_path: Option<PathBuf>,
    /// The driver order. The default is Firecracker, libkrun and Docker.
    pub driver_order: Vec<DriverId>,
    /// The limits of the guest-artifact store (feature 03).
    pub artifact_limits: ArtifactLimits,
    /// The limits of the sandbox image store (feature 12).
    pub image_limits: crate::shared::limits::ImageLimits,
}

pub(crate) fn default_libkrun_probe_timeout() -> Duration {
    Duration::from_secs(30)
}

pub(crate) fn default_terminate_grace() -> Duration {
    Duration::from_secs(1)
}

impl Default for HostConfig {
    fn default() -> Self {
        Self {
            state_dir: PathBuf::new(),
            cache_dir: PathBuf::new(),
            registry_dir: PathBuf::new(),
            slave_path: None,
            firecracker_path: None,
            firecracker_net_path: None,
            krun_runner_path: None,
            libkrun_path: None,
            libkrun_probe_timeout: default_libkrun_probe_timeout(),
            terminate_grace: default_terminate_grace(),
            mkfs_ext4_path: None,
            driver_order: default_driver_order(),
            artifact_limits: ArtifactLimits::default(),
            image_limits: crate::shared::limits::ImageLimits::default(),
        }
    }
}

impl HostConfig {
    /// Sets the time between host process termination and forced stop.
    #[must_use]
    pub fn with_terminate_grace(mut self, grace: Duration) -> Self {
        self.terminate_grace = grace;
        self
    }
}

/// Starts host processes.
#[cfg(unix)]
pub trait ProcessSpawner: Send + Sync + 'static {
    /// Starts one process.
    ///
    /// # Errors
    /// [`SandboxError::Io`] when the program cannot start.
    fn spawn(&self, spec: ProcessSpec) -> BoxFuture<'_, SandboxResult<Box<dyn ChildProcess>>>;

    /// Return a stable handle only if this process owns all named sockets.
    /// Hosts without a safe process descriptor decline recovery.
    ///
    /// # Errors
    /// Returns a host error if the identity check fails.
    fn recover(
        &self,
        _ctx: Ctx,
        _pid: u32,
        _sockets: &[&Path],
        _interval: Duration,
    ) -> SandboxResult<Option<Arc<dyn ChildProcess>>> {
        Ok(None)
    }

    /// Whether a process with `pid` exists.
    ///
    /// A stale run directory of a control plane that crashed names a process
    /// that does not exist. A host that cannot tell answers `true`, so a sweep
    /// never removes a directory of a live process.
    fn is_running(&self, pid: u32) -> bool;
}

/// One host process to start.
#[cfg(unix)]
pub struct ProcessSpec {
    /// The program path.
    pub program: PathBuf,
    /// The arguments after the program.
    pub args: Vec<String>,
    /// The full environment. Nothing is inherited.
    pub env: Vec<(String, String)>,
    /// The working directory.
    pub cwd: PathBuf,
    /// The standard output file, opened for append.
    pub stdout: PathBuf,
    /// The standard error file, opened for append.
    pub stderr: PathBuf,
    /// Whether the child dies when this process dies.
    pub kill_with_parent: bool,
    /// File descriptors that the child inherits, as
    /// `(number in the child, descriptor)`.
    ///
    /// It is empty except for the libkrun lifeline on macOS (feature 09).
    pub extra_fds: Vec<(i32, std::os::fd::OwnedFd)>,
}

/// One started host process.
#[cfg(unix)]
pub trait ChildProcess: Send + Sync + 'static {
    /// The process identifier.
    fn pid(&self) -> u32;

    /// Sends one signal to the process.
    ///
    /// # Errors
    /// [`SandboxError::Io`] when the signal cannot be sent.
    fn signal(&self, signal: i32) -> SandboxResult<()>;

    /// Waits for the process. It can be awaited more than once.
    fn wait(&self) -> BoxFuture<'_, SandboxResult<ProcessExit>>;

    /// Returns the exit state without waiting, or `None` while the process
    /// runs.
    ///
    /// # Errors
    /// [`SandboxError::Io`] when the state cannot be read.
    fn try_wait(&self) -> SandboxResult<Option<ProcessExit>>;
}

/// How one host process ended.
#[cfg(unix)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessExit {
    /// The exit code, when the process exited with one.
    pub code: Option<i32>,
    /// The signal, when a signal ended the process.
    pub signal: Option<i32>,
}

/// The guest side effects of the slave.
///
/// The real one is `SlaveHost::native()`, which the slave entry point builds.
/// A test gives a fake only for the parts that need root rights: the mounts and
/// the power off. Process start, pipes and signals are not behind a trait: they
/// are the slave's own job, they need no root right, and the tests use the real
/// ones.
#[derive(Clone)]
pub struct SlaveHost {
    /// Mounts, directories and the files that a mount needs.
    pub mounts: Arc<dyn GuestMounts>,
    /// The sync and the power off of the machine.
    pub power: Arc<dyn GuestPower>,
}

impl SlaveHost {
    /// Reads the bundle from `ctx`.
    ///
    /// # Errors
    /// [`SandboxError::HostNotConfigured`] when the context holds no bundle.
    pub fn from_ctx(ctx: &Ctx) -> SandboxResult<Self> {
        ctx.get::<Self>()
            .map(|host| (*host).clone())
            .ok_or_else(|| SandboxError::HostNotConfigured.into())
    }
}

/// The mounts of the guest.
pub trait GuestMounts: Send + Sync + 'static {
    /// Mounts `source` on `target` with `fstype`, `flags` and `data`.
    ///
    /// # Errors
    /// The operating system error of the mount call.
    fn mount(
        &self,
        source: &str,
        target: &Path,
        fstype: &str,
        flags: u64,
        data: &str,
    ) -> std::io::Result<()>;

    /// Makes `path` and its parents, with `mode`.
    ///
    /// # Errors
    /// The operating system error of the directory calls.
    fn mkdir_p(&self, path: &Path, mode: u32) -> std::io::Result<()>;

    /// Writes `data` to `path`, and replaces its contents.
    ///
    /// # Errors
    /// The operating system error of the file calls.
    fn write_file(&self, path: &Path, data: &[u8]) -> std::io::Result<()>;

    /// Create the empty file only when its path has no entry.
    ///
    /// # Errors
    /// The operating system error of creating a missing file.
    fn ensure_file(&self, path: &Path) -> std::io::Result<()>;
}

/// The power state of the guest.
pub trait GuestPower: Send + Sync + 'static {
    /// Flushes the file system buffers.
    fn sync(&self);

    /// Powers the machine off. A successful call never returns: the guest stops
    /// before the result can leave.
    ///
    /// # Errors
    /// The operating system error of the reboot call.
    fn power_off(&self) -> std::io::Result<std::convert::Infallible>;
}
