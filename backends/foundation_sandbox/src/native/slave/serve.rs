//! The listeners and the HTTP/1.1 Connect server.

use std::io;
use std::net::SocketAddr;
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::fs::FileTypeExt as _;
use std::os::unix::net::UnixListener;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use foundation_connectrpc::{ConnectRpcServe, Router};
use foundation_context::Ctx;
use foundation_http::native::serve::Serve;
use foundation_http::native::server::{HttpServer, ServerConfig};
use foundation_http::shared::app::HttpApp;
use foundation_http::ShutdownSignal;
use foundation_netio::native::connection::{Acceptor, Connection};

#[cfg(feature = "control")]
use crate::shared::control::service::ControlService;
use crate::shared::limits::SandboxLimits;
#[cfg(feature = "control")]
use crate::shared::rpc::sandbox::{procedure as control_procedure, register_sandbox_service};
use crate::shared::rpc::slave::{procedure, register_slave_service};

use super::Slave;
use crate::native::unix_socket::remove_original_socket;

/// The address of the slave listener.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListenAddr {
    /// A vsock port of the guest.
    Vsock {
        /// The port.
        port: u32,
    },
    /// A Unix domain socket path.
    Unix {
        /// The path.
        path: PathBuf,
    },
    /// A Transmission Control Protocol (TCP) address.
    Tcp {
        /// The address.
        addr: SocketAddr,
    },
}

/// A bound listener, ready to serve.
pub struct Bound {
    acceptor: Arc<dyn Acceptor>,
    shutdown: Arc<ShutdownSignal>,
    /// The socket file of a Unix listener, removed after the server stops.
    socket_path: Option<(PathBuf, std::fs::Metadata)>,
}

impl Bound {
    /// The signal that stops the server.
    #[must_use]
    pub fn shutdown(&self) -> Arc<ShutdownSignal> {
        Arc::clone(&self.shutdown)
    }
}

/// The mode of the slave socket when the caller names none.
pub const DEFAULT_SOCKET_MODE: u32 = 0o600;

/// Binds a listener of one kind with the default socket mode.
///
/// # Errors
/// The operating system error of the bind, listen or socket-file call.
pub fn bind(address: &ListenAddr, shutdown: Arc<ShutdownSignal>) -> io::Result<Bound> {
    bind_with_mode(address, shutdown, DEFAULT_SOCKET_MODE)
}

/// Binds a listener of one kind. `shutdown` is the signal that stops the
/// server; the slave holds the same value. `socket_mode` is the mode of the
/// Unix domain socket file, and it has no meaning for the other kinds.
///
/// # Errors
/// The operating system error of the bind, listen or socket-file call.
pub fn bind_with_mode(
    address: &ListenAddr,
    shutdown: Arc<ShutdownSignal>,
    socket_mode: u32,
) -> io::Result<Bound> {
    // The server parks its accept loop on the shared reactor; the signal wakes
    // it at once instead of after the poll time.
    let _ = shutdown.register_wake();
    let (acceptor, socket_path): (Arc<dyn Acceptor>, _) = match address {
        ListenAddr::Unix { path } => {
            let listener = UnixListener::bind(path)?;
            let original = std::fs::symlink_metadata(path)?;
            if !original.file_type().is_socket() {
                return Err(io::Error::new(
                    io::ErrorKind::AddrInUse,
                    "the guest socket path changed",
                ));
            }
            if let Err(error) = super::sys::set_mode(path, socket_mode) {
                if let Err(cleanup) = remove_original_socket(path, &original) {
                    tracing::warn!(%cleanup, "cannot remove the guest Unix socket after a bind error");
                }
                return Err(error);
            }
            (
                Arc::new(UnixAcceptor { listener }),
                Some((path.clone(), original)),
            )
        }
        ListenAddr::Tcp { addr } => (
            Arc::new(TcpAcceptor {
                listener: std::net::TcpListener::bind(addr)?,
            }),
            None,
        ),
        ListenAddr::Vsock { port } => (Arc::new(VsockAcceptor::bind(*port)?), None),
    };
    Ok(Bound {
        acceptor,
        shutdown,
        socket_path,
    })
}

