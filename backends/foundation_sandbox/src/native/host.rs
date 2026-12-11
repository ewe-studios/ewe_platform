//! The real side effects of the native control plane.
//!
//! This module holds the only code of the control side that starts a host
//! process, dials a socket or touches the real file system (invariant I12 of
//! feature 05). The library reads the [`SandboxHost`] bundle from the
//! [`Ctx`](foundation_context::Ctx); only a boundary builds it with
//! [`SandboxHost::native`].
//!
//! - [`NativeFs`] is the real [`HostFs`].
//! - [`NativeProcessSpawner`] starts one host process on a dedicated thread, so
//!   `PR_SET_PDEATHSIG` names a thread that lives as long as the process.
//! - [`NativeConnector`] turns a slave endpoint into a Connect RPC transport.
//! - [`HostConfig::discover`] reads the host paths and the driver order from the
//!   environment.
//!
//! The module is native only. A Worker has no host file system.

use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
#[cfg(unix)]
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
#[cfg(unix)]
use std::sync::{mpsc, Mutex, PoisonError};
#[cfg(unix)]
use std::task::Poll;

#[cfg(any(
    feature = "artifacts",
    feature = "firecracker",
    feature = "slave",
    feature = "testing"
))]
use foundation_connectrpc::shared::transport::Transport;
#[cfg(any(
    feature = "artifacts",
    feature = "firecracker",
    feature = "slave",
    feature = "testing"
))]
use foundation_connectrpc::H1Transport;
use foundation_context::Ctx;
#[cfg(unix)]
use foundation_core::valtron::{EventReadiness, ReadinessWaker, ResumeSignal};
use foundation_nativeapis::native::vfs::NativeFs as FoundationNativeFs;
use foundation_nativeapis::shared::vfs::dynfs::DynFs;
use foundation_nativeapis::shared::vfs::VfsFileType;
#[cfg(any(
    feature = "artifacts",
    feature = "firecracker",
    feature = "slave",
    feature = "testing"
))]
use foundation_netio::HttpClientBuilder;

use crate::shared::driver::SlaveEndpoint;
use crate::shared::error::{SandboxError, SandboxResult};
#[cfg(unix)]
use crate::shared::host::{ChildProcess, ProcessExit, ProcessSpawner, ProcessSpec};
use crate::shared::host::{HostConfig, HostFs, SandboxHost, SlaveConnector};
use crate::shared::ids::DriverId;
use crate::shared::limits::SandboxLimits;
use crate::shared::spec::GuestArch;
#[cfg(unix)]
use crate::shared::BoxFuture;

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
    use crate::native::record::FileRecordStore;
    use crate::shared::control::SandboxManager;
    use crate::shared::driver::SandboxDriver;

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
            // A nested child and the Cloudflare drivers are not part of a
            // native local host.
            DriverId::Host
            | DriverId::None
            | DriverId::Nested
            | DriverId::CloudflareContainer
            | DriverId::CloudflareDo => {}
        }
    }
    #[cfg(target_os = "linux")]
    if let Some(driver) = ctx.get::<crate::native::host_slave::HostSlaveDriver>() {
        drivers.push(driver);
    }
    let files = ctx
        .get::<FoundationNativeFs>()
        .ok_or(SandboxError::HostNotConfigured)?;
    let store = FileRecordStore::new(ctx, &files, &host.config.state_dir).await?;
    // The nested driver serves a child sandbox in a parent container
    // (feature 11). It is in every local control plane; the automatic driver
    // choice never picks it, because a child names it.
    if let Some(driver) = config.only_driver {
        if !drivers.iter().any(|registered| registered.id() == driver) {
            return Err(SandboxError::DriverUnavailable {
                driver,
                reason: "this build has no driver for the selected platform".into(),
            }
            .into());
        }
    }
    let manager = SandboxManager::with_nested_driver(
        ctx.clone(),
        drivers,
        host.connector.clone(),
        Arc::new(store),
        config,
    );
    // A local `run --image` needs the image store to resolve the reference
    // (feature 13, section 6.5).
    #[cfg(all(unix, feature = "images"))]
    let manager = manager.with_image_resolver(Arc::new(ImageStore::new(ctx.clone(), host.clone())));
    Ok(Arc::new(manager))
}

