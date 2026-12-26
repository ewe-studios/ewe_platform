//! The `SandboxService` server on a Unix domain socket or on Transmission
//! Control Protocol (TCP) (feature 06).
//!
//! A Unix domain socket is guarded by its file mode (`0600`), so it needs no
//! token. A TCP listener needs one, and the server refuses to start without it
//! (invariant I3). The check runs in an interceptor before the handler, so a
//! call with no token or a wrong token never reaches the control plane.

use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use foundation_connectrpc::{ConnectRpcServe, Interceptor, Router};
use foundation_context::Ctx;
use foundation_http::native::serve::Serve;
use foundation_http::native::server::{HttpServer, ServerConfig};
use foundation_http::shared::app::HttpApp;
use foundation_http::ShutdownSignal;
use foundation_netio::native::connection::Acceptor;
#[cfg(unix)]
use foundation_netio::native::connection::Connection;

use crate::shared::control::service::ControlService;
use crate::shared::control::SandboxProvider;
use crate::shared::ids::MAX_SOCKET_PATH_BYTES;
use crate::shared::limits::SandboxLimits;
use crate::shared::listen::ListenAddress;
use crate::shared::rpc::sandbox::{procedure, register_sandbox_service};
use crate::shared::Secret;

/// Read the addresses assigned to active native interfaces.
///
/// # Errors
/// Returns a system error when the interface list is unavailable.
#[cfg(all(unix, feature = "native-lan"))]
pub fn native_interface_addresses() -> io::Result<Vec<std::net::IpAddr>> {
    interface_addresses(None)
}

/// Read addresses on the lowest-metric default route for the requested family.
///
/// The operator serve role reads this function. A standalone `native-lan`
/// library build compiles no role, so it does not compile the function.
#[cfg(all(unix, feature = "native-lan", feature = "deploy-cloudflare-cli"))]
pub(crate) fn preferred_interface_addresses(ipv4: bool) -> io::Result<Vec<std::net::IpAddr>> {
    #[cfg(target_os = "linux")]
    {
        let routes = std::fs::read_to_string(if ipv4 {
            "/proc/net/route"
        } else {
            "/proc/net/ipv6_route"
        });
        if let Ok(routes) = routes {
            if let Some(interface) = default_route_interface(&routes, ipv4) {
                return interface_addresses(Some(interface.as_bytes()));
            }
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = ipv4;
    native_interface_addresses()
}

#[cfg(all(
    target_os = "linux",
    feature = "native-lan",
    feature = "deploy-cloudflare-cli"
))]
fn default_route_interface(routes: &str, ipv4: bool) -> Option<&str> {
    let mut candidates = routes
        .lines()
        .filter_map(|line| {
            let fields: Vec<_> = line.split_ascii_whitespace().collect();
            let (name, metric, flags) = if ipv4 {
                if fields.get(1)? != &"00000000" || fields.get(7)? != &"00000000" {
                    return None;
                }
                (
                    *fields.first()?,
                    fields.get(6)?.parse::<u32>().ok()?,
                    u32::from_str_radix(fields.get(3)?, 16).ok()?,
                )
            } else {
                if fields.first()? != &"00000000000000000000000000000000"
                    || fields.get(1)? != &"00"
                    || fields.get(2)? != &"00000000000000000000000000000000"
                    || fields.get(3)? != &"00"
                {
                    return None;
                }
                (
                    *fields.get(9)?,
                    u32::from_str_radix(fields.get(5)?, 16).ok()?,
                    u32::from_str_radix(fields.get(8)?, 16).ok()?,
                )
            };
            (flags & 1 != 0 && flags & 0x200 == 0 && name != "lo").then_some((metric, name))
        })
        .collect::<Vec<_>>();
    candidates.sort_unstable();
    let (metric, name) = *candidates.first()?;
    if candidates
        .iter()
        .any(|&(other_metric, other_name)| other_metric == metric && other_name != name)
    {
        return None;
    }
    Some(name)
}

