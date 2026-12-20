//! Taken from the tiny-http project <https://github.com/tiny-http/tiny-http>/
//! Abstractions of Tcp and Unix socket types

use foundation_context::Ctx;
use foundation_core::io::ioutils::{
    PeekError, PeekableReadStream, ReadTimeoutOperations, SplitReadStream,
};
use foundation_core::url::{InvalidUri, Uri};
#[cfg(unix)]
use std::os::unix::io::AsRawFd;
#[cfg(unix)]
use std::os::unix::net as unix_net;
#[cfg(unix)]
use std::path::PathBuf;
use std::{
    io::{Read, Write},
    net::{Shutdown, TcpListener, TcpStream, ToSocketAddrs},
    ops::{Deref, DerefMut},
    time::Duration,
};

use derive_more::derive::From;

use crate::shared::errors::{DataStreamError, DataStreamResult};

// ---------------------------------------------------------------------------
// TLS type alias with priority resolution: ssl-rustls > ssl-openssl > ssl-native-tls.
// When --all-features enables multiple backends, the primary (rustls) wins.
// The ssl module emits compile_error! if the user manually enables conflicts,
// so this only fires for the blanket --all-features case.
// ---------------------------------------------------------------------------
#[cfg(feature = "ssl-rustls")]
type TlsStream = crate::native::ssl::rustls::RustTlsClientStream;

#[cfg(all(not(feature = "ssl-rustls"), feature = "ssl-openssl"))]
type TlsStream = crate::native::ssl::openssl::SplitOpenSslStream;

#[cfg(all(
    not(feature = "ssl-rustls"),
    not(feature = "ssl-openssl"),
    feature = "ssl-native-tls"
))]
type TlsStream = crate::native::ssl::native_ttls::NativeTlsStream;

#[derive(From, Debug, Clone)]
pub enum SocketAddr {
    Tcp(core::net::SocketAddr),

    #[cfg(unix)]
    Unix(std::os::unix::net::SocketAddr),
}

#[derive(From, Debug)]
pub enum EndpointError {
    ParseUrlFailed(InvalidUri),
}

impl std::error::Error for EndpointError {}

impl core::fmt::Display for EndpointError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

#[derive(Clone, Debug)]
pub enum EndpointConfig {
    NoTimeout(Uri),
    WithTimeout(Uri, Duration),
}

#[allow(unused)]
impl EndpointConfig {
    /// Returns a reference to the URI of the target endpoint.
    #[inline]
    #[must_use]
    pub fn url(&self) -> &Uri {
        match self {
            Self::NoTimeout(inner) | Self::WithTimeout(inner, _) => inner,
        }
    }
}

/// Endpoint represents a target endpoint to be connected
/// to communication.
#[derive(Clone, Debug)]
pub enum Endpoint<I: Clone> {
    WithDefault(EndpointConfig),
    WithIdentity(EndpointConfig, I),
}

#[allow(unused)]
impl Endpoint<()> {
    #[inline]
    #[must_use]
    pub fn with_default(target: Uri) -> Self {
        Self::WithDefault(EndpointConfig::NoTimeout(target))
    }

    #[inline]
    #[must_use]
    pub fn with_timeout(target: Uri, timeout: Duration) -> Self {
        Self::WithDefault(EndpointConfig::WithTimeout(target, timeout))
    }

    /// Create an endpoint from a string.
    ///
    /// # Errors
    /// Returns an error if the URI parsing fails.
    #[inline]
    pub fn with_string<S: Into<String>>(target: S) -> std::result::Result<Self, EndpointError> {
        match Uri::parse(&target.into()) {
            Ok(uri) => Ok(Self::WithDefault(EndpointConfig::NoTimeout(uri))),
            Err(err) => Err(EndpointError::ParseUrlFailed(err)),
        }
    }

    /// Create an endpoint from a string with a timeout.
    ///
    /// # Errors
    /// Returns an error if the URI parsing fails.
    #[inline]
    pub fn with_string_timeout<S: Into<String>>(
        target: S,
        timeout: Duration,
    ) -> std::result::Result<Self, EndpointError> {
        match Uri::parse(&target.into()) {
            Ok(uri) => Ok(Self::WithDefault(EndpointConfig::WithTimeout(uri, timeout))),
            Err(err) => Err(EndpointError::ParseUrlFailed(err)),
        }
    }
}

#[allow(unused)]
impl<T: Clone> Endpoint<T> {
    #[inline]
    pub fn with_identity(target: Uri, identity: T) -> Self {
        Self::WithIdentity(EndpointConfig::NoTimeout(target), identity)
    }

    #[inline]
    pub fn with_identity_timeout(target: Uri, timeout: Duration, identity: T) -> Self {
        Self::WithIdentity(EndpointConfig::WithTimeout(target, timeout), identity)
    }
}

// --- Custom methods / Helper methods

#[allow(unused)]
impl<T: Clone> Endpoint<T> {
    /// Returns a reference to the URI of the target endpoint.
    #[inline]
    #[allow(clippy::match_same_arms)]
    pub fn url(&self) -> &Uri {
        match self {
            Self::WithDefault(inner) => inner.url(),
            Self::WithIdentity(inner, _) => inner.url(),
        }
    }

    #[inline]
    pub fn host(&self) -> String {
        self.get_host_from(self.url())
    }

    #[inline]
    pub fn get_host_from(&self, endpoint_url: &Uri) -> String {
        let mut host = match endpoint_url.host_str() {
            Some(h) => h,
            None => String::from("localhost"),
        };

        let port = endpoint_url.port_or_default();
        host = format!("{host}:{port}");

        host
    }

    #[inline]
    pub fn scheme(&self) -> &str {
        self.url().scheme().as_str()
    }

    #[inline]
    pub fn query(&self) -> Option<String> {
        self.url().query()
    }

    #[inline]
    pub fn path_and_query(&self) -> String {
        self.get_path_with_query_params(self.url())
    }

    #[inline]
    pub fn path(&self) -> &str {
        self.url().path()
    }