/// The host file system behind [`HostFs`].
///
/// The value holds no state, so a clone is free.
#[derive(Clone, Copy, Debug, Default)]
pub struct NativeFs;

impl NativeFs {
    /// The real host file system.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

/// A host input or output error with its operation and path.
fn io_error(op: &str, path: &Path, error: &std::io::Error) -> SandboxError {
    SandboxError::Io {
        op: op.to_string(),
        message: format!("{}: {error}", path.display()),
    }
}

impl HostFs for NativeFs {
    fn create_dir_all(&self, path: &Path, mode: u32) -> SandboxResult<()> {
        let mut builder = std::fs::DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(mode & 0o7777);
        }
        #[cfg(not(unix))]
        let _ = mode;
        builder
            .create(path)
            .map_err(|error| io_error("create_dir_all", path, &error).into())
    }

    #[cfg(unix)]
    fn short_run_directory(&self, state: &Path) -> SandboxResult<PathBuf> {
        use sha2::{Digest, Sha256};
        use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _};

        let absolute = std::path::absolute(state)
            .map_err(|error| io_error("resolve state path", state, &error))?;
        let digest = format!(
            "{:x}",
            Sha256::digest(absolute.as_os_str().as_encoded_bytes())
        );
        // SAFETY: geteuid reads this process's effective user identifier.
        let owner = unsafe { libc::geteuid() };
        let path = PathBuf::from(format!("/tmp/ewe-sbx-{owner}-{}", &digest[..16]));
        match std::fs::DirBuilder::new().mode(0o700).create(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(io_error("create short run directory", &path, &error).into()),
        }
        let metadata = std::fs::symlink_metadata(&path)
            .map_err(|error| io_error("inspect short run directory", &path, &error))?;
        if !metadata.is_dir() || metadata.uid() != owner || metadata.mode() & 0o077 != 0 {
            return Err(SandboxError::Io {
                op: "inspect short run directory".to_string(),
                message: format!(
                    "{} must be private and owned by the current user",
                    path.display()
                ),
            }
            .into());
        }
        Ok(path)
    }

    #[cfg(unix)]
    fn set_executable(&self, path: &Path) -> SandboxResult<()> {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))
            .map_err(|error| io_error("set executable permission", path, &error).into())
    }

    fn remove_dir_all(&self, path: &Path) -> SandboxResult<()> {
        match std::fs::remove_dir_all(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(io_error("remove_dir_all", path, &error).into()),
        }
    }

    fn remove_file(&self, path: &Path) -> SandboxResult<()> {
        match std::fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(io_error("remove_file", path, &error).into()),
        }
    }

    fn write(&self, path: &Path, data: &[u8]) -> SandboxResult<()> {
        std::fs::write(path, data).map_err(|error| io_error("write", path, &error).into())
    }

    fn read(&self, path: &Path, max: usize) -> SandboxResult<Vec<u8>> {
        let file = File::open(path).map_err(|error| io_error("read", path, &error))?;
        let mut bytes = Vec::new();
        file.take(max as u64)
            .read_to_end(&mut bytes)
            .map_err(|error| io_error("read", path, &error))?;
        Ok(bytes)
    }

    fn open_read(&self, path: &Path) -> SandboxResult<Box<dyn Read + Send + Sync>> {
        let file = File::open(path).map_err(|error| io_error("open_read", path, &error))?;
        Ok(Box::new(file))
    }

    fn file_size(&self, path: &Path) -> SandboxResult<u64> {
        std::fs::metadata(path)
            .map(|metadata| metadata.len())
            .map_err(|error| io_error("file_size", path, &error).into())
    }

    fn tail(&self, path: &Path, max: usize) -> SandboxResult<Vec<u8>> {
        let mut file = File::open(path).map_err(|error| io_error("tail", path, &error))?;
        let length = file
            .seek(SeekFrom::End(0))
            .map_err(|error| io_error("tail", path, &error))?;
        let start = length.saturating_sub(max as u64);
        file.seek(SeekFrom::Start(start))
            .map_err(|error| io_error("tail", path, &error))?;
        let mut bytes = Vec::new();
        file.take(max as u64)
            .read_to_end(&mut bytes)
            .map_err(|error| io_error("tail", path, &error))?;
        Ok(bytes)
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn rename(&self, from: &Path, to: &Path) -> SandboxResult<()> {
        std::fs::rename(from, to).map_err(|error| {
            SandboxError::Io {
                op: "rename".to_string(),
                message: format!("{} to {}: {error}", from.display(), to.display()),
            }
            .into()
        })
    }

    fn create_file(&self, path: &Path) -> SandboxResult<Box<dyn Write + Send>> {
        let file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)
            .map_err(|error| io_error("create_file", path, &error))?;
        Ok(Box::new(file))
    }

    fn modified(&self, path: &Path) -> Option<foundation_compact::SystemTime> {
        std::fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .ok()
    }

    fn read_dir(&self, path: &Path) -> SandboxResult<Vec<PathBuf>> {
        let entries =
            std::fs::read_dir(path).map_err(|error| io_error("read_dir", path, &error))?;
        let mut paths = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|error| io_error("read_dir", path, &error))?;
            paths.push(entry.path());
        }
        Ok(paths)
    }

    fn is_openable_read_write(&self, path: &Path) -> bool {
        OpenOptions::new().read(true).write(true).open(path).is_ok()
    }

    fn entry_meta(&self, path: &Path) -> SandboxResult<crate::shared::host::EntryMeta> {
        let metadata = std::fs::symlink_metadata(path)
            .map_err(|error| io_error("entry_meta", path, &error))?;
        let file_type = metadata.file_type();
        let kind = if file_type.is_symlink() {
            crate::shared::host::EntryKind::Symlink
        } else if file_type.is_dir() {
            crate::shared::host::EntryKind::Directory
        } else if file_type.is_file() {
            crate::shared::host::EntryKind::File
        } else {
            crate::shared::host::EntryKind::Other
        };
        #[cfg(unix)]
        let mode = {
            use std::os::unix::fs::MetadataExt as _;
            metadata.mode() & 0o7777
        };
        #[cfg(not(unix))]
        let mode = if file_type.is_dir() { 0o755 } else { 0o644 };
        Ok(crate::shared::host::EntryMeta {
            kind,
            mode,
            size: metadata.len(),
        })
    }

    fn canonicalize(&self, path: &Path) -> SandboxResult<PathBuf> {
        std::fs::canonicalize(path).map_err(|error| io_error("canonicalize", path, &error).into())
    }

    fn read_link(&self, path: &Path) -> SandboxResult<PathBuf> {
        std::fs::read_link(path).map_err(|error| io_error("read_link", path, &error).into())
    }

    fn read_stream(&self, path: &Path) -> SandboxResult<Box<dyn Read + Send>> {
        let file = File::open(path).map_err(|error| io_error("read_stream", path, &error))?;
        Ok(Box::new(file))
    }

    fn clone_file(&self, from: &Path, to: &Path) -> SandboxResult<()> {
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| io_error("clone_file", parent, &error))?;
        }
        if reflink(from, to) {
            return Ok(());
        }
        // A reflink needs a file system that supports it. A sparse copy keeps
        // the holes on every file system that reports them, and it needs no
        // extra right.
        if sparse_copy(from, to).is_ok() {
            return Ok(());
        }
        // The file system cannot report its holes, or the copy failed. A plain
        // copy writes every byte, and it truncates the target first.
        let mut source = File::open(from).map_err(|error| io_error("clone_file", from, &error))?;
        let mut target = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(to)
            .map_err(|error| io_error("clone_file", to, &error))?;
        std::io::copy(&mut source, &mut target)
            .map_err(|error| io_error("clone_file", to, &error))?;
        Ok(())
    }

    fn lock_exclusive(&self, path: &Path) -> SandboxResult<crate::shared::host::FileLock> {
        #[cfg(unix)]
        {
            use std::os::fd::{AsRawFd as _, OwnedFd};

            let file = OpenOptions::new()
                .read(true)
                .write(true)
                .open(path)
                .map_err(|error| io_error("lock_exclusive", path, &error))?;
            let fd = OwnedFd::from(file);
            // SAFETY: `fd` is an open descriptor of this process. `flock` reads
            // only that descriptor and changes the lock state of its file.
            let result = unsafe { libc::flock(fd.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
            if result != 0 {
                return Err(
                    io_error("lock_exclusive", path, &std::io::Error::last_os_error()).into(),
                );
            }
            Ok(crate::shared::host::FileLock::new(fd))
        }
        #[cfg(not(unix))]
        {
            Err(io_error(
                "lock_exclusive",
                path,
                &std::io::Error::from(std::io::ErrorKind::Unsupported),
            )
            .into())
        }
    }
}

/// Copies the data extents of one file and leaves its holes as holes.
///
/// The kernel reports the extents with `SEEK_DATA` and `SEEK_HOLE`. A file
/// system that does not report them returns an error, and the caller copies
/// every byte instead.
///
/// # Errors
/// The operating system error of the seek, the read or the write. A file
/// system without extent reporting also gives an error.
fn sparse_copy(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut source = File::open(from)?;
    let size = source.metadata()?.len();
    let mut target = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(to)?;
    target.set_len(size)?;
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        use std::os::fd::AsRawFd as _;

        // The two calls have different numbers on the two systems: Linux
        // uses `SEEK_DATA = 3` and `SEEK_HOLE = 4`; macOS uses the reverse.
        #[cfg(target_os = "linux")]
        const SEEK_DATA: libc::c_int = 3;
        #[cfg(target_os = "linux")]
        const SEEK_HOLE: libc::c_int = 4;
        #[cfg(target_os = "macos")]
        const SEEK_DATA: libc::c_int = 4;
        #[cfg(target_os = "macos")]
        const SEEK_HOLE: libc::c_int = 3;
        let too_large = || {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "the file is too large for a sparse copy",
            )
        };
        let mut offset = 0_u64;
        while offset < size {
            let start = libc::off_t::try_from(offset).map_err(|_| too_large())?;
            // SAFETY: the descriptor is open, and the offsets come from the
            // file's own length.
            let data = unsafe { libc::lseek(source.as_raw_fd(), start, SEEK_DATA) };
            if data < 0 {
                let error = std::io::Error::last_os_error();
                if error.raw_os_error() == Some(libc::ENXIO) {
                    // The rest of the file is a hole.
                    break;
                }
                return Err(error);
            }
            // SAFETY: the same open descriptor and a valid extent offset.
            let hole = unsafe { libc::lseek(source.as_raw_fd(), data, SEEK_HOLE) };
            let hole = if hole < 0 {
                let error = std::io::Error::last_os_error();
                if error.raw_os_error() == Some(libc::ENXIO) {
                    // macOS reports no hole after the last data extent. The
                    // extent runs to the end of the file.
                    libc::off_t::try_from(size).map_err(|_| too_large())?
                } else {
                    return Err(error);
                }
            } else {
                hole
            };
            let data = u64::try_from(data).map_err(|_| too_large())?;
            let hole = u64::try_from(hole).map_err(|_| too_large())?;
            if hole <= data {
                // A file system that reports no progress would loop for ever.
                break;
            }
            let length = hole - data;
            source.seek(SeekFrom::Start(data))?;
            target.seek(SeekFrom::Start(data))?;
            let copied = std::io::copy(&mut (&mut source).take(length), &mut target)?;
            if copied != length {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "the source ended before the extent did",
                ));
            }
            offset = hole;
        }
        target.flush()?;
        Ok(())
    }
    // Another target cannot report extents. The caller copies every byte.
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = (source, target);
        Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
    }
}

