//! Native server host mounting `ConnectRPC` and plain HTTP/JSON on `foundation_http`.

use crate::core::config::PromiseServerError;
use crate::core::rpc::promise_router;
use crate::core::server::PromiseServer;
use crate::http::{PromiseJsonRouter, HTTP_JSON_ROUTES};
use crate::proto::v1::promise_service::procedure;
use buffa::bytes::Bytes;
use foundation_connectrpc::{ConnectRpcServe, ConnectRpcServeH2};
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::PromiseStore;
use foundation_core::valtron::{PipeReceiver, PipeSender};
use foundation_http::native::app::ServerApp;
use foundation_http::native::serve::{BoxFuture, Connection, H2Serve, Serve};
use foundation_http::native::server::{HttpServer, ServerConfig};
use foundation_http::native::writer::{render_head, write_response, ResponseWriter, WriterConfig};
use foundation_http::shared::app::HttpApp;
use foundation_http::{
    ConnectionResult, SendSafeBody, ShutdownSignal, SimpleHeader, SimpleIncomingRequest,
};
use foundation_netio::http2::types::{H2Frame, H2IncomingFrame, SimpleIncomingRequestHeader};
use std::io;
use std::net::{SocketAddr, TcpListener};
use std::sync::Arc;
use std::thread::JoinHandle;

#[cfg(feature = "h3")]
use foundation_connectrpc::native::h3_serve::ConnectRpcServeH3;
#[cfg(feature = "h3")]
use foundation_http::native::serve::H3Serve;
#[cfg(feature = "h3")]
use foundation_http::native::server::serve_h3;

const PROMISE_PROCEDURES: &[&str] = &[
    procedure::CREATE_PROMISE,
    procedure::CREATE_TASK,
    procedure::GET_BY_ID,
    procedure::GET_BY_NAME,
    procedure::LOCK_TASK,
    procedure::HEARTBEAT_TASK,
    procedure::UNLOCK_TASK,
    procedure::EXPIRE_LEASE,
    procedure::SETTLE_PROMISE,
    procedure::SETTLE_TASK,
    procedure::CANCEL_PROMISE,
    procedure::EXPIRE_DEADLINE,
    procedure::UPDATE_DOCUMENT,
    procedure::LIST_AUDIT_EVENTS,
    procedure::REGISTER_WORKER,
    procedure::LIST_WORKER_CAPABILITIES,
    procedure::POLL_PENDING_TASK,
    procedure::WATCH_PROMISE,
];

/// Protocol listener selection for [`PromiseNativeServer`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeProtocolMode {
    /// HTTP/1.1 listener only.
    Http1,
    /// HTTP/2 listener only.
    Http2,
    /// HTTP/3 listener over User Datagram Protocol (UDP) only.
    #[cfg(feature = "h3")]
    Http3,
    /// HTTP/1.1 and HTTP/2 listeners.
    Both,
    /// HTTP/1.1, HTTP/2, and HTTP/3 listeners.
    #[cfg(feature = "h3")]
    Any,
}

/// Listener configuration for [`PromiseNativeServer`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromiseNativeServerConfig {
    /// Bind address for Transmission Control Protocol (TCP) listeners.
    pub bind_addr: SocketAddr,
    /// Optional bind address for the User Datagram Protocol (UDP) HTTP/3 listener.
    #[cfg(feature = "h3")]
    pub udp_bind_addr: Option<SocketAddr>,
    /// PEM-encoded TLS certificate chain for HTTP/3 QUIC connections.
    #[cfg(feature = "h3")]
    pub tls_cert_pem: Option<Vec<u8>>,
    /// PEM-encoded TLS private key for HTTP/3 QUIC connections.
    #[cfg(feature = "h3")]
    pub tls_key_pem: Option<Vec<u8>>,
    /// Protocol mode to serve.
    pub protocol: NativeProtocolMode,
}

impl PromiseNativeServerConfig {
    /// Builds a configuration bound to `bind_addr` with `protocol`.
    #[must_use]
    pub const fn new(bind_addr: SocketAddr, protocol: NativeProtocolMode) -> Self {
        Self {
            bind_addr,
            #[cfg(feature = "h3")]
            udp_bind_addr: None,
            #[cfg(feature = "h3")]
            tls_cert_pem: None,
            #[cfg(feature = "h3")]
            tls_key_pem: None,
            protocol,
        }
    }