    #[inline]
    pub fn get_path_with_query_params(&self, endpoint_url: &Uri) -> String {
        match endpoint_url.query() {
            Some(query) => format!("{}?{}", endpoint_url.path(), query),
            None => endpoint_url.path().to_owned(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct DataStreamAddr(SocketAddr, Option<SocketAddr>);

// --- Constructors

impl DataStreamAddr {
    #[must_use]
    pub fn new(local_addr: SocketAddr, remote_addr: Option<SocketAddr>) -> Self {
        Self(local_addr, remote_addr)
    }
}

// --- Methods

impl DataStreamAddr {
    #[inline]
    #[must_use]
    pub fn peer_addr(&self) -> Option<SocketAddr> {
        self.1.clone()
    }

    #[inline]
    #[must_use]
    pub fn local_addr(&self) -> SocketAddr {
        self.0.clone()
    }
}

/// Unified listener. Either a [`TcpListener`] or [`std::os::unix::net::UnixListener`]
pub enum Listener {
    Tcp(TcpListener),

    #[cfg(unix)]
    Unix(unix_net::UnixListener),
}

impl Listener {
    /// Get the peer address of the listener.
    ///
    /// # Errors
    /// Returns an error if getting the peer address fails.
    pub fn peer_addr(&self) -> std::io::Result<Option<ListenAddr>> {
        Ok(None)
    }

    /// Get the local address of the listener.
    ///
    /// # Errors
    /// Returns an error if getting the local address fails.
    pub fn local_addr(&self) -> std::io::Result<ListenAddr> {
        match self {
            Self::Tcp(l) => l.local_addr().map(ListenAddr::from),
            #[cfg(unix)]
            Self::Unix(l) => l.local_addr().map(ListenAddr::from),
        }
    }

    /// Accept a new connection on the listener.
    ///
    /// # Errors
    /// Returns an error if accepting the connection fails.
    pub fn accept(&self) -> std::io::Result<(Connection, Option<SocketAddr>)> {
        match self {
            Self::Tcp(l) => l
                .accept()
                .map(|(conn, addr)| (Connection::from(conn), Some(SocketAddr::from(addr)))),

            #[cfg(unix)]
            Self::Unix(l) => l
                .accept()
                .map(|(conn, addr)| (Connection::from(conn), Some(SocketAddr::from(addr)))),
        }
    }
}

impl From<TcpListener> for Listener {
    fn from(s: TcpListener) -> Self {
        Self::Tcp(s)
    }
}

#[cfg(unix)]
impl From<unix_net::UnixListener> for Listener {
    fn from(s: unix_net::UnixListener) -> Self {
        Self::Unix(s)
    }
}

/// The trait a completion-mode byte source must satisfy so that
/// [`Connection::Completion`] can delegate through it.
///
/// WHY: `Connection::Completion` cannot hold a concrete type from
/// `foundation_nativeapis` — that crate depends (optionally) on `foundation_db`,
/// which depends on `foundation_netio`, creating a dependency cycle. The trait
/// object breaks the cycle: any crate that owns both netio and nativeapis
/// (today, `foundation_http`) constructs the implementation and hands it in.
///
/// WHAT: `Read + Write + AsRawFd` plus the few extras `Connection` needs
/// beyond those — peer address (captured at accept time), local address
/// (getsockname on the fd), shutdown, and a flag for whether reads cost no
/// syscall.
///
/// HOW: the implementor overrides `peer_addr` and `is_kernel_read` at minimum;
/// `local_addr` and `shutdown` delegate to the fd.
#[cfg(unix)]
pub trait CompletionReadWrite: Read + Write + AsRawFd + std::fmt::Debug + Send + Sync {
    /// The peer address captured at accept time.
    fn peer_addr(&self) -> Option<SocketAddr>;

    /// The local address via getsockname on the fd.
    ///
    /// # Errors
    ///
    /// Returns an I/O error if the address cannot be obtained.
    fn local_addr(&self) -> std::io::Result<Option<SocketAddr>>;

    /// Shutdown the socket.
    ///
    /// # Errors
    ///
    /// Returns an I/O error if the shutdown fails.
    fn shutdown(&self, how: Shutdown) -> std::io::Result<()>;

    /// Whether `read` here costs no syscall. Observational only.
    fn is_kernel_read(&self) -> bool {
        false
    }
}

/// `WireGuard` overlay byte stream (smoltcp userspace TCP/IP, spec-55 F11).
///
/// Same pattern as [`CompletionReadWrite`]: a boxed trait object so
/// `foundation_netio` does not need to depend on `foundation_nativeapis`
/// (which depends on `foundation_db` which depends on us — a cycle).
/// The impl lives in `foundation_wireguard` where `OverlayStream` is available.
///
/// Cloneable via [`clone_box`](Self::clone_box) — the underlying smoltcp socket
/// is an `Arc<Mutex<..>>`, so cloning is a cheap ref-count increment.
/// Callback fired when a non-blocking connection becomes readable or writable.
///
/// Registered via [`Connection::register_read_waker`] /
/// [`Connection::register_write_waker`]; the transport's own driver (e.g. the
/// `WireGuard` `TunnelDriver`) invokes it when the underlying socket's readiness
/// changes. Structurally identical to `foundation_nativeapis::dataplane::WakeFn`,
/// so a wireguard `OverlayReadWrite` impl can pass it straight through to
/// `OverlayStream::set_read_waker`.
pub type ConnWaker = std::sync::Arc<dyn Fn() + Send + Sync>;

/// Read `O_NONBLOCK` from an fd's status flags.
///
/// # Errors
/// The `fcntl(F_GETFL)` error.
#[cfg(unix)]
pub(crate) fn fd_is_nonblocking(fd: std::os::unix::io::RawFd) -> std::io::Result<bool> {
    // SAFETY: F_GETFL only reads the flags of `fd`; an invalid fd yields EBADF.
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
    if flags < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(flags & libc::O_NONBLOCK != 0)
}

pub trait OverlayReadWrite: Read + Write + Send + Sync + std::fmt::Debug {
    /// Duplicate the underlying stream handle (cheap `Arc` clone).
    fn clone_box(&self) -> Box<dyn OverlayReadWrite>;

    /// The local overlay endpoint (`my_ip:port`), captured at connect/accept time.
    ///
    /// WHY: `Connection::stream_addr` (used by `RawStream::from_connection`) needs a
    /// concrete local address; smoltcp has no `getsockname(2)`, so the address is
    /// carried on the stream rather than queried from a kernel socket.
    fn local_addr(&self) -> std::net::SocketAddr;

    /// The remote overlay endpoint (`peer_ip:port`), captured at connect/accept time.
    fn peer_addr(&self) -> std::net::SocketAddr;

    /// Register a one-shot callback fired when the stream becomes readable.
    ///
    /// WHY: overlay reads are non-blocking (`WouldBlock` when empty); a parked
    /// reader task returns `TaskStatus::Depends` and needs the driver to unpark it
    /// when data arrives. The `TunnelDriver` fires this waker on the next poll where
    /// the smoltcp socket `can_recv()`.
    fn set_read_waker(&self, waker: ConnWaker);

    /// Register a one-shot callback fired when the stream becomes writable
    /// (send buffer has spare capacity). Symmetric to [`Self::set_read_waker`] for
    /// write backpressure.
    fn set_write_waker(&self, waker: ConnWaker);

    /// True when the next `read` will not return `WouldBlock`: data is buffered,
    /// or the receive half is closed (EOF).
    ///
    /// A synchronous I/O driver (`conn_io`) probes this to answer "readable now"
    /// without consuming a byte (which a `read` would).
    fn readable(&self) -> bool;

    /// True when the next `write` will not return `WouldBlock`: the send buffer
    /// has spare capacity, or the send half is closed (the write surfaces the
    /// error).
    ///
    /// The write-side twin of [`Self::readable`]: probe "writable now" without
    /// enqueuing anything.
    fn writable(&self) -> bool;

    /// Whether an HTTP connection over this stream may be returned to the pool
    /// for reuse.
    ///
    /// WHY: A `WireGuard` overlay socket is a long-lived multiplexed tunnel — safe
    /// to keep-alive and pool. An SSH `docker system dial-stdio` channel, by
    /// contrast, is a one-shot bridge to the remote socket; the daemon may close
    /// it after a response, so a pooled handle could be handed to a later request
    /// dead. Overriding this to `false` marks the connection non-poolable.
    ///
    /// Defaults to `true` (poolable) — the `WireGuard` overlay relies on that.
    fn should_pool(&self) -> bool {
        true
    }
}

/// The TLS state a synchronous I/O driver needs to pick the wire direction.
///
/// Feature 06: a plaintext read can stall on a pending TLS write, and a
/// plaintext write can stall waiting for the peer's handshake reply. The driver
/// asks this trait which way the socket must turn, instead of polling the
/// socket in the direction the application asked for.
#[cfg(unix)]
pub trait TlsInterest: Send + Sync + std::fmt::Debug {
    /// The wire direction `interest` actually needs.
    fn corrected(
        &self,
        interest: crate::native::readiness::IoInterest,
    ) -> crate::native::readiness::IoInterest;

    /// The underlying kernel fd the TLS session wraps.
    fn fd(&self) -> std::os::unix::io::RawFd;
}

/// How a synchronous I/O driver (`conn_io`) waits for readiness on one
/// connection, without a valtron task to park. Feature 06.
///
/// This is a purpose-built type, not an overload of `EventReadiness`: the
/// synchronous driver must *block* its thread, while `EventReadiness::is_ready`
/// answers "ready now" without blocking.
#[cfg(unix)]
pub enum ConnReadiness {
    /// A kernel-fd transport: poll `fd`, with the TLS-corrected direction from
    /// `tls` when it is `Some`.
    Fd(
        std::os::unix::io::RawFd,
        Option<std::sync::Arc<dyn TlsInterest>>,
    ),
    /// The `WireGuard` overlay: no pollable fd. Probe with
    /// [`ConnReadiness::ready_now`] and register a [`ConnWaker`].
    Overlay(Box<dyn OverlayReadWrite>),
    /// A TLS session on the `WireGuard` overlay. Use the TLS direction when
    /// registering the overlay wake callback.
    TlsOverlay(Box<dyn OverlayReadWrite>, std::sync::Arc<dyn TlsInterest>),
}

#[cfg(unix)]
impl ConnReadiness {
    /// The kernel fd and the (TLS-corrected) direction to poll for `interest`,
    /// or `None` for a transport with no pollable fd.
    #[must_use]
    pub fn poll_fd(
        &self,
        interest: crate::native::readiness::IoInterest,
    ) -> Option<(
        std::os::unix::io::RawFd,
        crate::native::readiness::IoInterest,
    )> {
        match self {
            Self::Fd(fd, tls) => {
                let corrected = tls.as_ref().map_or(interest, |t| t.corrected(interest));
                Some((*fd, corrected))
            }
            Self::Overlay(_) | Self::TlsOverlay(..) => None,
        }
    }

    /// Non-blocking "ready now" probe in `interest`'s direction. TLS-corrected
    /// for kernel-fd transports; the overlay probes its smoltcp socket.
    ///
    /// # Errors
    /// The `poll(2)` error, other than `EINTR` (which reports "not ready").
    pub fn ready_now(
        &self,
        interest: crate::native::readiness::IoInterest,
    ) -> std::io::Result<bool> {
        match self {
            Self::Fd(fd, tls) => {
                let corrected = tls.as_ref().map_or(interest, |t| t.corrected(interest));
                crate::native::readiness::SocketReadiness::new(*fd, corrected).poll_now()
            }
            Self::Overlay(o) => Ok(overlay_ready(o.as_ref(), interest)),
            Self::TlsOverlay(o, tls) => Ok(overlay_ready(o.as_ref(), tls.corrected(interest))),
        }
    }

    /// Register a one-shot [`ConnWaker`] for `interest`. Returns `true` when the
    /// transport supports wake registration (the overlay); kernel-fd transports
    /// are polled, so they return `false`.
    pub fn register_waker(
        &self,
        interest: crate::native::readiness::IoInterest,
        waker: ConnWaker,
    ) -> bool {
        match self {
            Self::Overlay(o) => {
                register_overlay_waker(o.as_ref(), interest, waker);
                true
            }
            Self::TlsOverlay(o, tls) => {
                register_overlay_waker(o.as_ref(), tls.corrected(interest), waker);
                true
            }
            Self::Fd(..) => false,
        }
    }

    /// Wait for the socket on a synchronous network worker.
    #[cfg(feature = "ssl-rustls")]
    pub(crate) fn wait_blocking(
        &self,
        interest: crate::native::readiness::IoInterest,
        deadline: Option<std::time::Instant>,
        ctx: &foundation_context::Ctx,
    ) -> std::io::Result<bool> {
        if let Some((fd, corrected)) = self.poll_fd(interest) {
            return crate::native::readiness::SocketReadiness::new(fd, corrected)
                .wait_blocking(deadline, ctx);
        }
        let thread = std::thread::current();
        let wake: ConnWaker = std::sync::Arc::new(move || thread.unpark());
        loop {
            self.register_waker(interest, wake.clone());
            if self.ready_now(interest)? {
                return Ok(true);
            }
            match deadline {
                Some(deadline) => {
                    let remaining = deadline.saturating_duration_since(ctx.clock().now());
                    if remaining.is_zero() {
                        return Ok(false);
                    }
                    std::thread::park_timeout(remaining);
                }
                None => std::thread::park(),
            }
        }
    }
}

#[cfg(unix)]
fn overlay_ready(o: &dyn OverlayReadWrite, interest: crate::native::readiness::IoInterest) -> bool {
    use crate::native::readiness::IoInterest;
    match interest {
        IoInterest::Readable => o.readable(),
        IoInterest::Writable => o.writable(),
    }
}

#[cfg(unix)]
fn register_overlay_waker(
    o: &dyn OverlayReadWrite,
    interest: crate::native::readiness::IoInterest,
    wake: ConnWaker,
) {
    use crate::native::readiness::IoInterest;
    match interest {
        IoInterest::Readable => o.set_read_waker(wake),
        IoInterest::Writable => o.set_write_waker(wake),
    }
}

/// Trait name stays as-is. `TcpListener` blanket impl wraps the OS `accept`
/// behind `&mut self`. `OverlayAcceptor` (in wireguard) wraps smoltcp.
pub trait Acceptor: Send + Sync + 'static {
    /// Accept one connection from the listener.
    ///
    /// This is a blocking boundary, not a valtron-worker operation: the HTTP
    /// server runs it on its dedicated accept thread, with the listener set
    /// non-blocking, so a missing connection returns `WouldBlock` instead of
    /// parking a task worker (issue #279 explains why this call stays sync).
    ///
    /// # Errors
    ///
    /// Returns an I/O error if the accept fails.
    fn accept_connection(&self) -> std::io::Result<(Connection, std::net::SocketAddr)>;

    /// Switch the acceptor's blocking mode.
    ///
    /// # Errors
    ///
    /// Returns an I/O error if the operation fails.
    fn set_nonblocking(&self, nonblocking: bool) -> std::io::Result<()>;

    /// The listener's local address.
    ///
    /// # Errors
    ///
    /// Returns an I/O error if the address cannot be obtained.
    fn local_addr(&self) -> std::io::Result<std::net::SocketAddr>;

    /// The underlying file descriptor, when the transport has one. Unix TCP
    /// listeners return their fd so the accept loop can park on readiness
    /// (Feature 05); acceptors without an fd (an overlay) return `None`.
    #[cfg(unix)]
    fn raw_fd(&self) -> Option<std::os::fd::RawFd> {
        None
    }
}

/// Opens a `Connection` for a given host:port (spec-55, F11).
///
/// WHY: `HttpConnectionPool` hardcodes DNS + `TcpStream::connect()`. This trait
/// lets different transports plug in — kernel TCP, `WireGuard` overlay, Unix
/// sockets — without changing the HTTP stack.
///
/// WHAT: `connect(host, port, timeout)` returns an established `Connection`.
/// Seat it here in `native::connection` (not in `http`) so it is available
/// without the `multi` feature — it only needs `Connection` and `io::Result`,
/// both of which live in modules reachable without `multi`.
///
/// Implementors: `OverlayConnector` in `foundation_wireguard`.
pub trait Connector: Send + Sync + 'static {
    /// Open a connection to `host:port` with an optional timeout.
    ///
    /// # Errors
    ///
    /// Returns an I/O error if the connection cannot be established.
    fn connect(
        &self,
        host: &str,
        port: u16,
        timeout: Option<Duration>,
    ) -> std::io::Result<Connection>;
}

/// Blanket impl — `TcpListener::accept(&self)` maps to `Acceptor`.
impl Acceptor for std::net::TcpListener {
    fn accept_connection(&self) -> std::io::Result<(Connection, std::net::SocketAddr)> {
        let (tcp, addr): (std::net::TcpStream, std::net::SocketAddr) =
            std::net::TcpListener::accept(self)?;
        Ok((Connection::Tcp(tcp), addr))
    }

    fn set_nonblocking(&self, nonblocking: bool) -> std::io::Result<()> {
        std::net::TcpListener::set_nonblocking(self, nonblocking)
    }

    fn local_addr(&self) -> std::io::Result<std::net::SocketAddr> {
        std::net::TcpListener::local_addr(self)
    }

    #[cfg(unix)]
    fn raw_fd(&self) -> Option<std::os::fd::RawFd> {
        use std::os::fd::AsRawFd;
        Some(self.as_raw_fd())
    }
}

/// A Unix socket has no Internet address. Use an unspecified address for accounting.
#[cfg(unix)]
impl Acceptor for std::os::unix::net::UnixListener {
    fn accept_connection(&self) -> std::io::Result<(Connection, std::net::SocketAddr)> {
        let (stream, _) = self.accept()?;
        Ok((
            Connection::Unix(stream),
            std::net::SocketAddr::from(([0, 0, 0, 0], 0)),
        ))
    }

    fn set_nonblocking(&self, nonblocking: bool) -> std::io::Result<()> {
        Self::set_nonblocking(self, nonblocking)
    }

    fn local_addr(&self) -> std::io::Result<std::net::SocketAddr> {
        Err(std::io::Error::new(
            std::io::ErrorKind::AddrNotAvailable,
            "a Unix listener has no Internet address",
        ))
    }

    fn raw_fd(&self) -> Option<std::os::fd::RawFd> {
        use std::os::fd::AsRawFd as _;
        Some(self.as_raw_fd())
    }
}

/// An honest asymmetric split into a read half and a write half.
///
/// WHY: `SplitReadStream::split_connection` is a `try_clone` in disguise — it
/// duplicates the fd and hands back a second full-duplex handle, leaving "who
/// reads?" to convention. That is unsound for a completion socket (the inbox
/// is keyed by one `Token`) and was never what any caller wanted: H1's pump
/// writes on one half and reads on the other.
///
/// WHAT: the read half keeps the reactor registration and therefore the inbox.
/// The write half `dup(2)`s the fd and writes with `write(2)`.
///
/// # Errors
/// `Unsupported` if the underlying stream cannot be split.
pub trait ReadWriteStream: Sized {
    /// The read half — keeps the reactor registration.
    type ReadHalf: Read;
    /// The write half — a `dup(2)`d fd that only writes.
    type WriteHalf: Write;

    /// Split into independent read and write halves.
    ///
    /// # Errors
    /// `Unsupported` if the underlying stream cannot be split (e.g. a
    /// completion socket whose inbox is keyed by one Token).
    fn split_read_write(self) -> std::io::Result<(Self::ReadHalf, Self::WriteHalf)>;
}

/// [`Connection`] is a unified connection. Either
/// a [`TcpStream`], [`std::os::unix::net::UnixStream`], or a TLS-encrypted stream.
#[derive(Debug)]
pub enum Connection {
    Tcp(TcpStream),
    #[cfg(unix)]
    Unix(unix_net::UnixStream),
    #[cfg(any(
        feature = "ssl-rustls",
        feature = "ssl-openssl",
        feature = "ssl-native-tls"
    ))]
    Tls(TlsStream),

    /// A byte source whose reads come from the `io_uring` completion inbox — the
    /// kernel already performed them (Decision 14 F4 / Feature 48).
    ///
    /// The boxed trait object breaks the dependency cycle that a concrete
    /// `CompletionSocket` from `foundation_nativeapis` would create. The
    /// composition root (`foundation_http`) constructs the implementation.
    #[cfg(unix)]
    Completion(Box<dyn CompletionReadWrite>),

    /// `WireGuard` overlay TCP stream — smoltcp userspace netstack (spec-55 F11).
    /// The trait object avoids a `netio → nativeapis → db → netio` cycle.
    /// The impl lives in `foundation_wireguard`.
    Overlay(Box<dyn OverlayReadWrite>),
}