/// The sparse copy, for the integration test of the snapshot path.
///
/// The test needs the path that a file system without reflink uses. The
/// function stays out of the public documentation.
///
/// # Errors
/// The operating system error of the sparse copy.
#[cfg(feature = "testing")]
#[doc(hidden)]
pub fn sparse_copy_for_test(from: &Path, to: &Path) -> std::io::Result<()> {
    sparse_copy(from, to)
}

/// Tries a copy-on-write clone of one file. It returns `false` when the file
/// system or the operating system has no clone call, so the caller copies.
fn reflink(from: &Path, to: &Path) -> bool {
    #[cfg(target_os = "linux")]
    {
        use std::os::fd::AsRawFd as _;

        // C libraries use different types for the request in `linux/fs.h`.
        #[cfg(target_env = "musl")]
        type IoctlRequest = libc::c_int;
        #[cfg(not(target_env = "musl"))]
        type IoctlRequest = libc::c_ulong;
        const FICLONE: IoctlRequest = 0x4004_9409;
        let Ok(source) = File::open(from) else {
            return false;
        };
        let Ok(target) = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(to)
        else {
            return false;
        };
        // SAFETY: both descriptors are open, and FICLONE takes the source
        // descriptor as its argument.
        unsafe { libc::ioctl(target.as_raw_fd(), FICLONE, source.as_raw_fd()) == 0 }
    }
    #[cfg(target_os = "macos")]
    {
        use std::ffi::CString;

        let (Ok(source), Ok(target)) = (
            CString::new(from.as_os_str().as_encoded_bytes()),
            CString::new(to.as_os_str().as_encoded_bytes()),
        ) else {
            return false;
        };
        // SAFETY: both strings are valid and live for the call; `clonefile`
        // reads them only during the call.
        unsafe { libc::clonefile(source.as_ptr(), target.as_ptr(), 0) == 0 }
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = (from, to);
        false
    }
}

