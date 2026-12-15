//! Keep one published guest's host-side network alive across operator restarts.

use std::io::{self, Read as _, Write as _};
use std::net::{SocketAddr, TcpListener};
use std::os::fd::{AsRawFd as _, FromRawFd as _, OwnedFd};
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _, OpenOptionsExt as _};
use std::os::unix::net::{UnixDatagram, UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use foundation_compact::Instant;
use foundation_context::Ctx;
use serde::{Deserialize, Serialize};

use crate::native::driver_files::{files, writable_root_lock};
use crate::native::firecracker_network::{
    bind_published, GuestNetworkConfig, NetworkRuntime, FRAME_DESCRIPTOR,
};
use crate::native::host::{native_host_file_system, NativeProcessSpawner};
use crate::native::recovered_process::socket_owner;
use crate::shared::control::SandboxState;
use crate::shared::driver::StoredRecord;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::host::{
    ChildProcess, ProcessExit, ProcessSpawner as _, ProcessSpec, SandboxHost,
};
use crate::shared::ids::SandboxId;
use crate::shared::limits::SandboxLimits;
use crate::shared::spec::{PublishedTcpPort, RootMode};
use crate::shared::BoxFuture;

pub(super) const SOCKET: &str = "n.sock";
pub(super) const IDENTITY: &str = "network-owner.json";
pub(super) const STARTING: &str = "network-start.json";
const FIRST_PRIVATE_FD: i32 = 3;
static STOP: AtomicBool = AtomicBool::new(false);

#[derive(Serialize, Deserialize)]
pub(super) struct Launch {
    pub(super) id: SandboxId,
    pub(super) config: GuestNetworkConfig,
    pub(super) program: PathBuf,
    pub(super) args: Vec<String>,
    pub(super) writable_root: Option<PathBuf>,
    pub(super) limits: SandboxLimits,
}

#[derive(Serialize, Deserialize)]
struct Bootstrap {
    launch: Launch,
    listeners: Vec<i32>,
}

#[derive(Serialize, Deserialize)]
struct Identity {
    id: SandboxId,
    helper: u32,
    device: u64,
    inode: u64,
    monitor: u32,
    namespace: u32,
    published: Vec<PublishedTcpPort>,
    writable: bool,
    dns_proxy: Option<std::net::IpAddr>,
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn network_error(error: impl std::fmt::Display) -> SandboxError {
    SandboxError::Io {
        op: "supervise the published Firecracker guest".into(),
        message: error.to_string(),
    }
}

pub(super) async fn create_run_dir(path: PathBuf) -> SandboxResult<()> {
    let (send, receive) = futures::channel::oneshot::channel();
    foundation_core::valtron::run_background_job(move || {
        let result = std::fs::DirBuilder::new().mode(0o700).create(&path);
        if let Err(Ok(())) = send.send(result) {
            if let Err(error) = std::fs::remove_dir(&path) {
                tracing::warn!(%error, path = %path.display(), "cannot remove the cancelled Firecracker run directory");
            }
        }
    })
    .map_err(network_error)?;
    receive
        .await
        .map_err(network_error)?
        .map_err(|error| network_error(error).into())
}

pub(super) struct BootstrapChannel(UnixStream);

pub(super) struct Start {
    pub(super) channel: BootstrapChannel,
    pub(super) spec: ProcessSpec,
    pub(super) body: Vec<u8>,
}

pub(super) fn prepare(
    ctx: &Ctx,
    launch: Launch,
    program: PathBuf,
    cwd: PathBuf,
    stdout: PathBuf,
    stderr: PathBuf,
    startup_budget: Duration,
) -> SandboxResult<Start> {
    let listeners = bind_published(&launch.config, ctx)?;
    let maximum = launch
        .limits
        .max_message_bytes
        .min(SandboxLimits::default().max_message_bytes);
    let result = (|| {
        let (channel, child) = UnixStream::pair()?;
        let descriptor = child.as_raw_fd();
        let mut extra_fds = vec![(descriptor, child.into())];
        let mut descriptors = Vec::with_capacity(listeners.len());
        for (listener, _) in listeners {
            // Keep the descriptor number to avoid overwriting an exec or log descriptor.
            let descriptor: OwnedFd = listener.into();
            let number = descriptor.as_raw_fd();
            descriptors.push(number);
            extra_fds.push((number, descriptor));
        }
        let body = serde_json::to_vec(&Bootstrap {
            launch,
            listeners: descriptors,
        })?;
        if body.len() > maximum {
            return Err(invalid(
                "the published guest launch exceeds its message limit",
            ));
        }
        Ok(Start {
            channel: BootstrapChannel(channel),
            body,
            spec: ProcessSpec {
                program,
                args: vec![
                    "fc_publish".into(),
                    descriptor.to_string(),
                    u64::try_from(startup_budget.as_millis())
                        .unwrap_or(u64::MAX)
                        .to_string(),
                ],
                env: Vec::new(),
                cwd,
                stdout,
                stderr,
                kill_with_parent: false,
                extra_fds,
            },
        })
    })();
    result.map_err(|error| network_error(error).into())
}

pub(super) async fn wait_for_start(
    channel: BootstrapChannel,
    body: Vec<u8>,
    budget: Duration,
) -> SandboxResult<BootstrapChannel> {
    exchange(channel.0, budget, move |channel| {
        let len = u32::try_from(body.len()).map_err(io::Error::other)?;
        channel.write_all(&len.to_ne_bytes())?;
        channel.write_all(&body)
    })
    .await
    .map(BootstrapChannel)
}

pub(super) async fn commit(
    ctx: &Ctx,
    root: &Path,
    channel: BootstrapChannel,
    budget: Duration,
) -> SandboxResult<()> {
    match exchange(channel.0, budget, |channel| channel.write_all(&[1])).await {
        Ok(_) => Ok(()),
        Err(error) => {
            // The helper commits before it sends the acknowledgement.
            let fs = files(ctx)?;
            if fs.stat_path_async(root.join(IDENTITY)).await.is_ok() {
                Ok(())
            } else {
                Err(error)
            }
        }
    }
}

async fn exchange(
    mut channel: UnixStream,
    budget: Duration,
    send_request: impl FnOnce(&mut UnixStream) -> io::Result<()> + Send + 'static,
) -> SandboxResult<UnixStream> {
    let (send, receive) = futures::channel::oneshot::channel();
    foundation_core::valtron::run_background_job(move || {
        let reply = (|| {
            channel.set_write_timeout(Some(budget))?;
            channel.set_read_timeout(Some(budget))?;
            send_request(&mut channel)?;
            let mut ready = [0];
            channel.read_exact(&mut ready)?;
            if ready != [1] {
                return Err(invalid(
                    "the published guest did not acknowledge the request",
                ));
            }
            Ok(channel)
        })();
        let _ = send.send(reply);
    })
    .map_err(network_error)?;
    receive
        .await
        .map_err(network_error)?
        .map_err(|error| network_error(error).into())
}

fn inherited(fd: i32) -> io::Result<OwnedFd> {
    // SAFETY: This changes flags on the descriptor reserved for this role.
    if unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) } < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: The operator gives this role sole ownership of each inherited descriptor.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

fn receive_launch(
    ctx: &Ctx,
    channel: &mut UnixStream,
    startup_budget: Duration,
) -> io::Result<Bootstrap> {
    // The operator passes its remaining startup budget before the child reads the config.
    let deadline = ctx
        .clock()
        .now()
        .checked_add(startup_budget)
        .ok_or_else(|| invalid("the published guest launch deadline does not fit"))?;
    let limits = SandboxLimits::default();
    let mut len = [0; 4];
    read_before(ctx, channel, &mut len, deadline)?;
    let len = u32::from_ne_bytes(len) as usize;
    if len > limits.max_message_bytes {
        return Err(invalid(
            "the published guest launch exceeds its message limit",
        ));
    }
    let mut body = vec![0; len];
    read_before(ctx, channel, &mut body, deadline)?;
    channel.set_read_timeout(None)?;
    Ok(serde_json::from_slice(&body)?)
}

fn read_before(
    ctx: &Ctx,
    channel: &mut UnixStream,
    mut bytes: &mut [u8],
    deadline: Instant,
) -> io::Result<()> {
    while !bytes.is_empty() {
        let budget = deadline.saturating_duration_since(ctx.clock().now());
        if budget.is_zero() || STOP.load(Ordering::Relaxed) {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "the published guest launch channel expired",
            ));
        }
        channel.set_read_timeout(Some(budget))?;
        match channel.read(bytes) {
            Ok(0) => {
                return Err(invalid(
                    "the operator closed the published guest launch channel",
                ))
            }
            Ok(read) => bytes = &mut bytes[read..],
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) =>
            {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "the published guest launch channel expired",
                ));
            }
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