#[cfg(all(unix, feature = "native-lan"))]
fn interface_addresses(preferred: Option<&[u8]>) -> io::Result<Vec<std::net::IpAddr>> {
    struct Interfaces(*mut libc::ifaddrs);

    impl Drop for Interfaces {
        fn drop(&mut self) {
            // SAFETY: this is the list allocated by a successful getifaddrs call.
            unsafe { libc::freeifaddrs(self.0) };
        }
    }

    let mut list = std::ptr::null_mut();
    // SAFETY: the system writes the allocated list pointer into list.
    if unsafe { libc::getifaddrs(&raw mut list) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let list = Interfaces(list);
    let mut interface = list.0;
    let mut addresses = Vec::new();
    while !interface.is_null() {
        // SAFETY: each item and socket address remain valid until list drops.
        let entry = unsafe { &*interface };
        interface = entry.ifa_next;
        if entry.ifa_addr.is_null() || entry.ifa_flags & libc::IFF_UP.cast_unsigned() == 0 {
            continue;
        }
        if let Some(preferred) = preferred {
            // SAFETY: getifaddrs supplies a null-terminated name for each entry.
            if entry.ifa_name.is_null()
                || unsafe { std::ffi::CStr::from_ptr(entry.ifa_name) }.to_bytes() != preferred
            {
                continue;
            }
        }
        // SAFETY: getifaddrs supplies a sockaddr of the family stored in sa_family.
        unsafe {
            match i32::from((*entry.ifa_addr).sa_family) {
                libc::AF_INET => {
                    let socket = &*entry.ifa_addr.cast::<libc::sockaddr_in>();
                    addresses.push(
                        std::net::Ipv4Addr::from(socket.sin_addr.s_addr.to_ne_bytes()).into(),
                    );
                }
                libc::AF_INET6 => {
                    let socket = &*entry.ifa_addr.cast::<libc::sockaddr_in6>();
                    addresses.push(std::net::Ipv6Addr::from(socket.sin6_addr.s6_addr).into());
                }
                _ => {}
            }
        }
    }
    Ok(addresses)
}

/// The configuration of a served listener.
#[derive(Clone, Debug)]
pub struct ServeConfig {
    /// The limits of the control plane that the server wraps.
    pub limits: SandboxLimits,
    /// The longest Unix domain socket path in bytes, without the end zero byte.
    ///
    /// Default 103: the kernel limit is 104 bytes on macOS and 108 on Linux, and
    /// the end zero byte takes one.
    pub max_socket_path: usize,
}

impl Default for ServeConfig {
    fn default() -> Self {
        Self {
            limits: SandboxLimits::default(),
            max_socket_path: MAX_SOCKET_PATH_BYTES,
        }
    }
}

impl ServeConfig {
    /// Replaces [`Self::limits`].
    #[must_use]
    pub fn with_limits(mut self, limits: SandboxLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Replaces [`Self::max_socket_path`].
    #[must_use]
    pub fn with_max_socket_path(mut self, bytes: usize) -> Self {
        self.max_socket_path = bytes;
        self
    }
}

/// Why a listener did not start.
#[derive(Debug)]
pub enum ServeError {
    /// The Unix domain socket path is too long for the kernel.
    SocketPathTooLong {
        /// The path.
        path: String,
        /// The limit in bytes.
        max: usize,
    },
    /// Another server listens on this Unix domain socket.
    AddressInUse,
    /// This target has no listener of the kind.
    Unsupported(&'static str),
    /// The bind or socket-file call failed.
    Bind(io::Error),
    /// The TLS credentials are invalid.
    #[cfg(feature = "native-lan")]
    Tls(String),
    /// The runtime cannot start the background server.
    Start(String),
}

impl std::fmt::Display for ServeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SocketPathTooLong { path, max } => {
                write!(
                    formatter,
                    "the socket path {path} is longer than {max} bytes"
                )
            }
            Self::AddressInUse => formatter.write_str("address in use"),
            Self::Unsupported(what) => write!(formatter, "{what} is not supported on this host"),
            Self::Bind(error) => write!(formatter, "the bind failed: {error}"),
            #[cfg(feature = "native-lan")]
            Self::Tls(error) => write!(formatter, "the TLS setup failed: {error}"),
            Self::Start(error) => write!(formatter, "cannot start the control server: {error}"),
        }
    }
}

impl std::error::Error for ServeError {}

/// A bound listener, ready to serve.
pub struct Bound {
    acceptor: Arc<dyn Acceptor>,
    shutdown: Arc<ShutdownSignal>,
    #[cfg(unix)]
    socket_path: Option<(PathBuf, std::fs::Metadata)>,
    local: Option<SocketAddr>,
    #[cfg(windows)]
    pipe_name: Option<super::windows_pipe::WindowsPipeName>,
    #[cfg(feature = "native-lan")]
    tls: Option<TlsControl>,
}