/// The real side effects of the native control plane.
///
/// Only a boundary builds this bundle. A library call reads it with
/// [`SandboxHost::from_ctx`].
impl SandboxHost {
    /// The real processes, file system, connector and configuration.
    ///
    /// The process spawner starts one dedicated thread that outlives every
    /// child. The child of that thread dies with the host process, because
    /// `PR_SET_PDEATHSIG` follows the thread that started it.
    #[cfg(unix)]
    #[must_use]
    pub fn native(config: HostConfig) -> Self {
        Self {
            processes: Arc::new(NativeProcessSpawner::new()),
            fs: Arc::new(NativeFs::new()),
            connector: Arc::new(NativeConnector),
            config: Arc::new(config),
        }
    }

    /// The real file system, connector and configuration.
    ///
    /// A non-Unix host has no process spawner. The CLI builds this bundle on
    /// Windows to check its configuration; it cannot start a sandbox there.
    #[cfg(not(unix))]
    #[must_use]
    pub fn native(config: HostConfig) -> Self {
        Self {
            fs: Arc::new(NativeFs::new()),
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
/// WHAT: [`ProcessSpawner::spawn`] sends the spec to that thread and waits for
/// its answer on a channel. The spawn is a short call, so a blocking wait here
/// is a boundary operation, not executor work.
///
/// HOW: `Command::env_clear()`, then the spec environment; standard input from
/// `/dev/null`; standard output and standard error to the two files, in append
/// mode.
#[cfg(unix)]
pub struct NativeProcessSpawner {
    requests: mpsc::Sender<SpawnRequest>,
}

#[cfg(unix)]
struct SpawnRequest {
    spec: ProcessSpec,
    reply: mpsc::Sender<SandboxResult<NativeChild>>,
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
        std::thread::Builder::new()
            .name("ewe-sandbox-spawn".to_string())
            .spawn(move || {
                while let Ok(request) = incoming.recv() {
                    let result = spawn_process(request.spec);
                    let _ = request.reply.send(result);
                }
            })
            .expect("the sandbox spawner thread starts");
        Self { requests }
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
    fn spawn(&self, spec: ProcessSpec) -> SandboxResult<Box<dyn ChildProcess>> {
        let (reply, answer) = mpsc::channel();
        self.requests
            .send(SpawnRequest { spec, reply })
            .map_err(|_| SandboxError::Io {
                op: "spawn process".to_string(),
                message: "the spawner thread ended".to_string(),
            })?;
        let child = answer.recv().map_err(|_| SandboxError::Io {
            op: "spawn process".to_string(),
            message: "the spawner thread gave no answer".to_string(),
        })??;
        Ok(Box::new(child))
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
fn spawn_process(mut spec: ProcessSpec) -> SandboxResult<NativeChild> {
    let stdout = open_append(&spec.stdout)?;
    let stderr = open_append(&spec.stderr)?;
    let extra_fds = std::mem::take(&mut spec.extra_fds);
    let mut command = std::process::Command::new(&spec.program);
    command
        .args(&spec.args)
        .env_clear()
        .envs(spec.env.iter().map(|(key, value)| (key, value)))
        .current_dir(&spec.cwd)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::from(stdout))
        .stderr(std::process::Stdio::from(stderr));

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
fn open_append(path: &Path) -> SandboxResult<File> {
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|error| io_error("open process log", path, &error).into())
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

#[cfg(any(
    feature = "artifacts",
    feature = "firecracker",
    feature = "slave",
    feature = "testing"
))]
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
            SlaveEndpoint::Parent { .. } => {
                // A nested child has no native transport: its calls go to the
                // parent's inner control plane (feature 11).
                return Err(SandboxError::InvalidSpec {
                    field: "endpoint".to_string(),
                    reason: "a nested child is reached through its parent".to_string(),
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
#[cfg(not(any(
    feature = "artifacts",
    feature = "firecracker",
    feature = "slave",
    feature = "testing"
)))]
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
#[cfg(any(
    feature = "artifacts",
    feature = "firecracker",
    feature = "slave",
    feature = "testing"
))]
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
    /// | `cache_dir` | `EWE_SANDBOX_CACHE_DIR`; existing cache; `config/ewe_sandbox/cache` under the home directory |
    /// | `slave_path` | `EWE_SANDBOX_SLAVE`; managed guest; `<exe_dir>/agent_sandbox-<guest_arch>` |
    /// | `firecracker_path` | `EWE_FIRECRACKER`; managed runtime; `firecracker` on `PATH` |
    /// | `krun_runner_path` | `EWE_SANDBOX_KRUN`; `<exe_dir>/agent_sandbox` |
    /// | `libkrun_path` | `EWE_LIBKRUN`; none |
    /// | `driver_order` | `EWE_SANDBOX_DRIVERS` (comma list); platform preference |
    #[must_use]
    pub fn discover(fs: &DynFs, env: impl Fn(&str) -> Option<String>, exe_dir: &Path) -> Self {
        let SandboxPaths {
            state: state_dir,
            cache: cache_dir,
            ..
        } = SandboxPaths::discover(fs, &env);
        let arch = GuestArch::host();
        let managed_guest = crate::shared::host::managed_guest(&cache_dir, arch);
        let slave_path = env("EWE_SANDBOX_SLAVE")
            .map(PathBuf::from)
            .or_else(|| existing_program(fs, managed_guest.clone()))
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
        let mkfs_ext4_path = env("EWE_MKFS_EXT4")
            .map(PathBuf::from)
            .or_else(|| find_on_path(fs, &env, "mkfs.ext4"))
            .or_else(|| existing_program(fs, PathBuf::from("/usr/sbin/mkfs.ext4")));
        let driver_order = env("EWE_SANDBOX_DRIVERS")
            .map(|list| parse_driver_order(&list))
            .filter(|order| !order.is_empty())
            .unwrap_or_else(crate::shared::host::default_driver_order);
        Self {
            state_dir,
            cache_dir,
            slave_path: Some(slave_path),
            firecracker_path,
            firecracker_net_path,
            krun_runner_path,
            libkrun_path,
            mkfs_ext4_path,
            driver_order,
            artifact_limits: crate::shared::limits::ArtifactLimits::default(),
            image_limits: crate::shared::limits::ImageLimits::default(),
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