fn receive_listeners(
    bootstrap: &Bootstrap,
    channel: i32,
) -> io::Result<Vec<(TcpListener, SocketAddr)>> {
    let config = &bootstrap.launch.config;
    let descriptors = &bootstrap.listeners;
    if descriptors.len() != config.published_tcp.len()
        || descriptors
            .iter()
            .any(|fd| *fd < FIRST_PRIVATE_FD || *fd == channel)
        || descriptors
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            != descriptors.len()
    {
        return Err(invalid(
            "the published listener descriptors do not match the launch",
        ));
    }
    config
        .published_tcp
        .iter()
        .zip(descriptors)
        .map(|(port, fd)| {
            let listener = TcpListener::from(inherited(*fd)?);
            if listener.local_addr()? != SocketAddr::V4(port.host) {
                return Err(invalid(
                    "the inherited listener address differs from the published port",
                ));
            }
            Ok((
                listener,
                SocketAddr::new(config.guest_ip.into(), port.guest_port),
            ))
        })
        .collect()
}

extern "C" fn stop(_: libc::c_int) {
    STOP.store(true, Ordering::Relaxed);
}

fn install_shutdown() -> io::Result<()> {
    // SAFETY: Zero is a valid starting state before setting the Linux signal action.
    let mut action: libc::sigaction = unsafe { std::mem::zeroed() };
    action.sa_sigaction = stop as *const () as usize;
    // SAFETY: Both calls receive a valid action. This role owns its SIGTERM handler.
    if unsafe {
        libc::sigemptyset(&raw mut action.sa_mask) != 0
            || libc::sigaction(libc::SIGTERM, &raw const action, std::ptr::null_mut()) != 0
            || libc::prctl(libc::PR_SET_CHILD_SUBREAPER, 1, 0, 0, 0) != 0
    } {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub(crate) fn run(descriptor: i32, startup_millis: u64) -> i32 {
    match run_from_operator(descriptor, Duration::from_millis(startup_millis)) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("ewe_sandbox: Firecracker publication: {error}");
            70
        }
    }
}

