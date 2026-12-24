//! Open one Android device with an explicitly selected host runtime.

mod discovery;
mod embedded;
mod helper;
mod protocol;

use discovery::ResolvedMode;
pub use discovery::RuntimeDiscovery;

use std::{
    future::Future,
    io,
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Duration,
};

use async_channel::{Receiver, Sender};
use foundation_context::{env::IdSource, Ctx};
use futures_lite::future::race;

/// The runtime used for every operation in this session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostMode {
    /// Launch a separate Java process for the session.
    Helper {
        java: Option<PathBuf>,
        jar: Option<PathBuf>,
    },
    /// Load a Java Virtual Machine (JVM) in this Rust process.
    Embedded {
        jvm: Option<PathBuf>,
        jar: Option<PathBuf>,
    },
}

impl Default for HostMode {
    fn default() -> Self {
        Self::Helper {
            java: None,
            jar: None,
        }
    }
}

impl HostMode {
    /// Select the default helper mode with automatic runtime and JAR discovery.
    #[must_use]
    pub fn helper() -> Self {
        Self::default()
    }

    /// Select helper mode with explicit Java executable and standalone JAR paths.
    #[must_use]
    pub fn helper_with(java: impl Into<PathBuf>, jar: impl Into<PathBuf>) -> Self {
        Self::Helper {
            java: Some(java.into()),
            jar: Some(jar.into()),
        }
    }

    /// Select embedded JVM mode with automatic runtime and JAR discovery.
    #[must_use]
    pub fn embedded() -> Self {
        Self::Embedded {
            jvm: None,
            jar: None,
        }
    }

    /// Select embedded JVM mode with explicit JVM library and standalone JAR paths.
    #[must_use]
    pub fn embedded_with(jvm: impl Into<PathBuf>, jar: impl Into<PathBuf>) -> Self {
        Self::Embedded {
            jvm: Some(jvm.into()),
            jar: Some(jar.into()),
        }
    }
}

/// The device identity that stays fixed throughout the session.
#[derive(Clone, Debug)]
pub enum DeviceSelection {
    /// Route through an Android Debug Bridge (ADB) server and require this serial.
    Server { address: SocketAddr, serial: String },
    /// Contact the device daemon and verify its serial property.
    Direct { address: SocketAddr, serial: String },
}

impl DeviceSelection {
    fn fields(&self) -> (&str, SocketAddr, &str) {
        match self {
            Self::Server { address, serial } => ("server", *address, serial),
            Self::Direct { address, serial } => ("direct", *address, serial),
        }
    }
}

/// Configure the device session. Limits apply to the interface between Rust and Kotlin.
#[derive(Clone, Debug)]
pub struct DeviceConfig {
    mode: HostMode,
    selection: DeviceSelection,
    startup_timeout: Duration,
    socket_timeout: Duration,
    frame_limit: usize,
    queue_capacity: usize,
}

impl DeviceConfig {
    /// Use a 15-second startup wait, 30-second socket timeout and 64 KiB frames.
    /// One request can wait in the queue. ADB sync uses chunks of this order.
    #[must_use]
    pub fn new(mode: HostMode, selection: DeviceSelection) -> Self {
        Self {
            mode,
            selection,
            startup_timeout: Duration::from_secs(15),
            socket_timeout: Duration::from_secs(30),
            frame_limit: 64 * 1024,
            queue_capacity: 1,
        }
    }

    /// Create a session configuration using the default host mode (`HostMode::Helper`).
    #[must_use]
    pub fn with_selection(selection: DeviceSelection) -> Self {
        Self::new(HostMode::default(), selection)
    }

    /// Return the configured host mode.
    #[must_use]
    pub fn mode(&self) -> &HostMode {
        &self.mode
    }

    /// Override the host mode.
    #[must_use]
    pub fn with_mode(mut self, mode: HostMode) -> Self {
        self.mode = mode;
        self
    }

    /// Override the standalone device-host JAR path.
    #[must_use]
    pub fn jar(mut self, path: impl Into<PathBuf>) -> Self {
        let path = Some(path.into());
        match &mut self.mode {
            HostMode::Helper { jar, .. } | HostMode::Embedded { jar, .. } => *jar = path,
        }
        self
    }

    /// Override the Java executable path and select helper mode.
    #[must_use]
    pub fn java(mut self, path: impl Into<PathBuf>) -> Self {
        let path = Some(path.into());
        let jar = match self.mode {
            HostMode::Helper { jar, .. } | HostMode::Embedded { jar, .. } => jar,
        };
        self.mode = HostMode::Helper { java: path, jar };
        self
    }