/// A TCP connect that is in flight on a non-blocking socket.
///
/// WHY: a blocking `connect` holds a valtron worker for the whole kernel connect
/// (one round-trip at best, the entire timeout for an unreachable host). The
/// request task must instead create the socket non-blocking, start `connect(2)`,
/// park on write readiness, and read `SO_ERROR` when the socket turns writable
/// (feature 04).
///
/// WHAT: [`PendingConnect::start`] creates the socket, switches it to
/// non-blocking, and starts the connect. The task parks on write readiness of
/// [`PendingConnect::as_raw_fd`]. [`PendingConnect::check`] reads `SO_ERROR` and
/// either returns the connected `TcpStream` (still non-blocking) or the connect
/// error.
///
/// HOW: `socket2` owns the raw fd and hides the address-family and `SO_ERROR`
/// details. `take_error` reads `SO_ERROR`; a `None` means connected, a `Some`
/// means the connect failed with that error.
#[cfg(unix)]
pub struct PendingConnect {
    socket: socket2::Socket,
}

#[cfg(unix)]
impl PendingConnect {
    /// Create a non-blocking socket and start connecting to `addr`.
    ///
    /// `Ok(())` from `connect` means the connect finished at once (a loopback
    /// peer). `EINPROGRESS`/`WouldBlock` means it is still in flight and the
    /// caller must wait for write readiness. Any other error (for example
    /// `ECONNREFUSED` to a closed local port) is returned at once.
    ///
    /// # Errors
    /// The socket could not be created, or the connect failed immediately.
    pub fn start(addr: core::net::SocketAddr) -> std::io::Result<Self> {
        let socket = socket2::Socket::new(
            socket2::Domain::for_address(addr),
            socket2::Type::STREAM,
            Some(socket2::Protocol::TCP),
        )?;
        socket.set_nonblocking(true)?;

        match socket.connect(&addr.into()) {
            Ok(()) => {}
            Err(err)
                if err.raw_os_error() == Some(libc::EINPROGRESS)
                    || err.kind() == std::io::ErrorKind::WouldBlock =>
            {
                // In flight: the caller parks on write readiness.
            }
            Err(err) => return Err(err),
        }

        Ok(Self { socket })
    }

    /// The raw fd to watch for write readiness.
    #[must_use]
    pub fn as_raw_fd(&self) -> std::os::unix::io::RawFd {
        std::os::unix::io::AsRawFd::as_raw_fd(&self.socket)
    }

    /// Finish the connect by reading `SO_ERROR`.
    ///
    /// Call this only after the fd reports writable. `Ok` carries the connected
    /// `TcpStream`, still in non-blocking mode. `Err` carries the connect error
    /// (for example `ECONNREFUSED`, `ETIMEDOUT`).
    ///
    /// # Errors
    /// The connect failed, or `SO_ERROR` could not be read.
    pub fn check(self) -> std::io::Result<std::net::TcpStream> {
        if let Some(err) = self.socket.take_error()? {
            return Err(err);
        }
        // SAFETY: `socket` owns a live, connected fd; ownership moves to the
        // `TcpStream`, which keeps the non-blocking mode socket2 set.
        Ok(self.socket.into())
    }
}