    /// Sets the UDP bind address for the HTTP/3 listener.
    #[cfg(feature = "h3")]
    #[must_use]
    pub const fn with_udp_bind_addr(mut self, addr: SocketAddr) -> Self {
        self.udp_bind_addr = Some(addr);
        self
    }

    /// Sets the PEM-encoded TLS certificate and private key for HTTP/3.
    #[cfg(feature = "h3")]
    #[must_use]
    pub fn with_tls_pem(mut self, cert_pem: Vec<u8>, key_pem: Vec<u8>) -> Self {
        self.tls_cert_pem = Some(cert_pem);
        self.tls_key_pem = Some(key_pem);
        self
    }
}

/// Running handle returned by [`PromiseNativeServer::start`].
pub struct PromiseNativeServerHandle {
    tcp_addr: SocketAddr,
    #[cfg(feature = "h3")]
    udp_addr: Option<SocketAddr>,
    shutdown: Arc<ShutdownSignal>,
    tcp_thread: Option<JoinHandle<()>>,
}

impl PromiseNativeServerHandle {
    /// Returns the bound Transmission Control Protocol (TCP) socket address.
    #[must_use]
    pub const fn tcp_addr(&self) -> SocketAddr {
        self.tcp_addr
    }

    /// Returns the bound User Datagram Protocol (UDP) socket address when HTTP/3 is active.
    #[cfg(feature = "h3")]
    #[must_use]
    pub const fn udp_addr(&self) -> Option<SocketAddr> {
        self.udp_addr
    }

    /// Stops all listeners cleanly.
    pub fn shutdown(mut self) {
        self.shutdown.turn_on();
        if let Some(handle) = self.tcp_thread.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for PromiseNativeServerHandle {
    fn drop(&mut self) {
        self.shutdown.turn_on();
    }
}

struct JsonServeAdapter<S: PromiseStore + 'static> {
    router: Arc<PromiseJsonRouter<S>>,
}

impl<S: PromiseStore + 'static> Serve for JsonServeAdapter<S> {
    fn serve(&self, ctx: Ctx, req: SimpleIncomingRequest, conn: Connection) -> ConnectionResult {
        let router = Arc::clone(&self.router);
        let method = req.method.to_string();
        let path = req.request_uri.path().to_owned();
        let query = req.request_uri.query();
        let body_bytes: Vec<u8> = match req.body {
            Some(SendSafeBody::Bytes(bytes)) => bytes,
            Some(SendSafeBody::Text(text)) => text.into_bytes(),
            _ => Vec::new(),
        };

        ConnectionResult::Async(Box::pin(async move {
            let resp = router
                .handle_request(&method, &path, query.as_deref(), &body_bytes)
                .await;
            let headers = [
                (SimpleHeader::CONTENT_TYPE, resp.content_type),
                (SimpleHeader::CONNECTION, String::from("close")),
            ];
            let Ok(head) = render_head(resp.status, &headers, resp.body.len()) else {
                return foundation_http::ServeOutcome::Close(None);
            };
            let writer = ResponseWriter::new(conn, WriterConfig::default(), ctx);
            write_response(writer, head, resp.body).await
        }))
    }
}

struct JsonH2ServeAdapter<S: PromiseStore + 'static> {
    router: Arc<PromiseJsonRouter<S>>,
}