impl Bound {
    /// The signal that stops the server.
    #[must_use]
    pub fn shutdown(&self) -> Arc<ShutdownSignal> {
        Arc::clone(&self.shutdown)
    }

    /// The bound Windows pipe name, when this is a private pipe listener.
    #[cfg(windows)]
    #[must_use]
    pub fn pipe_name(&self) -> Option<&super::windows_pipe::WindowsPipeName> {
        self.pipe_name.as_ref()
    }

    /// The TCP address the kernel gave the listener, if it has one.
    #[must_use]
    pub fn local_addr(&self) -> Option<SocketAddr> {
        self.local
    }
}

/// The primary listener and any private local socket for one control plane.
#[derive(Debug)]
pub struct NativeListenPlan {
    /// The requested network listener or the sole local socket.
    pub primary: ListenAddress,
    /// The additional private socket for a network listener.
    pub local_socket: Option<PathBuf>,
}

impl NativeListenPlan {
    /// Select the supported local and network listeners.
    ///
    /// # Errors
    /// Returns a configuration error when the options conflict or select no listener.
    pub fn resolve(
        requested: Option<ListenAddress>,
        socket: Option<PathBuf>,
        no_socket: bool,
        default_socket: Option<PathBuf>,
    ) -> Result<Self, &'static str> {
        if socket.is_some() && (no_socket || !cfg!(unix)) {
            return Err("--socket requires an enabled Unix socket on this platform");
        }
        match requested {
            Some(ListenAddress::Unix { path }) if cfg!(unix) && !no_socket && socket.is_none() => {
                Ok(Self {
                    primary: ListenAddress::Unix { path },
                    local_socket: None,
                })
            }
            Some(ListenAddress::Unix { .. }) => Err(
                "the explicit Unix listener conflicts with the socket options or is unsupported",
            ),
            Some(primary @ ListenAddress::Tcp { .. }) => Ok(Self {
                primary,
                local_socket: if no_socket {
                    None
                } else {
                    socket.or(default_socket)
                },
            }),
            Some(ListenAddress::Vsock { .. }) => {
                Err("serve accepts a Unix socket or a TCP listener")
            }
            None => {
                let path = socket
                    .or(default_socket)
                    .filter(|_| !no_socket)
                    .ok_or("serve needs a supported local socket or network listener")?;
                Ok(Self {
                    primary: ListenAddress::Unix { path },
                    local_socket: None,
                })
            }
        }
    }
}

#[cfg(unix)]
impl Drop for Bound {
    fn drop(&mut self) {
        if let Some((path, original)) = &self.socket_path {
            if let Err(error) = remove_original_socket(path, original) {
                tracing::warn!(%error, path = %path.display(), "cannot remove the control socket");
            }
        }
    }
}

/// Binds a listener. `shutdown` stops the server.
///
/// # Errors
/// [`ServeError::SocketPathTooLong`], [`ServeError::AddressInUse`],
/// [`ServeError::Unsupported`] or [`ServeError::Bind`].
pub fn bind_control(
    listen: &ListenAddress,
    shutdown: Arc<ShutdownSignal>,
    config: &ServeConfig,
) -> Result<Bound, ServeError> {
    // The server parks its accept loop on the shared reactor; the signal wakes
    // it at once instead of after the poll time.
    let _ = shutdown.register_wake();
    match listen {
        ListenAddress::Unix { path } => bind_unix(path, shutdown, config),
        ListenAddress::Tcp { addr } => {
            let listener = std::net::TcpListener::bind(addr).map_err(ServeError::Bind)?;
            let local = listener.local_addr().ok();
            Ok(Bound {
                acceptor: Arc::new(listener),
                shutdown,
                #[cfg(unix)]
                socket_path: None,
                local,
                #[cfg(windows)]
                pipe_name: None,
                #[cfg(feature = "native-lan")]
                tls: None,
            })
        }
        ListenAddress::Vsock { .. } => {
            Err(ServeError::Unsupported("a vsock control-plane listener"))
        }
    }
}

/// The routes available on one native Transport Layer Security listener.
#[cfg(feature = "native-lan")]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TlsSurface {
    /// Serve management and managed certificate enrollment.
    Combined,
    /// Serve management only. Do not accept invitations on this listener.
    Control,
    /// Serve certificate enrollment only. Do not register management routes.
    Enrollment,
}

/// The credentials and persistent identity of a native HTTPS listener.
#[cfg(feature = "native-lan")]
#[derive(Clone)]
pub struct TlsControl {
    acceptor: Arc<foundation_netio::native::ssl::SSLAcceptor>,
    access: TlsAccess,
    identity: crate::host_client::HostIdentity,
    surface: TlsSurface,
}