/// Start a non-blocking TCP connect and settle it from readiness, leaving the
/// stream non-blocking.
///
/// WHY: the synchronous constructors in this module must not hand a valtron
/// worker to a blocking `connect(2)` (issue #277). They create the socket
/// non-blocking, wait for write readiness and read `SO_ERROR`, the same state
/// machine a parked task uses with [`PendingConnect`] and
/// [`SocketReadiness`](crate::native::readiness::SocketReadiness).
///
/// A sync caller that needs a blocking stream switches it back with
/// `set_nonblocking(false)` after the connect (see [`Connection::without_timeout`]).
///
/// # Errors
/// The socket could not be created, the connect failed, or the timeout expired.
#[cfg(unix)]
pub(crate) fn connect_tcp_nonblocking(
    addr: core::net::SocketAddr,
    timeout: Option<Duration>,
    ctx: &Ctx,
) -> std::io::Result<TcpStream> {
    let deadline = timeout.map(|timeout| ctx.clock().now() + timeout);
    let pending = PendingConnect::start(addr)?;
    let ready = crate::native::readiness::SocketReadiness::new(
        pending.as_raw_fd(),
        crate::native::readiness::IoInterest::Writable,
    )
    .wait_blocking(deadline, ctx)?;
    if !ready {
        return Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "TCP connection timed out",
        ));
    }
    pending.check()
}

/// Connect to a Unix domain socket on a non-blocking socket, leaving the stream
/// non-blocking.
///
/// WHY: a Unix socket connect can wait when the peer's accept backlog is full
/// (issue #279). The connect therefore runs on a non-blocking socket and settles
/// from readiness, like the TCP path.
///
/// # Errors
/// The path is invalid, the connect failed, or the timeout expired.
#[cfg(unix)]
pub(crate) fn connect_unix_nonblocking(
    path: &std::path::Path,
    timeout: Option<Duration>,
    ctx: &Ctx,
) -> std::io::Result<unix_net::UnixStream> {
    let socket = socket2::Socket::new(socket2::Domain::UNIX, socket2::Type::STREAM, None)?;
    socket.set_nonblocking(true)?;
    match socket.connect(&socket2::SockAddr::unix(path)?) {
        Ok(()) => {}
        Err(err)
            if err.raw_os_error() == Some(libc::EINPROGRESS)
                || err.raw_os_error() == Some(libc::EAGAIN)
                || err.kind() == std::io::ErrorKind::WouldBlock => {}
        Err(err) => return Err(err),
    }

    let deadline = timeout.map(|timeout| ctx.clock().now() + timeout);
    let ready = crate::native::readiness::SocketReadiness::new(
        socket.as_raw_fd(),
        crate::native::readiness::IoInterest::Writable,
    )
    .wait_blocking(deadline, ctx)?;
    if !ready {
        return Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "Unix socket connection timed out",
        ));
    }
    if let Some(err) = socket.take_error()? {
        return Err(err);
    }

    // SAFETY: `socket` owns a live, connected fd; ownership moves to the
    // `UnixStream`, which keeps the non-blocking mode set above.
    let fd: std::os::fd::OwnedFd = socket.into();
    Ok(unix_net::UnixStream::from(fd))
}

impl Connection {
    /// Wraps an accepted stream socket of any address family.
    ///
    /// A vsock (`AF_VSOCK`) stream socket is a stream descriptor in the same
    /// way as a Unix domain socket: the server reads and writes it with the
    /// same calls. The caller checked that the descriptor is connected and
    /// close-on-exec.
    #[cfg(unix)]
    #[must_use]
    pub fn from_stream_fd(fd: std::os::fd::OwnedFd) -> Self {
        Self::Unix(unix_net::UnixStream::from(fd))
    }

    /// Create a new TCP connection without a timeout.
    ///
    /// The connect runs on a non-blocking socket and settles from `SO_ERROR`
    /// (issue #277). The returned stream is blocking, as a synchronous caller
    /// expects.
    ///
    /// # Errors
    /// Returns an error if the TCP connection fails.
    pub fn without_timeout(
        addr: core::net::SocketAddr,
        ctx: &Ctx,
    ) -> std::result::Result<Self, Box<dyn std::error::Error + Send + Sync + 'static>> {
        #[cfg(unix)]
        {
            let stream = connect_tcp_nonblocking(addr, None, ctx)?;
            stream.set_nonblocking(false)?;
            Ok(Self::Tcp(stream))
        }
        #[cfg(not(unix))]
        {
            let _ = ctx;
            Ok(Self::Tcp(TcpStream::connect(addr)?))
        }
    }

    /// Create a new TCP connection with a timeout.
    ///
    /// The connect runs on a non-blocking socket and settles from `SO_ERROR`
    /// (issue #277). The returned stream is blocking, as a synchronous caller
    /// expects.
    ///
    /// # Errors
    /// Returns an error if the TCP connection fails or the timeout expires.
    pub fn with_timeout(
        addr: core::net::SocketAddr,
        timeout: Duration,
        ctx: &Ctx,
    ) -> std::result::Result<Self, Box<dyn std::error::Error + Send + Sync + 'static>> {
        #[cfg(unix)]
        {
            let stream = connect_tcp_nonblocking(addr, Some(timeout), ctx)?;
            stream.set_nonblocking(false)?;
            Ok(Self::Tcp(stream))
        }
        #[cfg(not(unix))]
        {
            let _ = ctx;
            Ok(Self::Tcp(TcpStream::connect_timeout(&addr, timeout)?))
        }
    }

    /// Connect to a Unix domain socket.
    ///
    /// WHY: The Docker daemon and `BuildKitd` listen on Unix sockets
    /// (`/var/run/docker.sock`, `/run/buildkit/buildkitd.sock`) — the primary,
    /// unprivileged, TLS-free local transport.
    ///
    /// WHAT: Opens a `UnixStream` to `path`, applies `read_timeout` as the
    /// socket read timeout, and wraps it as `Connection::Unix`.
    ///
    /// HOW: The connect runs on a non-blocking socket and settles from
    /// readiness (issue #279). The returned stream is blocking, as a
    /// synchronous caller expects. The read timeout is configuration, not a
    /// constant (issue #420).
    ///
    /// # Errors
    ///
    /// Returns an error if the socket path does not exist, the connection
    /// fails, or the platform cannot set the read timeout. A failed
    /// `set_read_timeout` is returned, never ignored.
    #[cfg(unix)]
    pub fn connect_unix(
        path: impl AsRef<std::path::Path>,
        read_timeout: Duration,
        ctx: &Ctx,
    ) -> std::result::Result<Self, Box<dyn std::error::Error + Send + Sync + 'static>> {
        let stream = connect_unix_nonblocking(path.as_ref(), None, ctx)?;
        stream.set_nonblocking(false)?;
        // Docker closes the connection after every response — a blocking read
        // on a dead socket hangs forever. A read timeout converts the
        // dead-socket read into a WouldBlock error our buffer layer handles.
        stream.set_read_timeout(Some(read_timeout))?;
        Ok(Self::Unix(stream))
    }

    /// Sends `preamble` and reads one reply line of at most `max_reply` bytes.
    ///
    /// The line must start with `expect` and end with a line feed. End of
    /// stream before the line, a longer line, or a different prefix is an
    /// error. The read uses the connection's read timeout.
    ///
    /// # Errors
    ///
    /// The write or read error, `UnexpectedEof` for a peer that closes before
    /// the line, and `InvalidData` for a long line or a wrong prefix.
    #[cfg(unix)]
    pub fn apply_unix_preamble(
        &mut self,
        preamble: &[u8],
        expect: &[u8],
        max_reply: usize,
    ) -> std::io::Result<()> {
        if max_reply == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "the preamble reply limit is zero",
            ));
        }
        self.write_all(preamble)?;
        self.flush()?;
        let mut line = Vec::with_capacity(max_reply.min(64));
        let mut byte = [0_u8; 1];
        loop {
            match self.read(&mut byte) {
                Ok(0) => {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        "the peer closed the socket before the preamble reply",
                    ));
                }
                Ok(_) => {
                    line.push(byte[0]);
                    if byte[0] == b'\n' {
                        break;
                    }
                    if line.len() >= max_reply {
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            format!("the preamble reply is longer than {max_reply} bytes"),
                        ));
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                Err(error) => return Err(error),
            }
        }
        if !line.starts_with(expect) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "the preamble reply does not start with the expected text",
            ));
        }
        Ok(())
    }

    /// Whether this connection is a Unix-domain socket (never reusable after
    /// a single HTTP exchange — Docker/BuildKitd close after each response).
    #[must_use]
    pub fn is_unix(&self) -> bool {
        #[cfg(unix)]
        {
            matches!(self, Self::Unix(_))
        }
        #[cfg(not(unix))]
        {
            false
        }
    }

    /// Whether this connection is a `WireGuard` overlay stream (smoltcp userspace TCP).
    #[must_use]
    pub fn is_overlay(&self) -> bool {
        matches!(self, Self::Overlay(_))
    }

    /// Whether an HTTP connection over this transport may be returned to the pool.
    ///
    /// WHY: Unix sockets (Docker/BuildKitd) close after every response, so they
    /// are never pooled. A caller-provided `Overlay` stream decides for itself
    /// via [`OverlayReadWrite::should_pool`] — a `WireGuard` tunnel pools, an SSH
    /// `docker system dial-stdio` channel does not. TCP/TLS pool as usual.
    #[must_use]
    pub fn should_pool(&self) -> bool {
        match self {
            #[cfg(unix)]
            Self::Unix(_) => false,
            Self::Overlay(o) => o.should_pool(),
            _ => true,
        }
    }
}

impl ReadTimeoutOperations for Connection {
    fn read_timeout_into(
        &mut self,
        buf: &mut [u8],
        timeout: std::time::Duration,
    ) -> std::result::Result<usize, std::io::Error> {
        let previous_read_timeout = self.read_timeout()?;

        // set new read timeout
        self.set_read_timeout(Some(timeout))?;
        let result = self.read(buf);

        // set back old timeout
        self.set_read_timeout(previous_read_timeout)?;
        result
    }