fn run_from_operator(
    descriptor: i32,
    startup_budget: Duration,
) -> Result<i32, Box<dyn std::error::Error>> {
    if descriptor < FIRST_PRIVATE_FD {
        return Err(invalid("the published guest needs a private launch descriptor").into());
    }
    install_shutdown()?;
    let mut channel = UnixStream::from(inherited(descriptor)?);
    let ctx = Ctx::host();
    let bootstrap = receive_launch(&ctx, &mut channel, startup_budget)?;
    let listeners = receive_listeners(&bootstrap, descriptor)?;
    let env = foundation_core::env::system(&ctx)?;
    ctx.store(native_host_file_system()?);
    supervise(ctx, env, bootstrap.launch, listeners, channel).map_err(Into::into)
}

#[foundation_core::valtron::valtron(ctx = ctx.clone(), env = env)]
async fn supervise(
    ctx: Ctx,
    env: foundation_core::env::Env,
    launch: Launch,
    listeners: Vec<(TcpListener, SocketAddr)>,
    channel: UnixStream,
) -> SandboxResult<i32> {
    let root = std::env::current_dir().map_err(network_error)?;
    let file_system = files(&ctx)?;
    let _lease = if let Some(path) = &launch.writable_root {
        Some(writable_root_lock(&file_system, path).await?)
    } else {
        None
    };
    let identity = UnixListener::bind(root.join(SOCKET)).map_err(network_error)?;
    identity.set_nonblocking(true).map_err(network_error)?;
    let (frames, namespace_frames) = UnixDatagram::pair().map_err(network_error)?;
    let network = NetworkRuntime::start_with_listeners(
        &launch.config,
        frames,
        &ctx,
        Some(root.join("network.log")),
        listeners,
    )?;

    let mut args = vec!["fc_net".into()];
    args.extend(launch.config.helper_args());
    args.push(launch.program.to_string_lossy().into_owned());
    args.extend(launch.args.iter().cloned());
    let spawner = NativeProcessSpawner::new();
    let namespace = spawner
        .spawn(ProcessSpec {
            program: PathBuf::from("/proc/self/exe"),
            args,
            env: Vec::new(),
            cwd: root.clone(),
            stdout: root.join("console.log"),
            stderr: root.join("helper.log"),
            kill_with_parent: true,
            extra_fds: vec![(FRAME_DESCRIPTOR, namespace_frames.into())],
        })
        .await?;

    let result = watch(&ctx, &launch, &root, &identity, channel, namespace.as_ref()).await;
    if namespace.try_wait()?.is_none() {
        if let Err(error) = namespace.signal(libc::SIGKILL) {
            if namespace.try_wait()?.is_none() {
                eprintln!("ewe_sandbox: cannot stop the Firecracker network namespace: {error}");
            }
        }
    }
    // Close the listeners promptly. Keep the writable lease until the guest exits,
    // even if the main operator has already returned a shutdown timeout.
    let network_result = network.shutdown().await;
    let timer = ctx
        .require_env()
        .ok()
        .and_then(|env| env.timer())
        .ok_or(SandboxError::HostNotConfigured)?;
    let exit = namespace.wait().await?;
    while !reaped() {
        timer
            .sleep_until(
                ctx.clone(),
                ctx.clock().now() + launch.limits.start_retry_backoff,
            )
            .await;
    }
    network_result?;
    result?;
    Ok(exit.code.unwrap_or(0))
}