/// Serves the slave service until the shutdown signal turns on.
pub fn serve(bound: &Bound, ctx: Ctx, slave: &Arc<Slave>) {
    let mut router = Router::new();
    if let Some(identity) = ctx.get::<super::SlaveIdentity>() {
        let auth = crate::native::rpc_auth::BearerAuth::new(
            identity.token.clone(),
            SandboxLimits::default().max_error_message,
        )
        .with_slave_name(identity.name.clone());
        router = router.with_global_interceptors(vec![Arc::new(auth)]);
    }
    register_slave_service(&mut router, Arc::clone(slave));
    // A slave with the control role serves `SandboxService` on the same
    // listener (feature 11, invariant I4). Without `--control` the control
    // paths answer `NotFound`, because the router has no handler for them.
    #[cfg(feature = "control")]
    {
        let provider = slave.control().unwrap_or_else(|| {
            Arc::new(crate::shared::control::DisabledControl)
                as Arc<dyn crate::shared::control::SandboxProvider>
        });
        let service = Arc::new(ControlService::new(provider, SandboxLimits::default()));
        register_sandbox_service(&mut router, service);
    }
    #[cfg(feature = "guest-services")]
    let guest_services = ctx.get::<super::services::GuestServices>();
    #[cfg(feature = "guest-services")]
    if let Some(services) = &guest_services {
        crate::shared::rpc::guest_services::register_guest_service_route(
            &mut router,
            Arc::new(super::service_route::ServiceRoute::new(
                Arc::clone(services),
                SandboxLimits::default(),
            )),
        );
    }
    let serve: Arc<dyn Serve> = Arc::new(ConnectRpcServe::new(router.into_handler()));

    let mut app = HttpApp::<Arc<dyn Serve>>::with_ctx(ctx);
    for path in [
        procedure::INFO,
        procedure::PREPARE,
        procedure::EXEC,
        procedure::START_WORKLOAD_PROGRAM,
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
        procedure::SHUTDOWN,
    ] {
        app.router.add_route_any(path, &serve);
    }
    #[cfg(feature = "control")]
    for path in [
        control_procedure::PROBE,
        control_procedure::CREATE,
        control_procedure::GET,
        control_procedure::LIST,
        control_procedure::STOP,
        control_procedure::KILL,
        control_procedure::EXEC,
        control_procedure::EXEC_INPUT,
        control_procedure::EXEC_SIGNAL,
        control_procedure::FILE_WRITE_BEGIN,
        control_procedure::FILE_WRITE_CHUNK,
        control_procedure::FILE_WRITE_COMMIT,
        control_procedure::FILE_WRITE_ABORT,
        control_procedure::FILE_READ,
        control_procedure::UNPACK_BEGIN,
        control_procedure::UNPACK_CHUNK,
        control_procedure::UNPACK_COMMIT,
        control_procedure::UNPACK_ABORT,
    ] {
        app.router.add_route_any(path, &serve);
    }

    #[cfg(feature = "guest-services")]
    if guest_services.is_some() {
        app.router
            .add_route_any(crate::shared::rpc::guest_services::procedure::FETCH, &serve);
    }

    let mut config = ServerConfig::defaults();
    // The HTTP/1.1 server is bound before `Prepare`, so it uses the default
    // message limit. The service rejects a body above the limit of `Prepare`.
    config.max_body_bytes = SandboxLimits::default().max_message_bytes;
    let server = HttpServer::with_config(app, "ewe-slave", config);
    server.serve_with_acceptor(&*bound.acceptor, &bound.shutdown);

    if let Some((path, original)) = &bound.socket_path {
        if let Err(error) = remove_original_socket(path, original) {
            tracing::warn!(%error, "cannot remove the guest Unix socket");
        }
    }
}

/// The acceptor of a Unix domain socket.
struct UnixAcceptor {
    listener: UnixListener,
}

impl Acceptor for UnixAcceptor {
    fn accept_connection(&self) -> io::Result<(Connection, SocketAddr)> {
        let (stream, _address) = self.listener.accept()?;
        // The HTTP server expects a non-blocking connection. A blocking read
        // would wait in a valtron worker thread, so idle keep-alive
        // connections would hold the pool (issue #1457).
        stream.set_nonblocking(true)?;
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
        Some(self.listener.as_raw_fd())
    }
}

/// The acceptor of a Transmission Control Protocol (TCP) listener.
struct TcpAcceptor {
    listener: std::net::TcpListener,
}

impl Acceptor for TcpAcceptor {
    fn accept_connection(&self) -> io::Result<(Connection, SocketAddr)> {
        let (stream, address) = self.listener.accept()?;
        // The HTTP server expects a non-blocking connection. A blocking read
        // would wait in a valtron worker thread, so idle keep-alive
        // connections would hold the pool (issue #1457).
        stream.set_nonblocking(true)?;
        Ok((Connection::Tcp(stream), address))
    }

    fn set_nonblocking(&self, nonblocking: bool) -> io::Result<()> {
        self.listener.set_nonblocking(nonblocking)
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    fn raw_fd(&self) -> Option<std::os::fd::RawFd> {
        Some(self.listener.as_raw_fd())
    }
}

/// The number of connections that the kernel queues for a vsock listener
/// before an accept. 128 bounds the queue and costs little memory; the kernel
/// caps it at `somaxconn`.
const VSOCK_BACKLOG: i32 = 128;

/// The acceptor of an `AF_VSOCK` port.
struct VsockAcceptor {
    socket: OwnedFd,
    /// Counts the empty polls, so the console can show that the accept loop is
    /// still running when a later connection does not arrive (issue #1457).
    polls: AtomicUsize,
}

impl VsockAcceptor {
    /// Binds `VMADDR_CID_ANY` and `port`.
    ///
    /// # Errors
    /// The operating system error of the socket, bind or listen call.
    fn bind(port: u32) -> io::Result<Self> {
        Ok(Self {
            socket: super::sys::vsock_listen(port, VSOCK_BACKLOG)?,
            polls: AtomicUsize::new(0),
        })
    }
}

impl Acceptor for VsockAcceptor {
    fn accept_connection(&self) -> io::Result<(Connection, SocketAddr)> {
        match super::sys::accept_stream(self.socket.as_raw_fd()) {
            Ok(stream) => {
                // The guest console shows each accepted connection, so an
                // end-to-end test can name the side that did not answer a
                // second call (issue #1457).
                eprintln!("agent_sandbox slave: vsock connection accepted");
                Ok((Connection::from_stream_fd(stream), placeholder_address()))
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                let polls = self.polls.fetch_add(1, Ordering::Relaxed);
                if polls.is_multiple_of(100) {
                    eprintln!("agent_sandbox slave: vsock accept loop waiting (poll {polls})");
                }
                Err(error)
            }
            Err(error) => Err(error),
        }
    }

    fn set_nonblocking(&self, nonblocking: bool) -> io::Result<()> {
        super::sys::set_nonblocking_mode(self.socket.as_raw_fd(), nonblocking)
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "a vsock socket has no Internet address",
        ))
    }

    fn raw_fd(&self) -> Option<std::os::fd::RawFd> {
        Some(self.socket.as_raw_fd())
    }
}

/// An address for a transport that has none. The server uses it for its log
/// line only.
fn placeholder_address() -> SocketAddr {
    SocketAddr::from(([0, 0, 0, 0], 0))
}