    fn set_read_timeout_as(
        &mut self,
        timeout: std::time::Duration,
    ) -> std::result::Result<(), std::io::Error> {
        match self {
            Self::Tcp(t) => {
                tracing::debug!(
                    "Tcp::set_read_timeout_as: Received instruction to set read timeout to: {:?}",
                    &timeout,
                );
                timeout_set_after_peer_close(t.set_read_timeout(Some(timeout)))
            }
            #[cfg(unix)]
            Self::Unix(u) => {
                tracing::debug!(
                    "Unix::set_read_timeout_as: Received instruction to set read timeout to: {:?}",
                    &timeout,
                );

                timeout_set_after_peer_close(u.set_read_timeout(Some(timeout)))
            }
            #[cfg(any(
                feature = "ssl-rustls",
                feature = "ssl-openssl",
                feature = "ssl-native-tls"
            ))]
            Self::Tls(tls) => {
                tracing::debug!(
                    "Tls::set_read_timeout_as: Received instruction to set read timeout to: {:?}",
                    &timeout,
                );
                timeout_set_after_peer_close(tls.set_read_timeout(Some(timeout)))
            }
            #[cfg(unix)]
            Self::Completion(_) => {
                // In completion mode the read never blocks — it returns
                // `WouldBlock` and the task parks. Setting a timeout is a
                // documented no-op.
                tracing::debug!(
                    "Completion::set_read_timeout_as: timeouts are a socket-option \
                     concept; completion reads never block — no-op"
                );
                Ok(())
            }
            Self::Overlay(_) => {
                // Overlay reads go through smoltcp — no kernel socket to
                // set SO_RCVTIMEO on. Timeouts are applied at the HTTP layer.
                Ok(())
            }
        }
    }

    fn get_current_read_timeout(
        &self,
    ) -> std::result::Result<Option<std::time::Duration>, std::io::Error> {
        match self {
            Self::Tcp(t) => t.read_timeout(),
            #[cfg(unix)]
            Self::Unix(u) => u.read_timeout(),
            #[cfg(any(
                feature = "ssl-rustls",
                feature = "ssl-openssl",
                feature = "ssl-native-tls"
            ))]
            Self::Tls(tls) => tls.read_timeout(),
            #[cfg(unix)]
            Self::Completion(_) => Ok(None),
            Self::Overlay(_) => Ok(None),
        }
    }
}

impl Connection {
    /// Returns the current read timeout for this connection.
    ///
    /// The result is `Ok(Some(duration))` if a read timeout is set, `Ok(None)` if no timeout
    /// is configured, and `Err` if obtaining the timeout fails.
    ///
    /// # Errors
    ///
    /// This function returns an `std::io::Error` when the underlying platform call to query
    /// the socket timeout fails.
    pub fn read_timeout(&self) -> std::io::Result<Option<std::time::Duration>> {
        match self {
            Self::Tcp(t) => t.read_timeout(),
            #[cfg(unix)]
            Self::Unix(u) => u.read_timeout(),
            #[cfg(any(
                feature = "ssl-rustls",
                feature = "ssl-openssl",
                feature = "ssl-native-tls"
            ))]
            Self::Tls(tls) => tls.read_timeout(),
            #[cfg(unix)]
            Self::Completion(_) => Ok(None),
            Self::Overlay(_) => Ok(None),
        }
    }

    /// Returns the current write timeout for this connection.
    ///
    /// The result is `Ok(Some(duration))` if a write timeout is set, `Ok(None)` if no timeout
    /// is configured, and `Err` if obtaining the timeout fails.
    ///
    /// # Errors
    ///
    /// This function returns an `std::io::Error` when the underlying platform call to query
    /// the socket timeout fails.
    pub fn write_timeout(&self) -> std::io::Result<Option<std::time::Duration>> {
        match self {
            Self::Tcp(t) => t.write_timeout(),
            #[cfg(unix)]
            Self::Unix(u) => u.write_timeout(),
            #[cfg(any(
                feature = "ssl-rustls",
                feature = "ssl-openssl",
                feature = "ssl-native-tls"
            ))]
            Self::Tls(tls) => tls.write_timeout(),
            #[cfg(unix)]
            Self::Completion(_) => Ok(None),
            Self::Overlay(_) => Ok(None),
        }
    }

    /// Sets the write timeout for this connection.
    ///
    /// Pass `Some(duration)` to set a timeout or `None` to disable timeouts.
    ///
    /// # Errors
    ///
    /// Returns an `std::io::Error` if the underlying platform call to set the socket
    /// write timeout fails.
    pub fn set_write_timeout(&mut self, dur: Option<std::time::Duration>) -> std::io::Result<()> {
        match self {
            Self::Tcp(t) => timeout_set_after_peer_close(t.set_write_timeout(dur)),
            #[cfg(unix)]
            Self::Unix(u) => timeout_set_after_peer_close(u.set_write_timeout(dur)),
            #[cfg(any(
                feature = "ssl-rustls",
                feature = "ssl-openssl",
                feature = "ssl-native-tls"
            ))]
            Self::Tls(tls) => timeout_set_after_peer_close(tls.set_write_timeout(dur)),
            #[cfg(unix)]
            Self::Completion(_) => {
                // Writes are still `write(2)` — timeouts apply to the socket.
                // We let this succeed silently; a caller that needs write timeouts
                // on completion sockets should use socket options directly.
                Ok(())
            }
            Self::Overlay(_) => Ok(()),
        }
    }

    /// Sets the read timeout for this connection.
    ///
    /// Pass `Some(duration)` to set a timeout or `None` to disable timeouts.
    ///
    /// # Errors
    ///
    /// Returns an `std::io::Error` if the underlying platform call to set the socket
    /// read timeout fails.
    pub fn set_read_timeout(&mut self, dur: Option<std::time::Duration>) -> std::io::Result<()> {
        match self {
            Self::Tcp(t) => timeout_set_after_peer_close(t.set_read_timeout(dur)),
            #[cfg(unix)]
            Self::Unix(u) => timeout_set_after_peer_close(u.set_read_timeout(dur)),
            #[cfg(any(
                feature = "ssl-rustls",
                feature = "ssl-openssl",
                feature = "ssl-native-tls"
            ))]
            Self::Tls(tls) => timeout_set_after_peer_close(tls.set_read_timeout(dur)),
            #[cfg(unix)]
            Self::Completion(_) => {
                // In completion mode the read never blocks — it returns
                // `WouldBlock` and the task parks. Setting a read timeout is a
                // documented no-op.
                Ok(())
            }
            Self::Overlay(_) => Ok(()),
        }
    }
}

/// Map the result of setting `SO_RCVTIMEO` / `SO_SNDTIMEO` on a socket whose
/// peer may already have closed.
///
/// macOS (like the other BSDs) answers `EINVAL` when the socket has already
/// been shut down by the peer — a server that wrote its whole response and
/// closed (`Connection: close`) before we got to set the body-read timeout,
/// or a peer that reset the connection with the response still in the receive
/// buffer. The timeout cannot matter then (every read returns at once with the
/// buffered bytes or EOF), so this is "timeout not applied", not a failed
/// exchange. Linux accepts the option in that state.
///
/// This maps only `EINVAL`. A socket that is still open reports every other
/// error unchanged, so a genuine failure is never hidden.
fn timeout_set_after_peer_close(result: std::io::Result<()>) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        match result {
            Err(err) if err.raw_os_error() == Some(libc::EINVAL) => {
                tracing::debug!(
                    ?err,
                    "socket refused a timeout (peer already shut it down); continuing without it"
                );
                Ok(())
            }
            other => other,
        }
    }
    #[cfg(not(unix))]
    {
        result
    }
}

impl SplitReadStream for Connection {
    fn split_connection(&self) -> std::io::Result<Self> {
        match self {
            Self::Tcp(inner) => inner.try_clone().map(Connection::Tcp),

            #[cfg(all(unix, not(feature = "nightly")))]
            Self::Unix(_) => Err(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "Not supported",
            )),

            #[cfg(all(feature = "nightly", unix))]
            Self::Unix(inner) => inner.try_clone().map(Connection::Unix),

            #[cfg(any(
                feature = "ssl-rustls",
                feature = "ssl-openssl",
                feature = "ssl-native-tls"
            ))]
            Self::Tls(inner) => inner.try_clone_connection(),

            #[cfg(unix)]
            Self::Completion(_) => Err(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "a completion socket cannot be split by cloning: its inbox is keyed \
                 by one Token. Use ReadWriteStream::split_read_write.",
            )),
            Self::Overlay(o) => Ok(Connection::Overlay(o.clone_box())),
        }
    }
}

impl PeekableReadStream for Connection {
    fn peek(&mut self, buf: &mut [u8]) -> std::result::Result<usize, PeekError> {
        match self {
            // `MSG_PEEK` answers 0 only at end of stream (a stall is
            // `WouldBlock`), which the trait reports as `EndOfStream`.
            Self::Tcp(inner) => match inner.peek(buf) {
                Ok(0) if !buf.is_empty() => Err(PeekError::EndOfStream),
                Ok(count) => Ok(count),
                Err(err) => Err(PeekError::IOError(err)),
            },

            #[cfg(all(unix, not(feature = "nightly")))]
            Self::Unix(_) => Err(PeekError::NotSupported),

            #[cfg(all(feature = "nightly", unix))]
            Self::Unix(inner) => match inner.peek(buf) {
                Ok(0) if !buf.is_empty() => Err(PeekError::EndOfStream),
                Ok(count) => Ok(count),
                Err(err) => Err(PeekError::IOError(err)),
            },

            #[cfg(any(
                feature = "ssl-rustls",
                feature = "ssl-openssl",
                feature = "ssl-native-tls"
            ))]
            Self::Tls(_) => Err(PeekError::NotSupported),

            // Completion mode: the kernel already read the bytes into the inbox.
            // `MSG_PEEK` on the socket would race with the kernel's RECV and return
            // garbage. The correct peek would read from the staged `ProvidedBuf`s
            // without advancing the offset — not yet implemented. For now, peek is
            // a destructive read (the bytes are consumed), which is correct if
            // suboptimal — a caller that peeked and then read would get the next
            // batch. Any caller that depends on non-destructive peek will see
            // `NotSupported` on the completion path.
            #[cfg(unix)]
            Self::Completion(_) => Err(PeekError::NotSupported),
            Self::Overlay(_) => Err(PeekError::NotSupported),
        }
    }
}