fn reaped() -> bool {
    // SAFETY: The kernel writes no status. Only this helper's children can be collected.
    let result = unsafe { libc::waitpid(-1, std::ptr::null_mut(), libc::WNOHANG) };
    result < 0 && io::Error::last_os_error().raw_os_error() == Some(libc::ECHILD)
}

async fn watch(
    ctx: &Ctx,
    launch: &Launch,
    root: &Path,
    identity: &UnixListener,
    channel: UnixStream,
    namespace: &dyn ChildProcess,
) -> SandboxResult<()> {
    let timer = ctx
        .require_env()
        .ok()
        .and_then(|env| env.timer())
        .ok_or(SandboxError::HostNotConfigured)?;
    let deadline = ctx.clock().now() + launch.limits.boot_timeout;
    channel.set_nonblocking(true).map_err(network_error)?;
    let mut start = Some(channel);
    let mut registered = false;
    while !STOP.load(Ordering::Relaxed) && namespace.try_wait()?.is_none() {
        if let Some(channel) = &mut start {
            if ctx.clock().now() >= deadline {
                return Err(network_error(
                    "the operator did not commit the published guest before its boot deadline",
                )
                .into());
            }
            if read_commit(channel).map_err(network_error)? {
                if !registered {
                    return Err(
                        network_error("the operator committed before Firecracker started").into(),
                    );
                }
                commit_identity(root, channel).map_err(network_error)?;
                start = None;
            } else if !registered {
                if let Some(monitor) = socket_owner(&root.join("fc.sock"))? {
                    if process_parent(monitor).map_err(network_error)? != namespace.pid() {
                        return Err(network_error(
                            "the API socket is outside the guest process tree",
                        )
                        .into());
                    }
                    register(launch, root, namespace.pid(), monitor).map_err(network_error)?;
                    channel.write_all(&[1]).map_err(network_error)?;
                    registered = true;
                }
            }
        }
        // Drain the identity socket so a replacement can read peer credentials.
        match identity.accept() {
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
            Err(error) => return Err(network_error(error).into()),
        }
        timer
            .sleep_until(ctx.clone(), ctx.clock().now() + launch.config.poll_interval)
            .await;
    }
    Ok(())
}

/// Publish the verified identity before acknowledging the creator.
///
/// # Errors
/// The starting identity cannot move to its committed path.
pub fn commit_identity(root: &Path, channel: &mut UnixStream) -> io::Result<()> {
    std::fs::rename(root.join(STARTING), root.join(IDENTITY))?;
    if let Err(error) = channel.write_all(&[1]) {
        eprintln!(
            "ewe_sandbox: published guest committed before the acknowledgement failed: {error}"
        );
    }
    Ok(())
}

fn read_commit(channel: &mut UnixStream) -> io::Result<bool> {
    let mut byte = [0];
    match channel.read(&mut byte) {
        Err(error) if error.kind() == io::ErrorKind::WouldBlock => Ok(false),
        Err(error) => Err(error),
        Ok(1) if byte == [1] => Ok(true),
        Ok(_) => Err(invalid(
            "the operator left before it committed the published guest",
        )),
    }
}

fn process_parent(pid: u32) -> io::Result<u32> {
    // The kernel generates one process-stat record with a bounded command name.
    let stat = std::fs::read(format!("/proc/{pid}/stat"))?;
    let record = stat.rsplit(|byte| *byte == b')').next().unwrap_or_default();
    let parent = record
        .split(u8::is_ascii_whitespace)
        .filter(|field| !field.is_empty())
        .nth(1)
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
        .and_then(|text| text.parse().ok());
    parent.ok_or_else(|| invalid("cannot read the parent process identifier"))
}