#[cfg(feature = "native-lan")]
#[derive(Clone)]
enum TlsAccess {
    Bearer(Secret),
    Managed(Arc<super::enrollment::EnrollmentServer>),
}

#[cfg(feature = "native-lan")]
impl TlsControl {
    /// Parse the certificate chain and private key in Privacy-Enhanced Mail (PEM) format.
    ///
    /// # Errors
    /// Returns an error for invalid credentials or an invalid certificate and key.
    pub fn from_pem(
        certificates: Vec<u8>,
        private_key: zeroize::Zeroizing<Vec<u8>>,
        token: Secret,
        identity: crate::host_client::HostIdentity,
    ) -> Result<Self, ServeError> {
        if token.is_empty()
            || token
                .expose()
                .bytes()
                .any(|byte| !(0x21..=0x7e).contains(&byte))
        {
            return Err(ServeError::Tls(
                "the token needs visible ASCII characters".into(),
            ));
        }
        let acceptor =
            foundation_netio::native::ssl::SSLAcceptor::from_pem(certificates, private_key)
                .map_err(|error| ServeError::Tls(error.to_string()))?;
        Ok(Self {
            acceptor: Arc::new(acceptor),
            access: TlsAccess::Bearer(token),
            identity,
            surface: TlsSurface::Combined,
        })
    }
    /// Use a managed server identity and require enrolled clients on control routes.
    ///
    /// # Errors
    /// Returns an error when the saved identity cannot configure TLS.
    pub fn managed(
        enrollment: Arc<super::enrollment::EnrollmentServer>,
    ) -> Result<Self, ServeError> {
        let config = enrollment
            .tls_config()
            .map_err(|error| ServeError::Tls(error.to_string()))?;
        Ok(Self {
            acceptor: Arc::new(foundation_netio::native::ssl::SSLAcceptor::with_config(
                config,
            )),
            identity: enrollment.identity().clone(),
            access: TlsAccess::Managed(enrollment),
            surface: TlsSurface::Combined,
        })
    }

    #[cfg(all(unix, feature = "native-wireguard", feature = "deploy-cloudflare-cli"))]
    pub(crate) fn enrollment_origin(&self) -> Option<&str> {
        match &self.access {
            TlsAccess::Managed(enrollment) => Some(enrollment.endpoint()),
            TlsAccess::Bearer(_) => None,
        }
    }

    /// Limit this listener to the selected set of routes.
    #[must_use]
    pub fn with_surface(mut self, surface: TlsSurface) -> Self {
        self.surface = surface;
        self
    }
}

// The operator serve role publishes these listener details. A standalone
// `native-lan` library build compiles no role, so it does not compile them.
#[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
impl Bound {
    #[cfg(unix)]
    pub(crate) fn socket_path(&self) -> Option<&std::path::Path> {
        self.socket_path.as_ref().map(|(path, _)| path.as_path())
    }

    pub(crate) fn overlay_origin(&self) -> Option<&str> {
        let tls = self.tls.as_ref()?;
        match &tls.access {
            TlsAccess::Managed(server) if tls.surface == TlsSurface::Control => {
                Some(server.endpoint())
            }
            _ => None,
        }
    }

    pub(crate) fn bearer_identity(&self) -> Option<&crate::host_client::HostIdentity> {
        let tls = self.tls.as_ref()?;
        matches!(tls.access, TlsAccess::Bearer(_)).then_some(&tls.identity)
    }

    pub(crate) fn managed_enrollment(&self) -> Option<&super::enrollment::EnrollmentServer> {
        match &self.tls.as_ref()?.access {
            TlsAccess::Managed(server) if self.tls.as_ref()?.surface == TlsSurface::Combined => {
                Some(server)
            }
            TlsAccess::Managed(_) | TlsAccess::Bearer(_) => None,
        }
    }
}

/// Bind the control plane to a local network address with TLS.
///
/// # Errors
/// Returns an error if the listener cannot bind.
#[cfg(feature = "native-lan")]
pub fn bind_control_tls(
    addr: SocketAddr,
    shutdown: Arc<ShutdownSignal>,
    tls: TlsControl,
) -> Result<Bound, ServeError> {
    let listener = std::net::TcpListener::bind(addr).map_err(ServeError::Bind)?;
    bind_control_tls_with_acceptor(Arc::new(listener), shutdown, tls)
}