impl<S: PromiseStore + 'static> H2Serve for JsonH2ServeAdapter<S> {
    fn serve_h2(
        &self,
        _ctx: Ctx,
        header: SimpleIncomingRequestHeader,
        body: PipeReceiver<H2IncomingFrame>,
        tx: PipeSender<H2Frame>,
    ) -> BoxFuture<'static, io::Result<()>> {
        let router = Arc::clone(&self.router);
        Box::pin(async move {
            let method = header.method.to_string();
            let (path, query) = match header.path.split_once('?') {
                Some((p, q)) => (p.to_owned(), Some(q.to_owned())),
                None => (header.path.clone(), None),
            };
            let max_bytes = router.server().config().max_json_body_bytes;

            let mut collected = Vec::new();
            let mut oversized = false;
            while let Some(frame) = body.receive().await {
                match frame {
                    H2IncomingFrame::Data(chunk) => {
                        if collected.len().saturating_add(chunk.len()) > max_bytes {
                            oversized = true;
                        } else {
                            collected.extend_from_slice(&chunk);
                        }
                    }
                    H2IncomingFrame::Reset(_) => return Ok(()),
                }
            }

            let resp = if oversized {
                router
                    .handle_request(&method, &path, query.as_deref(), &vec![0u8; max_bytes + 1])
                    .await
            } else {
                router
                    .handle_request(&method, &path, query.as_deref(), &collected)
                    .await
            };

            let headers = vec![(
                Bytes::from_static(b"content-type"),
                Bytes::from(resp.content_type),
            )];
            let has_body = !resp.body.is_empty();
            let _ = tx
                .send(H2Frame::Headers {
                    status: resp.status,
                    headers,
                    end_stream: !has_body,
                })
                .await;
            if has_body {
                let _ = tx
                    .send(H2Frame::Data {
                        payload: Bytes::from(resp.body),
                        end_stream: true,
                    })
                    .await;
            }
            Ok(())
        })
    }
}

fn build_h1_app<S: PromiseStore + 'static>(
    server: &Arc<PromiseServer<S>>,
) -> HttpApp<Arc<dyn Serve>> {
    let rpc: Arc<dyn Serve> = Arc::new(ConnectRpcServe::from_arc(Arc::new(
        promise_router(Arc::clone(server)).into_handler(),
    )));
    let json: Arc<dyn Serve> = Arc::new(JsonServeAdapter {
        router: Arc::new(PromiseJsonRouter::new(Arc::clone(server))),
    });
    let mut app = HttpApp::new_serve();
    for path in PROMISE_PROCEDURES {
        app.router.add_route_any(path, &rpc);
    }
    for path in HTTP_JSON_ROUTES {
        app.router.add_route_any(path, &json);
    }
    app
}

fn build_h2_app<S: PromiseStore + 'static>(
    server: &Arc<PromiseServer<S>>,
) -> HttpApp<Arc<dyn H2Serve>> {
    let rpc: Arc<dyn H2Serve> = Arc::new(ConnectRpcServeH2::new(
        promise_router(Arc::clone(server)).into_handler(),
    ));
    let json: Arc<dyn H2Serve> = Arc::new(JsonH2ServeAdapter {
        router: Arc::new(PromiseJsonRouter::new(Arc::clone(server))),
    });
    let mut app = HttpApp::new_h2_serve();
    for path in PROMISE_PROCEDURES {
        app.route_any_h2(path, Arc::clone(&rpc));
    }
    for path in HTTP_JSON_ROUTES {
        app.route_any_h2(path, Arc::clone(&json));
    }
    app
}

#[cfg(feature = "h3")]
fn start_h3_listener<S: PromiseStore + 'static>(
    server: &Arc<PromiseServer<S>>,
    config: &PromiseNativeServerConfig,
    shutdown: &Arc<ShutdownSignal>,
) -> Result<SocketAddr, PromiseServerError> {
    let cert_pem = config.tls_cert_pem.as_deref().ok_or_else(|| {
        PromiseServerError::InvalidRequest(String::from("HTTP/3 requires tls_cert_pem"))
    })?;
    let key_pem = config.tls_key_pem.as_deref().ok_or_else(|| {
        PromiseServerError::InvalidRequest(String::from("HTTP/3 requires tls_key_pem"))
    })?;
    let udp_bind = config.udp_bind_addr.unwrap_or(config.bind_addr);
    let rpc: Arc<dyn H3Serve> = Arc::new(ConnectRpcServeH3::new(
        promise_router(Arc::clone(server)).into_handler(),
    ));
    let mut h3_app = HttpApp::new_h3_serve();
    h3_app.route_any_h3("/*", rpc);
    serve_h3(
        udp_bind,
        cert_pem,
        key_pem,
        Arc::new(h3_app),
        Arc::clone(shutdown),
    )
    .map_err(|err| {
        PromiseServerError::InvalidRequest(format!("failed to start HTTP/3 listener: {err}"))
    })
}