impl std::io::Read for Connection {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Self::Tcp(s) => s.read(buf),
            #[cfg(unix)]
            Self::Unix(s) => s.read(buf),
            #[cfg(any(
                feature = "ssl-rustls",
                feature = "ssl-openssl",
                feature = "ssl-native-tls"
            ))]
            Self::Tls(tls) => tls.read(buf),
            #[cfg(unix)]
            Self::Completion(s) => s.read(buf), // inbox pop on completion; read(2) elsewhere
            Self::Overlay(s) => s.read(buf),
        }
    }
}

impl std::io::Write for Connection {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            Self::Tcp(s) => s.write(buf),
            #[cfg(unix)]
            Self::Unix(s) => s.write(buf),
            #[cfg(any(
                feature = "ssl-rustls",
                feature = "ssl-openssl",
                feature = "ssl-native-tls"
            ))]
            Self::Tls(tls) => tls.write(buf),
            #[cfg(unix)]
            Self::Completion(s) => s.write(buf), // write(2) — SEND is future work (F49)
            Self::Overlay(s) => s.write(buf),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Self::Tcp(s) => s.flush(),
            #[cfg(unix)]
            Self::Unix(s) => s.flush(),
            #[cfg(any(
                feature = "ssl-rustls",
                feature = "ssl-openssl",
                feature = "ssl-native-tls"
            ))]
            Self::Tls(tls) => tls.flush(),
            #[cfg(unix)]
            Self::Completion(s) => s.flush(),
            Self::Overlay(_) => Ok(()), // smoltcp flushes on each send
        }
    }
}

impl Connection {
    /// Gets the peer's address. Some for TCP, None for Unix sockets.
    ///
    /// # Errors
    /// Returns an error if getting the peer address fails.
    pub fn peer_addr(&self) -> std::io::Result<Option<SocketAddr>> {
        match self {
            Self::Tcp(s) => s.peer_addr().map(SocketAddr::from).map(Some),
            #[cfg(unix)]
            Self::Unix(_) => Ok(None),
            #[cfg(any(
                feature = "ssl-rustls",
                feature = "ssl-openssl",
                feature = "ssl-native-tls"
            ))]
            Self::Tls(tls) => tls.peer_addr(),
            // Captured at accept time — no getpeername(2) needed.
            #[cfg(unix)]
            Self::Completion(s) => Ok(s.peer_addr()),
            // Carried on the overlay stream (no getpeername(2) for smoltcp).
            Self::Overlay(o) => Ok(Some(SocketAddr::from(o.peer_addr()))),
        }
    }

    /// Gets the local's address. Some for TCP, None for Unix sockets.
    ///
    /// # Errors
    /// Returns an error if getting the local address fails.
    pub fn local_addr(&self) -> std::io::Result<Option<SocketAddr>> {
        match self {
            Self::Tcp(s) => s.local_addr().map(SocketAddr::from).map(Some),
            #[cfg(unix)]
            Self::Unix(u) => u.local_addr().map(SocketAddr::from).map(Some),
            #[cfg(any(
                feature = "ssl-rustls",
                feature = "ssl-openssl",
                feature = "ssl-native-tls"
            ))]
            Self::Tls(tls) => tls.local_addr(),
            // Delegates to the trait impl (getsockname on the fd).
            #[cfg(unix)]
            Self::Completion(s) => s.local_addr(),
            // Carried on the overlay stream (no getsockname(2) for smoltcp).
            Self::Overlay(o) => Ok(Some(SocketAddr::from(o.local_addr()))),
        }
    }

    /// Get the stream address information.
    ///
    /// # Errors
    /// Returns an error if getting local or peer address fails, or if address information is missing.
    pub fn stream_addr(&self) -> DataStreamResult<DataStreamAddr> {
        let local_addr = self.local_addr()?;
        let peer_addr = self.peer_addr()?;

        match (local_addr, peer_addr) {
            (Some(l1), Some(l2)) => Ok(DataStreamAddr::new(l1, Some(l2))),
            (Some(l1), None) => Ok(DataStreamAddr::new(l1, None)),
            (None, Some(_)) => Err(DataStreamError::NoLocalAddr),
            _ => Err(DataStreamError::NoAddr),
        }
    }

    /// Shutdown the connection.
    ///
    /// # Errors
    /// Returns an error if shutting down the connection fails.
    pub fn shutdown(&self, how: Shutdown) -> std::io::Result<()> {
        match self {
            Self::Tcp(s) => s.shutdown(how),
            #[cfg(unix)]
            Self::Unix(s) => s.shutdown(how),
            #[cfg(any(
                feature = "ssl-rustls",
                feature = "ssl-openssl",
                feature = "ssl-native-tls"
            ))]
            Self::Tls(_tls) => {
                // TLS streams need mutable access for shutdown, but we have &self
                // This is a design limitation - for now, return Ok(())
                // The underlying TCP connection will be closed when dropped
                Ok(())
            }
            #[cfg(unix)]
            Self::Completion(s) => s.shutdown(how),
            Self::Overlay(_) => Ok(()), // smoltcp socket — close on drop
        }
    }

    /// Register a wake callback fired when this connection becomes readable.
    ///
    /// Returns `true` if the transport supports readiness wakeups (the `WireGuard`
    /// overlay), `false` for blocking transports (TCP/TLS/Unix) whose reads block
    /// until data or timeout and never surface `WouldBlock` for parking. A reader
    /// task uses the result to decide between parking (`Depends`) and treating a
    /// `WouldBlock` as a real timeout error.
    #[must_use]
    pub fn register_read_waker(&self, waker: ConnWaker) -> bool {
        match self {
            Self::Overlay(o) => {
                o.set_read_waker(waker);
                true
            }
            _ => false,
        }
    }

    /// Whether this connection supports readiness wakeups (a non-blocking overlay).
    /// Lets a reader decide up front whether to park on `WouldBlock` or fall back to
    /// the blocking-transport delay/timeout path, without registering a waker.
    #[must_use]
    pub fn supports_read_waker(&self) -> bool {
        matches!(self, Self::Overlay(_))
    }

    /// Register a wake callback fired when this connection becomes writable.
    /// Same transport support rules as [`Self::register_read_waker`].
    #[must_use]
    pub fn register_write_waker(&self, waker: ConnWaker) -> bool {
        match self {
            Self::Overlay(o) => {
                o.set_write_waker(waker);
                true
            }
            _ => false,
        }
    }

    /// Whether a task can drive this connection non-blocking and park on its
    /// readiness ([`Self::readiness`]).
    ///
    /// WHY: the HTTP/1.1 client switches a connection to non-blocking only when it
    /// can also wake up on readiness. Otherwise a `WouldBlock` would leave it
    /// spinning with nothing to wait on. Transports that answer `false` keep the
    /// blocking path with kernel read timeouts.
    ///
    /// WHAT: `true` for kernel sockets on unix (TCP, Unix domain), for every TLS
    /// backend over those, and for the overlay (always non-blocking, woken by its
    /// driver). `false` for completion sockets, whose bytes come from an
    /// `io_uring` inbox and not from fd readability.
    #[must_use]
    pub fn supports_nonblocking_io(&self) -> bool {
        match self {
            #[cfg(unix)]
            Self::Tcp(_) | Self::Unix(_) => true,
            #[cfg(not(unix))]
            Self::Tcp(_) => false,
            #[cfg(all(
                unix,
                any(
                    feature = "ssl-rustls",
                    feature = "ssl-openssl",
                    feature = "ssl-native-tls"
                )
            ))]
            Self::Tls(tls) => tls.supports_nonblocking_io(),
            #[cfg(all(
                not(unix),
                any(
                    feature = "ssl-rustls",
                    feature = "ssl-openssl",
                    feature = "ssl-native-tls"
                )
            ))]
            Self::Tls(_) => false,
            #[cfg(unix)]
            Self::Completion(_) => false,
            Self::Overlay(_) => true,
        }
    }

    /// Put the underlying socket into (or out of) non-blocking mode.
    ///
    /// Overlay and completion streams are always non-blocking and have no mode to
    /// switch, so this is a no-op for them.
    ///
    /// # Errors
    /// The socket's `fcntl` error, or an error when the TLS stream cannot reach
    /// its socket.
    pub fn set_nonblocking(&self, nonblocking: bool) -> std::io::Result<()> {
        match self {
            Self::Tcp(s) => s.set_nonblocking(nonblocking),
            #[cfg(unix)]
            Self::Unix(s) => s.set_nonblocking(nonblocking),
            #[cfg(any(
                feature = "ssl-rustls",
                feature = "ssl-openssl",
                feature = "ssl-native-tls"
            ))]
            Self::Tls(tls) => tls.set_nonblocking(nonblocking),
            #[cfg(unix)]
            Self::Completion(_) => Ok(()),
            Self::Overlay(_) => Ok(()),
        }
    }

    /// Whether the socket is currently in non-blocking mode.
    ///
    /// WHY: a `WouldBlock` means two different things. On a non-blocking socket it
    /// means "nothing yet", and the task should park. On a blocking socket with a
    /// read timeout, the kernel has already waited out the timeout, so it is a
    /// terminal failure. A task asks the socket itself rather than trusting its
    /// own bookkeeping.
    ///
    /// Overlay and completion streams are always non-blocking.
    ///
    /// # Errors
    /// The `fcntl(F_GETFL)` error, or an error if the TLS stream's lock is poisoned.
    pub fn is_nonblocking(&self) -> std::io::Result<bool> {
        match self {
            #[cfg(unix)]
            Self::Tcp(s) => fd_is_nonblocking(s.as_raw_fd()),
            #[cfg(not(unix))]
            Self::Tcp(_) => Ok(false),
            #[cfg(unix)]
            Self::Unix(s) => fd_is_nonblocking(s.as_raw_fd()),
            #[cfg(any(
                feature = "ssl-rustls",
                feature = "ssl-openssl",
                feature = "ssl-native-tls"
            ))]
            Self::Tls(tls) => tls.is_nonblocking(),
            #[cfg(unix)]
            Self::Completion(_) => Ok(true),
            Self::Overlay(_) => Ok(true),
        }
    }

    /// A readiness signal a parked task can wait on for `interest`.
    ///
    /// Returns `None` when the transport cannot report readiness (see
    /// [`Self::supports_nonblocking_io`]).
    ///
    /// For kernel sockets this is a zero-timeout `poll(2)` on the fd. For the
    /// overlay it registers a one-shot waker that the tunnel driver fires. For
    /// TLS, the direction comes from the TLS session and not from the caller: a
    /// read can stall on a pending TLS write, and a write can stall waiting for
    /// the peer's handshake reply.
    #[must_use]
    pub fn readiness(
        &self,
        interest: crate::native::readiness::IoInterest,
    ) -> Option<foundation_core::valtron::EventReadinessPtr> {
        use crate::native::readiness::IoInterest;
        match self {
            #[cfg(unix)]
            Self::Tcp(s) => Some(std::sync::Arc::new(
                crate::native::readiness::SocketReadiness::new(s.as_raw_fd(), interest),
            )),
            #[cfg(not(unix))]
            Self::Tcp(_) => None,
            #[cfg(unix)]
            Self::Unix(s) => Some(std::sync::Arc::new(
                crate::native::readiness::SocketReadiness::new(s.as_raw_fd(), interest),
            )),
            #[cfg(all(
                unix,
                any(
                    feature = "ssl-rustls",
                    feature = "ssl-openssl",
                    feature = "ssl-native-tls"
                )
            ))]
            Self::Tls(tls) => tls.readiness(interest),
            #[cfg(all(
                not(unix),
                any(
                    feature = "ssl-rustls",
                    feature = "ssl-openssl",
                    feature = "ssl-native-tls"
                )
            ))]
            Self::Tls(_) => None,
            #[cfg(unix)]
            Self::Completion(_) => None,
            Self::Overlay(o) => {
                // `ResumeSignal::set` asks the executor to run again, so the parked
                // task needs no re-check on a timer.
                let signal = foundation_core::valtron::ResumeSignal::new(false);
                let flag = signal.clone();
                let waker: ConnWaker = std::sync::Arc::new(move || flag.set(true));
                match interest {
                    IoInterest::Readable => o.set_read_waker(waker),
                    IoInterest::Writable => o.set_write_waker(waker),
                }
                Some(std::sync::Arc::new(signal))
            }
        }
    }

    /// A readiness handle for a synchronous I/O driver (`conn_io`) that blocks
    /// its thread. Feature 06.
    ///
    /// Returns `None` for a transport that cannot be waited on this way (a
    /// completion socket, the openssl/native-tls backends). The driver then uses
    /// a configured poll fallback.
    #[cfg(unix)]
    #[must_use]
    pub fn conn_readiness(&self) -> Option<ConnReadiness> {
        use std::os::fd::AsRawFd;
        match self {
            Self::Tcp(s) => Some(ConnReadiness::Fd(s.as_raw_fd(), None)),
            Self::Unix(s) => Some(ConnReadiness::Fd(s.as_raw_fd(), None)),
            #[cfg(any(
                feature = "ssl-rustls",
                feature = "ssl-openssl",
                feature = "ssl-native-tls"
            ))]
            Self::Tls(tls) => Some(tls.conn_readiness()),
            Self::Completion(_) => None,
            Self::Overlay(o) => Some(ConnReadiness::Overlay(o.clone_box())),
        }
    }

    /// Try to clone the connection.
    ///
    /// # Errors
    /// Returns an error if cloning the underlying socket fails, or if
    /// the connection is a completion socket (inbox is keyed by one Token).
    pub fn try_clone(&self) -> std::io::Result<Self> {
        match self {
            Self::Tcp(s) => s.try_clone().map(Self::from),
            #[cfg(unix)]
            Self::Unix(s) => s.try_clone().map(Self::from),
            #[cfg(any(
                feature = "ssl-rustls",
                feature = "ssl-openssl",
                feature = "ssl-native-tls"
            ))]
            Self::Tls(tls) => Ok(Self::Tls(tls.clone())),
            #[cfg(unix)]
            Self::Completion(_) => Err(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "a completion socket cannot be cloned: its inbox is keyed by one Token",
            )),
            Self::Overlay(o) => Ok(Connection::Overlay(o.clone_box())),
        }
    }

    /// Reads bytes until a delimiter is found, returning the bytes including the delimiter.
    ///
    /// # Errors
    /// Returns an error if reading fails or the connection closes before the delimiter is found.
    pub fn take_until(&mut self, delimiter: &[u8], output: &mut Vec<u8>) -> std::io::Result<usize> {
        let mut buf = [0u8; 4096];
        let mut total_read = 0;

        loop {
            let bytes_read = self.read(&mut buf)?;
            if bytes_read == 0 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "Connection closed before delimiter found",
                ));
            }

            output.extend_from_slice(&buf[..bytes_read]);
            total_read += bytes_read;

            // Check if delimiter is in the output
            if let Some(pos) = output.windows(delimiter.len()).position(|w| w == delimiter) {
                // Remove the delimiter from output
                output.truncate(pos);
                return Ok(total_read);
            }
        }
    }

    /// Consumes the first `n` bytes from the read buffer.
    ///
    /// # Errors
    /// Returns an error if reading from the underlying stream fails.
    pub fn consume(&mut self, n: usize) -> std::io::Result<()> {
        // Since Connection doesn't have a buffer, we need to read and discard
        let mut buf = vec![0u8; n];
        if n > 0 {
            self.read_exact(&mut buf)?;
        }
        Ok(())
    }
}