/// Prepare an HTTPS control service over an existing transport acceptor.
///
/// The caller supplies the route. This listener applies the same TLS and access checks.
///
/// # Errors
/// Returns an error when the acceptor cannot report its local address.
#[cfg(feature = "native-lan")]
pub fn bind_control_tls_with_acceptor(
    acceptor: Arc<dyn Acceptor>,
    shutdown: Arc<ShutdownSignal>,
    tls: TlsControl,
) -> Result<Bound, ServeError> {
    let local = acceptor.local_addr().map_err(ServeError::Bind)?;
    let _ = shutdown.register_wake();
    Ok(Bound {
        acceptor,
        shutdown,
        #[cfg(unix)]
        socket_path: None,
        local: Some(local),
        #[cfg(windows)]
        pipe_name: None,
        tls: Some(tls),
    })
}

/// Start the control server on the runtime. Await the receiver for completion.
///
/// # Errors
/// Returns an error if the runtime cannot start the server.
pub fn start_bound(
    ctx: Ctx,
    control: Arc<dyn SandboxProvider>,
    bound: Bound,
    auth: Option<Secret>,
    limits: SandboxLimits,
) -> Result<futures::channel::oneshot::Receiver<()>, ServeError> {
    let (complete, done) = futures::channel::oneshot::channel();
    foundation_core::valtron::run_background_job(move || {
        serve_bound(&ctx, control, &bound, auth, &limits);
        drop(bound);
        let _ = complete.send(());
    })
    .map_err(|error| ServeError::Start(error.to_string()))?;
    Ok(done)
}

#[cfg(unix)]
use super::unix_socket::remove_original_socket;

/// Binds a Unix domain socket, removes a stale file and sets mode `0600`.
#[cfg(unix)]
fn bind_unix(
    path: &std::path::Path,
    shutdown: Arc<ShutdownSignal>,
    config: &ServeConfig,
) -> Result<Bound, ServeError> {
    use std::os::unix::fs::{FileTypeExt as _, PermissionsExt as _};
    use std::os::unix::net::{UnixListener, UnixStream};

    let length = path.as_os_str().as_encoded_bytes().len();
    if length > config.max_socket_path {
        return Err(ServeError::SocketPathTooLong {
            path: path.display().to_string(),
            max: config.max_socket_path,
        });
    }
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_socket() => match UnixStream::connect(path) {
            Ok(_) => return Err(ServeError::AddressInUse),
            Err(error) if error.kind() == io::ErrorKind::ConnectionRefused => {
                if !remove_original_socket(path, &metadata).map_err(ServeError::Bind)? {
                    return Err(ServeError::AddressInUse);
                }
            }
            Err(error) => return Err(ServeError::Bind(error)),
        },
        Ok(_) => return Err(ServeError::AddressInUse),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(ServeError::Bind(error)),
    }
    let listener = UnixListener::bind(path).map_err(ServeError::Bind)?;
    let metadata = std::fs::symlink_metadata(path).map_err(ServeError::Bind)?;
    if !metadata.file_type().is_socket() {
        return Err(ServeError::AddressInUse);
    }
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
        .map_err(ServeError::Bind)?;
    Ok(Bound {
        acceptor: Arc::new(UnixAcceptor { listener }),
        shutdown,
        socket_path: Some((path.to_path_buf(), metadata)),
        local: None,
        #[cfg(feature = "native-lan")]
        tls: None,
    })
}

/// A Unix domain socket has no listener on a non-Unix host.
#[cfg(not(unix))]
fn bind_unix(
    _path: &std::path::Path,
    _shutdown: Arc<ShutdownSignal>,
    _config: &ServeConfig,
) -> Result<Bound, ServeError> {
    Err(ServeError::Unsupported("a Unix domain socket"))
}