fn spawn_tcp_server(
    app: ServerApp,
    bind_addr: SocketAddr,
    server_config: ServerConfig,
    shutdown: &Arc<ShutdownSignal>,
) -> Result<(SocketAddr, JoinHandle<()>), PromiseServerError> {
    let listener = TcpListener::bind(bind_addr).map_err(|err| {
        PromiseServerError::InvalidRequest(format!(
            "failed to bind TCP listener {bind_addr}: {err}"
        ))
    })?;
    let local_addr = listener.local_addr().map_err(|err| {
        PromiseServerError::InvalidRequest(format!("failed to read TCP local_addr: {err}"))
    })?;
    let http_server = HttpServer::from_app_with_config(app, &local_addr.to_string(), server_config);
    let signal = Arc::clone(shutdown);
    let handle = std::thread::Builder::new()
        .name(format!("promise-http {local_addr}"))
        .spawn(move || {
            http_server.serve_with_listener(&listener, &signal);
        })
        .map_err(|err| {
            PromiseServerError::InvalidRequest(format!("failed to spawn TCP server thread: {err}"))
        })?;
    Ok((local_addr, handle))
}

/// Native multi-protocol server host for [`PromiseServer`].
pub struct PromiseNativeServer;

impl PromiseNativeServer {
    /// Starts the configured native listeners backed by `server`.
    ///
    /// # Errors
    ///
    /// Returns [`PromiseServerError`] when socket binding or server initialization fails.
    #[allow(clippy::needless_pass_by_value)]
    pub fn start<S: PromiseStore + 'static>(
        server: Arc<PromiseServer<S>>,
        config: PromiseNativeServerConfig,
    ) -> Result<PromiseNativeServerHandle, PromiseServerError> {
        let shutdown = Arc::new(ShutdownSignal::new());

        match config.protocol {
            NativeProtocolMode::Http1 => {
                let app = ServerApp::http1(build_h1_app(&server));
                let (tcp_addr, thread) =
                    spawn_tcp_server(app, config.bind_addr, ServerConfig::default(), &shutdown)?;
                Ok(PromiseNativeServerHandle {
                    tcp_addr,
                    #[cfg(feature = "h3")]
                    udp_addr: None,
                    shutdown,
                    tcp_thread: Some(thread),
                })
            }
            NativeProtocolMode::Http2 => {
                let app = ServerApp::http2(build_h2_app(&server));
                let (tcp_addr, thread) =
                    spawn_tcp_server(app, config.bind_addr, ServerConfig::default(), &shutdown)?;
                Ok(PromiseNativeServerHandle {
                    tcp_addr,
                    #[cfg(feature = "h3")]
                    udp_addr: None,
                    shutdown,
                    tcp_thread: Some(thread),
                })
            }
            NativeProtocolMode::Both => {
                let app = ServerApp::both(build_h1_app(&server), build_h2_app(&server));
                let (tcp_addr, thread) =
                    spawn_tcp_server(app, config.bind_addr, ServerConfig::default(), &shutdown)?;
                Ok(PromiseNativeServerHandle {
                    tcp_addr,
                    #[cfg(feature = "h3")]
                    udp_addr: None,
                    shutdown,
                    tcp_thread: Some(thread),
                })
            }
            #[cfg(feature = "h3")]
            NativeProtocolMode::Http3 => {
                let udp_addr = start_h3_listener(&server, &config, &shutdown)?;
                Ok(PromiseNativeServerHandle {
                    tcp_addr: udp_addr,
                    udp_addr: Some(udp_addr),
                    shutdown,
                    tcp_thread: None,
                })
            }
            #[cfg(feature = "h3")]
            NativeProtocolMode::Any => {
                let udp_addr = start_h3_listener(&server, &config, &shutdown)?;
                let app = ServerApp::both(build_h1_app(&server), build_h2_app(&server));
                let server_cfg = ServerConfig::default().with_alt_svc_h3(udp_addr.port());
                let (tcp_addr, thread) =
                    spawn_tcp_server(app, config.bind_addr, server_cfg, &shutdown)?;
                Ok(PromiseNativeServerHandle {
                    tcp_addr,
                    udp_addr: Some(udp_addr),
                    shutdown,
                    tcp_thread: Some(thread),
                })
            }
        }
    }
}