impl From<TcpStream> for Connection {
    fn from(s: TcpStream) -> Self {
        Self::Tcp(s)
    }
}

#[cfg(unix)]
impl From<unix_net::UnixStream> for Connection {
    fn from(s: unix_net::UnixStream) -> Self {
        Self::Unix(s)
    }
}

/// `AsRawFd`/`AsFd` expose the connection's underlying socket file descriptor so
/// it can be registered with the `foundation_nativeapis` reactor from above
/// `netio` (Decision 12 §12 of spec 41-connectrpc). Readiness is a property of
/// the socket, not the TLS layer, so TLS connections delegate to the fd of the
/// TCP socket the TLS session wraps. Native-socket only (Unix); wasm has no fd.
#[cfg(unix)]
impl std::os::unix::io::AsRawFd for Connection {
    fn as_raw_fd(&self) -> std::os::unix::io::RawFd {
        match self {
            Self::Tcp(stream) => stream.as_raw_fd(),
            Self::Unix(stream) => stream.as_raw_fd(),
            #[cfg(any(
                feature = "ssl-rustls",
                feature = "ssl-openssl",
                feature = "ssl-native-tls"
            ))]
            Self::Tls(stream) => stream.as_raw_fd(),
            #[cfg(unix)]
            Self::Completion(s) => s.as_raw_fd(),
            Self::Overlay(_) => -1, // smoltcp — no kernel fd
        }
    }
}

#[cfg(unix)]
impl std::os::unix::io::AsFd for Connection {
    fn as_fd(&self) -> std::os::unix::io::BorrowedFd<'_> {
        // SAFETY: the fd is owned by `self` and stays open for the borrow's
        // lifetime; `BorrowedFd` does not close it.
        unsafe {
            std::os::unix::io::BorrowedFd::borrow_raw(
                <Self as std::os::unix::io::AsRawFd>::as_raw_fd(self),
            )
        }
    }
}

#[cfg(feature = "ssl-rustls")]
impl From<crate::native::ssl::rustls::RustTlsClientStream> for Connection {
    fn from(s: crate::native::ssl::rustls::RustTlsClientStream) -> Self {
        Self::Tls(s)
    }
}

#[cfg(all(not(feature = "ssl-rustls"), feature = "ssl-openssl"))]
impl From<crate::native::ssl::openssl::SplitOpenSslStream> for Connection {
    fn from(s: crate::native::ssl::openssl::SplitOpenSslStream) -> Self {
        Self::Tls(s)
    }
}

#[cfg(all(
    not(feature = "ssl-rustls"),
    not(feature = "ssl-openssl"),
    feature = "ssl-native-tls"
))]
impl From<crate::native::ssl::native_ttls::NativeTlsStream> for Connection {
    fn from(s: crate::native::ssl::native_ttls::NativeTlsStream) -> Self {
        Self::Tls(s)
    }
}

#[derive(From, Debug, Clone)]
pub enum ConfigListenAddr {
    IP(Vec<std::net::SocketAddr>),

    // TODO: use SocketAddr when bind_addr is stabilized
    #[cfg(unix)]
    Unix(std::path::PathBuf),
}

impl ConfigListenAddr {
    /// Create a `ConfigListenAddr` from socket addresses.
    ///
    /// # Errors
    /// Returns an error if converting to socket addresses fails.
    pub fn from_socket_addrs<A: ToSocketAddrs>(addrs: A) -> std::io::Result<Self> {
        addrs.to_socket_addrs().map(|it| Self::IP(it.collect()))
    }

    #[cfg(unix)]
    pub fn unix_from_path<P: Into<PathBuf>>(path: P) -> Self {
        Self::Unix(path.into())
    }

    /// Bind to the configured address.
    ///
    /// # Errors
    /// Returns an error if binding to the address fails.
    pub fn bind(&self) -> std::io::Result<Listener> {
        match self {
            Self::IP(a) => TcpListener::bind(a.as_slice()).map(Listener::from),
            #[cfg(unix)]
            Self::Unix(a) => unix_net::UnixListener::bind(a).map(Listener::from),
        }
    }
}