/// Serves `SandboxService` on a bound listener until `shutdown` turns on.
pub fn serve_bound(
    ctx: &Ctx,
    control: Arc<dyn SandboxProvider>,
    bound: &Bound,
    auth: Option<Secret>,
    limits: &SandboxLimits,
) {
    #[cfg(all(unix, feature = "images", feature = "workload-delivery"))]
    let listener_ctx;
    #[cfg(all(unix, feature = "images", feature = "workload-delivery"))]
    let ctx = {
        listener_ctx = ctx.fork();
        drop(listener_ctx.insert(bound.shutdown()));
        &listener_ctx
    };
    #[cfg(feature = "native-lan")]
    if let Some(tls) = &bound.tls {
        let app = tls_app(ctx.clone(), control, tls, limits);
        let mut config = ServerConfig::defaults()
            .with_tls(Arc::clone(&tls.acceptor))
            // `Shutdown` can arrive while a server-streaming response is parked
            // between two chunks. The default drain rule drops the response and
            // cuts the chunked body. Let the response finish within the default
            // 30 s grace (issue #2027). The deadline force-closes it.
            .with_drain_async_on_shutdown(true);
        config.max_body_bytes = limits.max_message_bytes;
        let server = HttpServer::with_config(app, "ewe-sandbox-control", config);
        server.serve_tls_with_acceptor(&*bound.acceptor, &bound.shutdown);
        return;
    }

    let host_identity = ctx
        .get::<crate::host_client::HostIdentity>()
        .map(|identity| identity.as_ref().clone());
    let auth = auth.map(|token| bearer(token, limits));
    #[cfg(unix)]
    let unix_socket = bound.socket_path.is_some();
    #[cfg(not(unix))]
    let unix_socket = false;
    #[cfg(all(
        any(target_os = "linux", target_os = "macos"),
        feature = "workload-delivery"
    ))]
    let local_ctx;
    #[cfg(all(
        any(target_os = "linux", target_os = "macos"),
        feature = "workload-delivery"
    ))]
    let ctx = if unix_socket {
        local_ctx = ctx.fork();
        local_ctx.store(crate::native::workload_receive::WorkloadCaller::Local);
        &local_ctx
    } else {
        ctx
    };
    let app = control_app(ctx, control, auth, host_identity, limits, unix_socket);
    let mut config = ServerConfig::defaults()
        // `Shutdown` can arrive while a server-streaming response is parked
        // between two chunks. The default drain rule drops the response and
        // cuts the chunked body. Let the response finish within the default
        // 30 s grace (issue #2027). The deadline force-closes it.
        .with_drain_async_on_shutdown(true);
    config.max_body_bytes = limits.max_message_bytes;
    let server = HttpServer::with_config(app, "ewe-sandbox-control", config);
    server.serve_with_acceptor(&*bound.acceptor, &bound.shutdown);

    #[cfg(unix)]
    if let Some((path, original)) = &bound.socket_path {
        if let Err(error) = remove_original_socket(path, original) {
            tracing::warn!(%error, path = %path.display(), "cannot remove the control socket");
        }
    }
}

fn bearer(token: Secret, limits: &SandboxLimits) -> Arc<dyn Interceptor> {
    Arc::new(super::rpc_auth::BearerAuth::new(
        token,
        limits.max_error_message,
    ))
}

#[cfg(feature = "native-lan")]
fn tls_app(
    ctx: Ctx,
    control: Arc<dyn SandboxProvider>,
    tls: &TlsControl,
    limits: &SandboxLimits,
) -> HttpApp<Arc<dyn Serve>> {
    use super::enrollment::{procedure as enrollment_procedure, register_sandbox_enrollment};
    use foundation_auth::client_auth::MtlsAuth;
    use foundation_connectrpc_auth::ClientAuthInterceptor;

    #[cfg(all(unix, feature = "native-wireguard"))]
    let (peer_binding, peer_ctx) = (ctx.get::<super::wireguard::WireGuardHost>(), ctx.clone());
    let auth: Arc<dyn Interceptor> = match &tls.access {
        TlsAccess::Bearer(token) => bearer(token.clone(), limits),
        TlsAccess::Managed(server) => {
            let managed = Arc::new(MtlsAuth::new(Arc::clone(server.trust()), &ctx));
            let provider: Arc<dyn foundation_auth::server_credential::ClientAuth> =
                Arc::clone(&managed) as Arc<dyn foundation_auth::server_credential::ClientAuth>;
            #[cfg(all(unix, feature = "native-wireguard"))]
            let provider = match (tls.surface, peer_binding.as_ref()) {
                (TlsSurface::Control, Some(host)) => Arc::new(super::wireguard::RoutedClientAuth {
                    control: managed,
                    host: Arc::clone(host),
                })
                    as Arc<dyn foundation_auth::server_credential::ClientAuth>,
                _ => provider,
            };
            Arc::new(ClientAuthInterceptor::new(provider))
        }
    };
    let mut app = if tls.surface == TlsSurface::Enrollment {
        HttpApp::<Arc<dyn Serve>>::with_ctx(ctx)
    } else {
        control_app(
            &ctx,
            control,
            Some(auth),
            Some(tls.identity.clone()),
            limits,
            false,
        )
    };
    if tls.surface != TlsSurface::Control {
        let TlsAccess::Managed(server) = &tls.access else {
            return app;
        };
        let mut router = Router::new();
        register_sandbox_enrollment(&mut router, Arc::clone(server));
        let enroll: Arc<dyn Serve> = Arc::new(ConnectRpcServe::new(router.into_handler()));
        app.router
            .add_route_any(enrollment_procedure::ENROLL, &enroll);
        #[cfg(all(unix, feature = "native-wireguard"))]
        if tls.surface == TlsSurface::Enrollment {
            if let Some(binding) = peer_binding {
                use super::wireguard::{procedure, register_sandbox_wire_guard};
                let auth = Arc::new(ClientAuthInterceptor::new(Arc::new(MtlsAuth::new(
                    Arc::clone(server.trust()),
                    &peer_ctx,
                ))));
                let mut router = Router::new().with_global_interceptors(vec![auth]);
                register_sandbox_wire_guard(&mut router, binding);
                let binding: Arc<dyn Serve> = Arc::new(ConnectRpcServe::new(router.into_handler()));
                app.router.add_route_any(procedure::BIND_PEER, &binding);
            }
        }
    }
    app
}