fn register(launch: &Launch, root: &Path, namespace: u32, monitor: u32) -> io::Result<()> {
    let metadata = std::fs::symlink_metadata(root.join(SOCKET))?;
    let mut file = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(root.join(STARTING))?;
    serde_json::to_writer(
        &mut file,
        &Identity {
            id: launch.id.clone(),
            helper: std::process::id(),
            device: metadata.dev(),
            inode: metadata.ino(),
            monitor,
            namespace,
            published: launch.config.published_tcp.clone(),
            writable: launch.writable_root.is_some(),
            dns_proxy: (!launch.config.dns.is_empty()).then_some(launch.config.host_ip.into()),
        },
    )?;
    file.sync_all()
}

pub(super) async fn pin_starting_monitor(
    ctx: &Ctx,
    host: &SandboxHost,
    root: &Path,
    id: &SandboxId,
    helper: u32,
    limits: &SandboxLimits,
) -> SandboxResult<Arc<dyn ChildProcess>> {
    let maximum = limits
        .max_message_bytes
        .min(SandboxLimits::default().max_message_bytes);
    let bytes = files(ctx)?
        .read_file_prefix_async(root.join(STARTING), (maximum as u64).saturating_add(1))
        .await
        .map_err(network_error)?;
    if bytes.len() > maximum {
        return Err(network_error("the starting guest identity exceeds its record size").into());
    }
    let saved: Identity = serde_json::from_slice(&bytes).map_err(network_error)?;
    if &saved.id != id || saved.helper != helper {
        return Err(
            network_error("the starting guest identity differs from the launched child").into(),
        );
    }
    let Some(monitor) = host.processes.recover(
        ctx.clone(),
        saved.monitor,
        &[&root.join("fc.sock")],
        limits.start_retry_backoff,
    )?
    else {
        return Err(
            network_error("the Firecracker socket differs from the starting monitor").into(),
        );
    };
    if process_parent(saved.monitor).map_err(network_error)? != saved.namespace
        || process_parent(saved.namespace).map_err(network_error)? != saved.helper
    {
        return Err(
            network_error("the Firecracker monitor is outside the starting process tree").into(),
        );
    }
    Ok(monitor)
}

pub(super) struct RecoveredPublication {
    pub(super) helper: Arc<dyn ChildProcess>,
    pub(super) monitor: Arc<dyn ChildProcess>,
    pub(super) dns_proxy: Option<std::net::IpAddr>,
}

pub(super) async fn recover(
    ctx: &Ctx,
    host: &SandboxHost,
    root: &Path,
    record: &StoredRecord,
) -> SandboxResult<Option<RecoveredPublication>> {
    let fs = files(ctx)?;
    let api = root.join("fc.sock");
    let vsock = root.join("v.sock");
    let socket = root.join(SOCKET);
    let interval = record.spec.limits.start_retry_backoff;
    let Some((saved, committed)) = read_identity(&fs, root, &record.spec.limits).await? else {
        // A legacy or interrupted launch has no identity. Preserve live or uncertain state.
        if socket_owner(&socket)?.is_some()
            || socket_owner(&api)?.is_some()
            || socket_owner(&vsock)?.is_some()
            || recorded_process_is_live(host, &fs, root).await?
        {
            return Err(network_error("the live published guest has no verified identity").into());
        }
        return Ok(None);
    };
    if saved.id != record.id
        || saved.helper == saved.monitor
        || saved.published != record.spec.published_tcp
        || saved.writable != (record.spec.root_mode == RootMode::Writable)
    {
        return Err(
            network_error("the published guest identity differs from the saved launch").into(),
        );
    }
    if !host.processes.is_running(saved.helper)
        && !host.processes.is_running(saved.monitor)
        && !host.processes.is_running(saved.namespace)
        && socket_owner(&socket)?.is_none()
        && socket_owner(&api)?.is_none()
        && socket_owner(&vsock)?.is_none()
    {
        fs.remove_directory_tree_async(root.to_path_buf())
            .await
            .map_err(network_error)?;
        return Ok(None);
    }
    if !committed && record.state == SandboxState::Ready {
        return Err(
            network_error("the published guest did not commit the saved ready record").into(),
        );
    }
    let metadata = std::fs::symlink_metadata(&socket).map_err(network_error)?;
    if metadata.dev() != saved.device || metadata.ino() != saved.inode {
        return Err(network_error("the published guest identity socket has changed").into());
    }
    let Some(helper) = host
        .processes
        .recover(ctx.clone(), saved.helper, &[&socket], interval)?
    else {
        return Err(network_error("the published guest socket belongs to another process").into());
    };
    let mut sockets = vec![api.as_path()];
    if record.state == SandboxState::Ready {
        sockets.push(&vsock);
    }
    let Some(monitor) = host
        .processes
        .recover(ctx.clone(), saved.monitor, &sockets, interval)?
    else {
        return Err(network_error("the Firecracker socket belongs to another process").into());
    };
    if process_parent(saved.monitor).map_err(network_error)? != saved.namespace
        || process_parent(saved.namespace).map_err(network_error)? != saved.helper
        || helper.try_wait()?.is_some()
        || monitor.try_wait()?.is_some()
    {
        return Err(network_error("the published guest processes changed during recovery").into());
    }
    Ok(Some(RecoveredPublication {
        helper: Arc::new(PublishedProcess {
            child: Arc::clone(&helper),
            identity: helper,
            monitor: Some(Arc::clone(&monitor)),
        }),
        monitor,
        dns_proxy: saved.dns_proxy,
    }))
}