/// Unified listen socket address. Either a [`SocketAddr`] or [`std::os::unix::net::SocketAddr`].
#[derive(From, Debug, Clone)]
pub enum ListenAddr {
    IP(core::net::SocketAddr),

    #[cfg(unix)]
    Unix(unix_net::SocketAddr),
}

impl ListenAddr {
    #[must_use]
    pub fn to_addr(self) -> Option<SocketAddr> {
        match self {
            Self::IP(s) => Some(SocketAddr::from(s)),
            #[cfg(unix)]
            Self::Unix(s) => Some(SocketAddr::from(s)),
        }
    }

    #[must_use]
    pub fn to_ip(self) -> Option<SocketAddr> {
        match self {
            Self::IP(s) => Some(SocketAddr::from(s)),
            #[cfg(unix)]
            Self::Unix(_) => None,
        }
    }

    /// Gets the Unix socket address.
    ///
    /// This is also available on non-Unix platforms, for ease of use, but always returns `None`.
    #[cfg(unix)]
    #[must_use]
    pub fn to_unix(self) -> Option<unix_net::SocketAddr> {
        match self {
            Self::IP(_) => None,
            Self::Unix(s) => Some(s),
        }
    }
    #[cfg(not(unix))]
    #[must_use]
    pub fn to_unix(self) -> Option<SocketAddr> {
        None
    }
}

impl std::fmt::Display for ListenAddr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IP(s) => s.fmt(f),
            #[cfg(unix)]
            Self::Unix(s) => std::fmt::Debug::fmt(s, f),
        }
    }
}

/// A wrapper around `TcpStream`.
pub struct TcpStreamWrapper {
    inner: TcpStream,
}

impl TcpStreamWrapper {
    /// Creates a new `TcpStreamWrapper` from a `TcpStream`
    #[must_use]
    pub fn new(stream: TcpStream) -> Self {
        Self { inner: stream }
    }

    /// Consumes the wrapper and returns the inner `TcpStream`
    #[must_use]
    pub fn into_inner(self) -> TcpStream {
        self.inner
    }

    /// Sets the value of the `TCP_NODELAY` option on this socket.
    ///
    /// If set, this disables Nagle's algorithm, meaning segments are sent as soon as possible.
    ///
    /// # Errors
    /// Returns an error if setting the `TCP_NODELAY` option fails.
    pub fn set_nodelay(&self, nodelay: bool) -> std::io::Result<()> {
        self.inner.set_nodelay(nodelay)
    }

    /// Gets the value of the `TCP_NODELAY` option for this socket.
    ///
    /// # Errors
    /// Returns an error if getting the `TCP_NODELAY` option fails.
    pub fn nodelay(&self) -> std::io::Result<bool> {
        self.inner.nodelay()
    }

    /// Sets the value for the `IP_TTL` option on this socket.
    ///
    /// This specifies the time-to-live for IP packets.
    ///
    /// # Errors
    /// Returns an error if setting the TTL fails.
    pub fn set_ttl(&self, ttl: u32) -> std::io::Result<()> {
        self.inner.set_ttl(ttl)
    }

    /// Gets the value of the `IP_TTL` option for this socket.
    ///
    /// # Errors
    /// Returns an error if getting the TTL fails.
    pub fn ttl(&self) -> std::io::Result<u32> {
        self.inner.ttl()
    }

    /// Sets the read timeout to the timeout specified.
    ///
    /// If the value specified is None, then read operations will not timeout.
    ///
    /// # Errors
    /// Returns an error if setting the read timeout fails.
    pub fn set_read_timeout(&self, timeout: Option<Duration>) -> std::io::Result<()> {
        self.inner.set_read_timeout(timeout)
    }

    /// Sets the write timeout to the timeout specified.
    ///
    /// If the value specified is None, then write operations will not timeout.
    ///
    /// # Errors
    /// Returns an error if setting the write timeout fails.
    pub fn set_write_timeout(&self, timeout: Option<Duration>) -> std::io::Result<()> {
        self.inner.set_write_timeout(timeout)
    }

    /// Returns the read timeout of this socket.
    ///
    /// # Errors
    /// Returns an error if getting the read timeout fails.
    pub fn read_timeout(&self) -> std::io::Result<Option<Duration>> {
        self.inner.read_timeout()
    }

    /// Returns the write timeout of this socket.
    ///
    /// # Errors
    /// Returns an error if getting the write timeout fails.
    pub fn write_timeout(&self) -> std::io::Result<Option<Duration>> {
        self.inner.write_timeout()
    }

    /// Receives data on the socket without removing it from the input queue.
    ///
    /// On success, returns the number of bytes peeked.
    ///
    /// # Errors
    /// Returns an error if peeking fails.
    pub fn peek(&self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.inner.peek(buf)
    }

    /// Gets the socket error and clears it.
    ///
    /// Returns None if no error is pending.
    ///
    /// # Errors
    /// Returns an error if getting the socket error fails.
    pub fn take_error(&self) -> std::io::Result<Option<std::io::Error>> {
        self.inner.take_error()
    }

    /// Shuts down the read, write, or both halves of this connection.
    ///
    /// # Errors
    /// Returns an error if shutting down the socket fails.
    pub fn shutdown(&self, how: Shutdown) -> std::io::Result<()> {
        self.inner.shutdown(how)
    }

    /// Creates a new TCP stream and issues a non-blocking connect to the specified address.
    ///
    /// The connect settles from readiness and `SO_ERROR` (issue #277). The
    /// returned stream is blocking, as a synchronous caller expects.
    ///
    /// # Errors
    /// Returns an error if connecting fails.
    pub fn connect<A: std::net::ToSocketAddrs>(addr: A, ctx: &Ctx) -> std::io::Result<Self> {
        #[cfg(unix)]
        {
            let mut last_error = None;
            for addr in addr.to_socket_addrs()? {
                match connect_tcp_nonblocking(addr, None, ctx) {
                    Ok(stream) => {
                        stream.set_nonblocking(false)?;
                        return Ok(Self::new(stream));
                    }
                    Err(err) => last_error = Some(err),
                }
            }
            Err(last_error.unwrap_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "the address resolved to no socket addresses",
                )
            }))
        }
        #[cfg(not(unix))]
        {
            let _ = ctx;
            TcpStream::connect(addr).map(Self::new)
        }
    }

    /// Creates a new TCP stream and issues a connect with a timeout to the specified address.
    ///
    /// The connect settles from readiness and `SO_ERROR` (issue #277). The
    /// returned stream is blocking, as a synchronous caller expects.
    ///
    /// # Errors
    /// Returns an error if connecting fails or the timeout expires.
    pub fn connect_timeout(
        addr: &core::net::SocketAddr,
        timeout: Duration,
        ctx: &Ctx,
    ) -> std::io::Result<Self> {
        #[cfg(unix)]
        {
            let stream = connect_tcp_nonblocking(*addr, Some(timeout), ctx)?;
            stream.set_nonblocking(false)?;
            Ok(Self::new(stream))
        }
        #[cfg(not(unix))]
        {
            let _ = ctx;
            TcpStream::connect_timeout(addr, timeout).map(Self::new)
        }
    }

    /// Sets the linger duration for this TCP stream.
    ///
    /// When linger is set, the stream will wait for the specified duration
    /// for data to be sent when closing. If duration is None, the socket
    /// will close immediately.
    ///
    /// # Errors
    /// Returns an error if setting the linger option fails.
    #[cfg(feature = "nightly")]
    #[cfg_attr(docsrs, doc(cfg(feature = "nightly")))]
    pub fn set_linger(&self, linger: Option<Duration>) -> std::io::Result<()> {
        self.inner.set_linger(linger)
    }

    /// Gets the linger duration for this TCP stream.
    ///
    /// # Errors
    /// Returns an error if getting the linger option fails.
    #[cfg(feature = "nightly")]
    #[cfg_attr(docsrs, doc(cfg(feature = "nightly")))]
    pub fn linger(&self) -> std::io::Result<Option<Duration>> {
        self.inner.linger()
    }

    /// Gets the local socket address of this stream.
    ///
    /// # Errors
    /// Returns an error if getting the local address fails.
    #[cfg(feature = "nightly")]
    #[cfg_attr(docsrs, doc(cfg(feature = "nightly")))]
    pub fn local_addr(&self) -> std::io::Result<SocketAddr> {
        self.inner.local_addr().map(SocketAddr::from)
    }

    /// Gets the remote socket address of this stream.
    ///
    /// # Errors
    /// Returns an error if getting the peer address fails.
    #[cfg(feature = "nightly")]
    #[cfg_attr(docsrs, doc(cfg(feature = "nightly")))]
    pub fn peer_addr(&self) -> std::io::Result<SocketAddr> {
        self.inner.peer_addr().map(SocketAddr::from)
    }

    /// Sets the value for the `SO_REUSEADDR` socket option.
    ///
    /// # Errors
    /// Returns an error if setting the reuse address option fails.
    #[cfg(feature = "nightly")]
    #[cfg_attr(docsrs, doc(cfg(feature = "nightly")))]
    pub fn set_reuse_address(&self, reuse: bool) -> std::io::Result<()> {
        use socket2::SockRef;
        SockRef::from(&self.inner).set_reuse_address(reuse)
    }

    /// Gets the value of the `SO_REUSEADDR` socket option.
    ///
    /// # Errors
    /// Returns an error if getting the reuse address option fails.
    #[cfg(feature = "nightly")]
    #[cfg_attr(docsrs, doc(cfg(feature = "nightly")))]
    pub fn reuse_address(&self) -> std::io::Result<bool> {
        use socket2::SockRef;
        SockRef::from(&self.inner).reuse_address()
    }
}

// Implement Deref to allow accessing other TcpStream methods
impl Deref for TcpStreamWrapper {
    type Target = TcpStream;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

// Implement DerefMut to allow accessing mutable TcpStream methods
impl DerefMut for TcpStreamWrapper {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

// Forward Read implementation
impl Read for TcpStreamWrapper {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.inner.read(buf)
    }
}

// Forward Write implementation
impl Write for TcpStreamWrapper {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.inner.write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}