fn control_app(
    ctx: &Ctx,
    control: Arc<dyn SandboxProvider>,
    auth: Option<Arc<dyn Interceptor>>,
    host_identity: Option<crate::host_client::HostIdentity>,
    limits: &SandboxLimits,
    unix_socket: bool,
) -> HttpApp<Arc<dyn Serve>> {
    let service = ControlService::new(control, limits.clone())
        .with_log(ctx)
        .with_host_identity(host_identity)
        .with_guest_arch(crate::shared::spec::GuestArch::host());
    #[cfg(feature = "workload-delivery")]
    let service = service.with_workloads(ctx);
    let service = Arc::new(service);
    let mut router = Router::new();
    if let Some(auth) = auth {
        router = router.with_global_interceptors(vec![auth]);
    }
    register_sandbox_service(&mut router, service);
    let serve: Arc<dyn Serve> = Arc::new(ConnectRpcServe::new(router.into_handler()));

    // Pass only the verified host store and listener caller to RPC requests.
    let request_ctx = ctx.with_empty_map();
    if let Ok(store) = super::storage::NativeDeploymentStore::from_ctx(ctx) {
        drop(request_ctx.insert(store));
    }
    if unix_socket {
        request_ctx.store(crate::shared::control::BackgroundExecCaller::verified(
            "native-local".into(),
        ));
    }
    let mut app = HttpApp::<Arc<dyn Serve>>::with_context(request_ctx);
    for path in [
        procedure::PROBE,
        procedure::CREATE,
        procedure::WORKLOAD_PREFLIGHT,
        procedure::WORKLOAD_UPLOAD,
        procedure::WORKLOAD_STAGE,
        procedure::WORKLOAD_ACTIVATE,
        procedure::WORKLOAD_STATUS,
        procedure::TASK_HISTORY_SYNC,
        procedure::TASK_HISTORY_LIST,
        procedure::TASK_HISTORY_RECOVER,
        procedure::TASK_HISTORY_RELEASE,
        procedure::WORKLOAD_FETCH,
        procedure::IMAGE_BUILD,
        procedure::IMAGE_BUILD_RESULT,
        procedure::IMAGE_BUILD_CANCEL,
        procedure::GET,
        procedure::LIST,
        procedure::STOP,
        procedure::KILL,
        procedure::EXEC,
        procedure::EXEC_RESULT,
        procedure::EXEC_INPUT,
        procedure::EXEC_SIGNAL,
        procedure::FILE_WRITE_BEGIN,
        procedure::FILE_WRITE_CHUNK,
        procedure::FILE_WRITE_COMMIT,
        procedure::FILE_WRITE_ABORT,
        procedure::FILE_READ,
        procedure::UNPACK_BEGIN,
        procedure::UNPACK_CHUNK,
        procedure::UNPACK_COMMIT,
        procedure::UNPACK_ABORT,
    ] {
        app.router.add_route_any(path, &serve);
    }

    app
}

/// Binds and serves `SandboxService` with the default configuration.
///
/// # Errors
/// The errors of [`bind_control`].
pub fn serve_control(
    ctx: &Ctx,
    control: Arc<dyn SandboxProvider>,
    listen: &ListenAddress,
    auth: Option<Secret>,
    shutdown: Arc<ShutdownSignal>,
) -> Result<(), ServeError> {
    serve_control_with(
        ctx,
        control,
        listen,
        auth,
        shutdown,
        &ServeConfig::default(),
    )
}