    /// Override the JVM shared library path and select embedded mode.
    #[must_use]
    pub fn jvm(mut self, path: impl Into<PathBuf>) -> Self {
        let path = Some(path.into());
        let jar = match self.mode {
            HostMode::Helper { jar, .. } | HostMode::Embedded { jar, .. } => jar,
        };
        self.mode = HostMode::Embedded { jvm: path, jar };
        self
    }

    /// Set the time that Rust waits for the runtime to open the device.
    #[must_use]
    pub fn startup_timeout(mut self, timeout: Duration) -> Self {
        self.startup_timeout = timeout;
        self
    }

    /// Set the connection and read deadline for the device connection.
    #[must_use]
    pub fn socket_timeout(mut self, timeout: Duration) -> Self {
        self.socket_timeout = timeout;
        self
    }

    /// Set the maximum request or reply size between the host runtimes.
    #[must_use]
    pub fn frame_limit(mut self, bytes: usize) -> Self {
        self.frame_limit = bytes;
        self
    }

    /// Set the maximum number of queued requests.
    #[must_use]
    pub fn queue_capacity(mut self, requests: usize) -> Self {
        self.queue_capacity = requests;
        self
    }
}

/// A device operation failure.
#[derive(Debug, derive_more::Display, derive_more::Error)]
pub enum DeviceError {
    #[display("The device host could not start: {_0}")]
    Startup(#[error(not(source))] String),
    #[display("The selected device connection failed: {_0}")]
    Connection(#[error(not(source))] String),
    #[display("The device rejected the operation: {_0}")]
    Remote(#[error(not(source))] String),
    #[display("The device host settings are invalid.")]
    InvalidConfig,
    #[display("The device host startup timed out.")]
    StartupTimeout,
    #[display("The device host session is closed.")]
    Closed,
    #[display("The device session already has an active shell.")]
    Busy,
    #[display("The device host operation exceeds the configured limit.")]
    Limit,
    #[display("The device host returned an invalid message.")]
    MalformedReply,
    #[display("The device host pipe failed: {_0}")]
    Io(io::Error),
}

impl From<io::Error> for DeviceError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

struct Call {
    request: Vec<u8>,
    reply: Sender<Result<Vec<u8>, DeviceError>>,
}

#[derive(Clone)]
struct Client {
    sender: Sender<Call>,
    closed: Arc<AtomicBool>,
    limit: usize,
    abandon_shell: Arc<AtomicBool>,
}

impl Client {
    async fn request(&self, operation: u8, fields: &[&str]) -> Result<Vec<u8>, DeviceError> {
        let request = protocol::encode(operation, fields, self.limit)?;
        let (reply, outcome) = async_channel::bounded(1);
        self.sender
            .send(Call { request, reply })
            .await
            .map_err(|_| DeviceError::Closed)?;
        let result = outcome.recv().await.map_err(|_| DeviceError::Closed)?;
        if self.closed.load(Ordering::Acquire) {
            return Err(DeviceError::Closed);
        }
        protocol::response(result?)
    }
}

enum Runtime {
    Helper(helper::Process),
    Embedded(embedded::Runtime),
}

impl Runtime {
    fn close(&self) -> Result<(), DeviceError> {
        match self {
            Self::Helper(process) => process.close(),
            Self::Embedded(runtime) => runtime.close(),
        }
    }
}

struct Owner {
    client: Client,
    runtime: Runtime,
    ids: Arc<dyn IdSource>,
}

impl Owner {
    fn close(&self) -> Result<(), DeviceError> {
        self.client.closed.store(true, Ordering::Release);
        self.client.sender.close();
        self.runtime.close()
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        if let Err(error) = self.close() {
            tracing::error!(%error, "Could not close the Android device session.");
        }
    }
}

/// A device session. Its final owner terminates and reaps the Java helper.
#[derive(Clone)]
pub struct DeviceSession {
    owner: Arc<Owner>,
}

impl DeviceSession {
    /// Open the explicit runtime and verify the selected device.
    ///
    /// # Errors
    /// Returns startup, configuration or selection errors.
    pub async fn open(ctx: &Ctx, config: DeviceConfig) -> Result<Self, DeviceError> {
        let (transport, address, serial) = config.selection.fields();
        let wait = i32::try_from(config.socket_timeout.as_millis())
            .map_err(|_| DeviceError::InvalidConfig)?;
        if serial.is_empty()
            || wait == 0
            || config.queue_capacity == 0
            || config.frame_limit < 64
            || config.frame_limit > i32::MAX as usize
        {
            return Err(DeviceError::InvalidConfig);
        }
        let env = ctx.require_env().map_err(|_| DeviceError::InvalidConfig)?;
        let resolved_mode = RuntimeDiscovery::system().resolve_mode(&config.mode)?;
        let deadline = ctx
            .clock()
            .now()
            .checked_add(config.startup_timeout)
            .ok_or(DeviceError::InvalidConfig)?;
        let (sender, receiver) = async_channel::bounded(config.queue_capacity);
        let closed = Arc::new(AtomicBool::new(false));
        let abandon_shell = Arc::new(AtomicBool::new(false));
        let dropped_shell = abandon_shell.clone();
        let limit = config.frame_limit;
        let runtime = blocking::unblock(move || match resolved_mode {
            ResolvedMode::Helper { java, jar } => {
                let (process, mut pipes) = helper::Process::spawn(&java, &jar, limit)?;
                start_worker(receiver, dropped_shell, move |request| {
                    pipes.exchange(request)
                })?;
                Ok(Runtime::Helper(process))
            }
            ResolvedMode::Embedded { jvm, jar } => {
                let runtime = embedded::Runtime::new(&jvm, &jar, limit)?;
                let worker = runtime.worker();
                start_worker(receiver, dropped_shell, move |request| {
                    worker.exchange(request)
                })?;
                Ok(Runtime::Embedded(runtime))
            }
        });
        let timer = ctx.timer();
        let runtime = race(runtime, async {
            timer.sleep_until(ctx.clone(), deadline).await;
            Err(DeviceError::StartupTimeout)
        })
        .await?;
        let owner = Arc::new(Owner {
            client: Client {
                sender,
                closed,
                limit,
                abandon_shell,
            },
            runtime,
            ids: env.ids(),
        });
        let client = owner.client.clone();
        let host = address.ip().to_string();
        let port = address.port().to_string();
        let timeout = wait.to_string();
        let open = race(
            client.request(protocol::OPEN, &[transport, &host, &port, serial, &timeout]),
            async {
                timer.sleep_until(ctx.clone(), deadline).await;
                Err(DeviceError::StartupTimeout)
            },
        )
        .await;
        if let Err(cause) = open {
            let cleanup = blocking::unblock(move || owner.close()).await;
            if let Err(cleanup) = cleanup {
                return Err(DeviceError::Startup(format!(
                    "{cause}. Cleanup failed: {cleanup}"
                )));
            }
            return Err(match cause {
                DeviceError::Io(error) => DeviceError::Startup(error.to_string()),
                other => other,
            });
        }
        Ok(Self { owner })
    }

    /// Return the child identifier when this session runs in helper mode.
    #[must_use]
    pub fn helper_pid(&self) -> Option<u32> {
        match &self.owner.runtime {
            Runtime::Helper(process) => Some(process.pid()),
            Runtime::Embedded(_) => None,
        }
    }

    /// Close this session for all owners and wait for its resources to close.
    ///
    /// # Errors
    /// Returns device or process cleanup errors.
    pub async fn close(&self) -> Result<(), DeviceError> {
        let owner = self.owner.clone();
        blocking::unblock(move || owner.close()).await
    }

    /// Start a shell that yields separate output chunks and an exit status.
    ///
    /// # Errors
    /// Returns a closed, busy or connection error.
    pub fn shell(
        &self,
        command: impl Into<String>,
    ) -> impl Future<Output = Result<Shell, DeviceError>> + 'static {
        let client = self.owner.client.clone();
        let command = command.into();
        async move {
            client.request(protocol::SHELL, &[&command]).await?;
            Ok(Shell {
                client,
                done: false,
            })
        }
    }

    /// Upload a file through the selected device with a bounded transfer.
    ///
    /// # Errors
    /// Returns file, connection or transfer errors.
    pub async fn upload(&self, local: &Path, remote: &str) -> Result<(), DeviceError> {
        let local = path_field(local)?;
        let staging_id = self.owner.ids.next_id().to_string();
        self.owner
            .client
            .request(protocol::UPLOAD, &[local, remote, &staging_id])
            .await?;
        Ok(())
    }

    /// Read the remote file into a temporary file and replace the host destination on success.
    ///
    /// # Errors
    /// Returns file, connection or transfer errors.
    pub async fn download(&self, remote: &str, local: &Path) -> Result<(), DeviceError> {
        self.file(protocol::DOWNLOAD, local, remote).await
    }

    /// Install an Android application package from a local file.
    ///
    /// # Errors
    /// Returns file, connection or installation errors.
    pub async fn install(&self, apk: &Path) -> Result<(), DeviceError> {
        let file = path_field(apk)?;
        self.owner
            .client
            .request(protocol::INSTALL, &[file])
            .await?;
        Ok(())
    }

    /// Start the named Android application component.
    ///
    /// # Errors
    /// Returns connection or application launch errors.
    pub async fn launch(&self, component: &str) -> Result<(), DeviceError> {
        self.owner
            .client
            .request(protocol::LAUNCH, &[component])
            .await?;
        Ok(())
    }

    async fn file(&self, operation: u8, local: &Path, remote: &str) -> Result<(), DeviceError> {
        let local = path_field(local)?;
        self.owner
            .client
            .request(operation, &[local, remote])
            .await?;
        Ok(())
    }
}

fn path_field(path: &Path) -> Result<&str, DeviceError> {
    path.to_str().ok_or(DeviceError::InvalidConfig)
}

fn start_worker(
    calls: Receiver<Call>,
    abandon_shell: Arc<AtomicBool>,
    mut exchange: impl FnMut(&[u8]) -> Result<Vec<u8>, DeviceError> + Send + 'static,
) -> Result<(), DeviceError> {
    std::thread::Builder::new()
        .name("ewe-android-device".into())
        .spawn(move || {
            while let Ok(call) = calls.recv_blocking() {
                if calls.is_closed() {
                    let _ = call.reply.send_blocking(Err(DeviceError::Closed));
                    continue;
                }
                let cleanup = if abandon_shell.swap(false, Ordering::AcqRel) {
                    exchange(&[protocol::END_SHELL]).map(drop)
                } else {
                    Ok(())
                };
                let result = cleanup.and_then(|()| {
                    if call.request.is_empty() {
                        Ok(Vec::new())
                    } else {
                        exchange(&call.request)
                    }
                });
                let broken = result.is_err();
                let abandoned = call.reply.send_blocking(result).is_err();
                let abandoned_shell = abandoned
                    && matches!(
                        call.request.first().copied(),
                        Some(protocol::SHELL | protocol::NEXT)
                    );
                if broken || (abandoned_shell && exchange(&[protocol::END_SHELL]).is_err()) {
                    calls.close();
                }
            }
        })
        .map_err(|cause| DeviceError::Startup(cause.to_string()))?;
    Ok(())
}

/// The distinct output and status messages from a shell.
#[derive(Debug, PartialEq, Eq)]
pub enum ShellOutput {
    Stdout(Vec<u8>),
    Stderr(Vec<u8>),
    Exit(u8),
}

/// Reads one shell operation without owning the device session.
pub struct Shell {
    client: Client,
    done: bool,
}

impl Shell {
    /// Read the next output chunk or exit status.
    ///
    /// # Errors
    /// Returns a connection error or an invalid shell reply.
    pub async fn next(&mut self) -> Result<Option<ShellOutput>, DeviceError> {
        if self.done {
            return Ok(None);
        }
        let mut bytes = self.client.request(protocol::NEXT, &[]).await?;
        let kind = bytes.first().copied().ok_or(DeviceError::MalformedReply)?;
        bytes.remove(0);
        let result = match kind {
            1 => ShellOutput::Stdout(bytes),
            2 => ShellOutput::Stderr(bytes),
            3 if bytes.len() == 1 => {
                self.done = true;
                ShellOutput::Exit(bytes[0])
            }
            _ => return Err(DeviceError::MalformedReply),
        };
        Ok(Some(result))
    }

    /// Close the active shell while keeping the device session open.
    ///
    /// # Errors
    /// Returns a device session or cleanup error.
    pub async fn close(mut self) -> Result<(), DeviceError> {
        if !self.done {
            self.client.request(protocol::END_SHELL, &[]).await?;
            self.done = true;
        }
        Ok(())
    }
}

impl Drop for Shell {
    fn drop(&mut self) {
        if !self.done {
            self.client.abandon_shell.store(true, Ordering::Release);
            let (reply, _) = async_channel::bounded(1);
            let _ = self.client.sender.try_send(Call {
                request: Vec::new(),
                reply,
            });
        }
    }
}