async fn read_identity(
    fs: &foundation_nativeapis::native::vfs::NativeFs,
    root: &Path,
    limits: &SandboxLimits,
) -> SandboxResult<Option<(Identity, bool)>> {
    let maximum = limits
        .max_message_bytes
        .min(SandboxLimits::default().max_message_bytes);
    let read_limit = (maximum as u64).saturating_add(1);
    for (file, committed) in [(IDENTITY, true), (STARTING, false)] {
        match fs.read_file_prefix_async(root.join(file), read_limit).await {
            Ok(bytes) => {
                if bytes.len() > maximum {
                    return Err(network_error(
                        "the published guest identity exceeds its record size",
                    )
                    .into());
                }
                let saved = serde_json::from_slice(&bytes).map_err(network_error)?;
                return Ok(Some((saved, committed)));
            }
            Err(error) if missing(error.current_context()) => {}
            Err(error) => return Err(network_error(error).into()),
        }
    }
    Ok(None)
}

fn missing(error: &foundation_nativeapis::shared::vfs::VfsError) -> bool {
    use foundation_nativeapis::shared::vfs::VfsError;
    matches!(error, VfsError::NotFound { .. })
        || matches!(error, VfsError::Io { source } if source.kind() == io::ErrorKind::NotFound)
}

async fn recorded_process_is_live(
    host: &SandboxHost,
    fs: &foundation_nativeapis::native::vfs::NativeFs,
    root: &Path,
) -> SandboxResult<bool> {
    match fs
        .read_file_prefix_async(root.join("pid"), u64::from(u32::MAX.ilog10()) + 2)
        .await
    {
        Ok(bytes) => Ok(std::str::from_utf8(&bytes)
            .ok()
            .and_then(|text| text.parse().ok())
            .is_none_or(|pid| host.processes.is_running(pid))),
        Err(error) if missing(error.current_context()) => Ok(false),
        Err(error) => Err(network_error(error).into()),
    }
}

/// Use the pinned identity for signals and the original child for its exit status.
pub(super) struct PublishedProcess {
    pub(super) child: Arc<dyn ChildProcess>,
    pub(super) identity: Arc<dyn ChildProcess>,
    pub(super) monitor: Option<Arc<dyn ChildProcess>>,
}

impl ChildProcess for PublishedProcess {
    fn pid(&self) -> u32 {
        self.child.pid()
    }

    fn signal(&self, _: i32) -> SandboxResult<()> {
        if self.child.try_wait()?.is_some() {
            return Ok(());
        }
        self.identity.signal(libc::SIGTERM)
    }

    fn try_wait(&self) -> SandboxResult<Option<ProcessExit>> {
        let Some(exit) = self.child.try_wait()? else {
            return Ok(None);
        };
        if let Some(monitor) = &self.monitor {
            if monitor.try_wait()?.is_none() {
                return Ok(None);
            }
        }
        Ok(Some(exit))
    }

    fn wait(&self) -> BoxFuture<'_, SandboxResult<ProcessExit>> {
        Box::pin(async move {
            let exit = self.child.wait().await?;
            if let Some(monitor) = &self.monitor {
                monitor.wait().await?;
            }
            Ok(exit)
        })
    }
}