/// Binds and serves `SandboxService` with the given configuration.
///
/// # Errors
/// The errors of [`bind_control`].
pub fn serve_control_with(
    ctx: &Ctx,
    control: Arc<dyn SandboxProvider>,
    listen: &ListenAddress,
    auth: Option<Secret>,
    shutdown: Arc<ShutdownSignal>,
    config: &ServeConfig,
) -> Result<(), ServeError> {
    let bound = bind_control(listen, shutdown, config)?;
    serve_bound(ctx, control, &bound, auth, &config.limits);
    Ok(())
}

#[cfg(all(target_os = "linux", feature = "workload-delivery"))]
fn unix_peer_user(stream: &std::os::unix::net::UnixStream) -> io::Result<libc::uid_t> {
    use std::os::fd::AsRawFd as _;

    let mut credentials = std::mem::MaybeUninit::<libc::ucred>::uninit();
    let mut size = libc::socklen_t::try_from(std::mem::size_of::<libc::ucred>())
        .expect("the peer credential record fits socklen_t");
    // The stream owns the descriptor and the kernel writes to the supplied record.
    let status = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            credentials.as_mut_ptr().cast(),
            &raw mut size,
        )
    };
    if status < 0 {
        return Err(io::Error::last_os_error());
    }
    if size as usize != std::mem::size_of::<libc::ucred>() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "incomplete Unix peer credentials",
        ));
    }
    // The successful call returned one complete credential record.
    Ok(unsafe { credentials.assume_init() }.uid)
}

#[cfg(all(target_os = "macos", feature = "workload-delivery"))]
fn unix_peer_user(stream: &std::os::unix::net::UnixStream) -> io::Result<libc::uid_t> {
    use std::os::fd::AsRawFd as _;

    let mut uid = 0;
    let mut gid = 0;
    // The stream owns the descriptor and the kernel writes both account numbers.
    if unsafe { libc::getpeereid(stream.as_raw_fd(), &raw mut uid, &raw mut gid) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(uid)
}

/// The acceptor of a Unix domain socket.
#[cfg(unix)]
struct UnixAcceptor {
    listener: std::os::unix::net::UnixListener,
}

#[cfg(unix)]
impl Acceptor for UnixAcceptor {
    fn accept_connection(&self) -> io::Result<(Connection, SocketAddr)> {
        use std::os::fd::AsRawFd as _;
        let (stream, _address) = self.listener.accept()?;
        let _ = &self.listener.as_raw_fd();
        #[cfg(all(
            any(target_os = "linux", target_os = "macos"),
            feature = "workload-delivery"
        ))]
        if unix_peer_user(&stream)? != unsafe { libc::geteuid() } {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "control socket requires the server account",
            ));
        }
        Ok((Connection::Unix(stream), placeholder_address()))
    }

    fn set_nonblocking(&self, nonblocking: bool) -> io::Result<()> {
        self.listener.set_nonblocking(nonblocking)
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "a Unix domain socket has no Internet address",
        ))
    }

    fn raw_fd(&self) -> Option<std::os::fd::RawFd> {
        use std::os::fd::AsRawFd as _;
        Some(self.listener.as_raw_fd())
    }
}

/// An address for a transport that has none.
#[cfg(unix)]
fn placeholder_address() -> SocketAddr {
    SocketAddr::from(([0, 0, 0, 0], 0))
}

/// Claims and binds the Windows private control endpoint.
///
/// # Errors
/// Returns a Windows error if the pipe name is occupied or cannot be secured.
#[cfg(windows)]
pub fn bind_control_pipe(
    name: super::windows_pipe::WindowsPipeName,
    shutdown: Arc<ShutdownSignal>,
    config: &ServeConfig,
) -> Result<Bound, ServeError> {
    use foundation_nativeapis::native::windows_pipe::PrivatePipeListener;

    let listener = PrivatePipeListener::bind(name.clone(), config.limits.chunk_bytes)
        .map_err(ServeError::Bind)?;
    Ok(Bound {
        acceptor: Arc::new(super::windows_pipe::PipeAcceptor(listener)),
        shutdown,
        local: None,
        pipe_name: Some(name),
        #[cfg(feature = "native-lan")]
        tls: None,
    })
}
