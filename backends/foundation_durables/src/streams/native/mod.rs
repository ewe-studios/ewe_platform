//! Native multi-protocol Durable Streams server host.
//!
//! Mounts `DurableHandler`, `DurableWsHandler`, and `ConnectRpcAdapter` over one shared
//! [`DurableService`].

pub use crate::promises::native::NativeProtocolMode;

use crate::streams::core::{
    handle_stream_http_request_with_authz, DurableLimits, DurableService, DurableStream,
    DurableStreamVfs, InMemoryStreamGuardAuditRecorder, MemoryVfs, SqlExecutor, SqlVfs,
    StreamBackendKind, StreamGuardAuditRecorder, StreamHostError, StreamHttpRequest,
    StreamServerConfig,
};
use buffa::bytes::Bytes;
use foundation_auth::Authorizer;
use foundation_connectrpc::shared::durable::proto::v1::durable_stream_service::procedure;
use foundation_connectrpc::shared::durable::{durable_stream_router, ConnectRpcAdapter};
use foundation_connectrpc::{ConnectRpcServe, ConnectRpcServeH2};
use foundation_context::Ctx;
use foundation_core::valtron::{PipeReceiver, PipeSender, StreamExt};
use foundation_http::native::app::ServerApp;
use foundation_http::native::durable::{
    dispatch as durable_dispatch, error_response as durable_error_response, stream_name_from_path,
    DurableHandler, DurableHttpConfig, DurableRequest,
};
use foundation_http::native::durable_ws::{DurableWsConfig, DurableWsHandler};
use foundation_http::native::serve::{BoxFuture, Connection, H2Serve, Serve, ServeFactory};
use foundation_http::native::server::{HttpServer, ServerConfig};
use foundation_http::native::writer::{render_head, write_response, ResponseWriter, WriterConfig};
use foundation_http::shared::app::HttpApp;
use foundation_http::{
    ConnectionResult, ServeOutcome, ShutdownSignal, SimpleHeader, SimpleIncomingRequest,
    SimpleMethod,
};
use foundation_netio::http2::types::{H2Frame, H2IncomingFrame, SimpleIncomingRequestHeader};
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener};
use std::sync::Arc;
use std::thread::JoinHandle;

#[cfg(feature = "h3")]
use foundation_connectrpc::native::h3_serve::ConnectRpcServeH3;
#[cfg(feature = "h3")]
use foundation_http::native::serve::H3Serve;
#[cfg(feature = "h3")]
use foundation_http::native::server::serve_h3;

const STREAM_PROCEDURES: &[&str] = &[
    procedure::CREATE,
    procedure::APPEND,
    procedure::READ,
    procedure::SUBSCRIBE,
    procedure::HEAD,
    procedure::CLOSE,
    procedure::DELETE,
    procedure::FORK,
];

/// Listener and protocol configuration for [`NativeStreamServer`].
#[derive(Clone, Debug)]
pub struct NativeStreamServerConfig {
    /// Bind address for Transmission Control Protocol (TCP) listeners.
    pub bind_addr: SocketAddr,
    /// Optional bind address for the User Datagram Protocol (UDP) HTTP/3 listener.
    #[cfg(feature = "h3")]
    pub udp_bind_addr: Option<SocketAddr>,
    /// Privacy-Enhanced Mail (PEM) Transport Layer Security (TLS) certificate chain for HTTP/3.
    #[cfg(feature = "h3")]
    pub tls_cert_pem: Option<Vec<u8>>,
    /// PEM-encoded TLS private key for HTTP/3.
    #[cfg(feature = "h3")]
    pub tls_key_pem: Option<Vec<u8>>,
    /// Protocol listener mode (`Http1`, `Http2`, `Both`, or `Http3` / `Any` with `h3`).
    pub protocol: NativeProtocolMode,
    /// Shared stream server configuration.
    pub stream: StreamServerConfig,
    /// Native HTTP adapter discard limits.
    pub http: DurableHttpConfig,
    /// Native WebSocket (WS) adapter frame limits.
    pub ws: DurableWsConfig,
}

impl Default for NativeStreamServerConfig {
    fn default() -> Self {
        Self {
            bind_addr: SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0),
            #[cfg(feature = "h3")]
            udp_bind_addr: None,
            #[cfg(feature = "h3")]
            tls_cert_pem: None,
            #[cfg(feature = "h3")]
            tls_key_pem: None,
            protocol: NativeProtocolMode::Http1,
            stream: StreamServerConfig::default(),
            http: DurableHttpConfig::default(),
            ws: DurableWsConfig::default(),
        }
    }
}

impl NativeStreamServerConfig {
    /// Validates listener and stream settings before binding sockets.
    ///
    /// # Errors
    ///
    /// Returns [`StreamHostError::InvalidConfig`] when stream or HTTP/3 TLS settings are invalid.
    pub fn validate(&self) -> Result<(), StreamHostError> {
        self.stream.validate()?;
        #[cfg(feature = "h3")]
        if matches!(
            self.protocol,
            NativeProtocolMode::Http3 | NativeProtocolMode::Any
        ) && (self.tls_cert_pem.is_none() || self.tls_key_pem.is_none())
        {
            return Err(StreamHostError::InvalidConfig(String::from(
                "HTTP/3 requires tls_cert_pem and tls_key_pem",
            )));
        }
        Ok(())
    }
}

/// Entry point for starting a native Durable Streams server.
pub struct NativeStreamServer;

impl NativeStreamServer {
    /// Creates a [`NativeStreamServerBuilder`] bound to `127.0.0.1:0` with [`MemoryVfs`].
    #[must_use]
    pub fn builder() -> NativeStreamServerBuilder {
        NativeStreamServerBuilder::new()
    }

    /// Starts listeners backed by an existing `service` and `config`.
    ///
    /// # Errors
    ///
    /// Returns [`StreamHostError`] when configuration validation, socket binding, or startup fails.
    #[allow(clippy::needless_pass_by_value)]
    pub fn start(
        service: Arc<DurableService<DurableStream>>,
        backend_kind: StreamBackendKind,
        ctx: Ctx,
        config: NativeStreamServerConfig,
    ) -> Result<NativeStreamServerHandle, StreamHostError> {
        Self::start_with_authz(service, backend_kind, ctx, config, None, None)
    }

    /// Starts listeners backed by `service`, `config`, and an optional [`Authorizer`].
    ///
    /// # Errors
    ///
    /// Returns [`StreamHostError`] when configuration validation, socket binding, or startup fails.
    #[allow(clippy::needless_pass_by_value, clippy::too_many_lines)]
    pub fn start_with_authz(
        service: Arc<DurableService<DurableStream>>,
        backend_kind: StreamBackendKind,
        ctx: Ctx,
        config: NativeStreamServerConfig,
        authorizer: Option<Arc<dyn Authorizer>>,
        audit_recorder: Option<Arc<dyn StreamGuardAuditRecorder>>,
    ) -> Result<NativeStreamServerHandle, StreamHostError> {
        config.validate()?;
        let shutdown = Arc::new(ShutdownSignal::new());
        let route_prefix = config.stream.route_prefix.clone();

        let app_ctx = ctx.fork();
        app_ctx.store(service.driver().clone());
        app_ctx.store(config.stream.limits);
        app_ctx.store(config.http);
        app_ctx.store(config.ws);

        match config.protocol {
            NativeProtocolMode::Http1 => {
                let app = ServerApp::http1(build_h1_app(
                    &service,
                    backend_kind,
                    &app_ctx,
                    &config,
                    authorizer.as_ref(),
                    audit_recorder.as_ref(),
                ));
                let (tcp_addr, thread) =
                    spawn_tcp_server(app, config.bind_addr, ServerConfig::default(), &shutdown)?;
                Ok(NativeStreamServerHandle {
                    tcp_addr,
                    #[cfg(feature = "h3")]
                    udp_addr: None,
                    route_prefix,
                    backend_kind,
                    service,
                    shutdown,
                    threads: vec![thread],
                })
            }
            NativeProtocolMode::Http2 => {
                let app = ServerApp::http2(build_h2_app(
                    &service,
                    &app_ctx,
                    &config,
                    authorizer.as_ref(),
                    audit_recorder.as_ref(),
                ));
                let (tcp_addr, thread) =
                    spawn_tcp_server(app, config.bind_addr, ServerConfig::default(), &shutdown)?;
                Ok(NativeStreamServerHandle {
                    tcp_addr,
                    #[cfg(feature = "h3")]
                    udp_addr: None,
                    route_prefix,
                    backend_kind,
                    service,
                    shutdown,
                    threads: vec![thread],
                })
            }
            NativeProtocolMode::Both => {
                let app = ServerApp::both(
                    build_h1_app(
                        &service,
                        backend_kind,
                        &app_ctx,
                        &config,
                        authorizer.as_ref(),
                        audit_recorder.as_ref(),
                    ),
                    build_h2_app(
                        &service,
                        &app_ctx,
                        &config,
                        authorizer.as_ref(),
                        audit_recorder.as_ref(),
                    ),
                );
                let (tcp_addr, thread) =
                    spawn_tcp_server(app, config.bind_addr, ServerConfig::default(), &shutdown)?;
                Ok(NativeStreamServerHandle {
                    tcp_addr,
                    #[cfg(feature = "h3")]
                    udp_addr: None,
                    route_prefix,
                    backend_kind,
                    service,
                    shutdown,
                    threads: vec![thread],
                })
            }
            #[cfg(feature = "h3")]
            NativeProtocolMode::Http3 => {
                let udp_addr = start_h3_listener(&service, &config, &shutdown)?;
                Ok(NativeStreamServerHandle {
                    tcp_addr: udp_addr,
                    udp_addr: Some(udp_addr),
                    route_prefix,
                    backend_kind,
                    service,
                    shutdown,
                    threads: Vec::new(),
                })
            }
            #[cfg(feature = "h3")]
            NativeProtocolMode::Any => {
                let udp_addr = start_h3_listener(&service, &config, &shutdown)?;
                let app = ServerApp::both(
                    build_h1_app(
                        &service,
                        backend_kind,
                        &app_ctx,
                        &config,
                        authorizer.as_ref(),
                        audit_recorder.as_ref(),
                    ),
                    build_h2_app(
                        &service,
                        &app_ctx,
                        &config,
                        authorizer.as_ref(),
                        audit_recorder.as_ref(),
                    ),
                );
                let server_cfg = ServerConfig::default().with_alt_svc_h3(udp_addr.port());
                let (tcp_addr, thread) =
                    spawn_tcp_server(app, config.bind_addr, server_cfg, &shutdown)?;
                Ok(NativeStreamServerHandle {
                    tcp_addr,
                    udp_addr: Some(udp_addr),
                    route_prefix,
                    backend_kind,
                    service,
                    shutdown,
                    threads: vec![thread],
                })
            }
        }
    }
}

struct HealthzServe {
    backend: StreamBackendKind,
}

impl Serve for HealthzServe {
    fn serve(&self, ctx: Ctx, _req: SimpleIncomingRequest, conn: Connection) -> ConnectionResult {
        let body = format!(
            "{{\"status\":\"ok\",\"backend\":\"{}\"}}",
            self.backend.as_str()
        )
        .into_bytes();
        ConnectionResult::Async(Box::pin(async move {
            let headers = [
                (SimpleHeader::CONTENT_TYPE, String::from("application/json")),
                (SimpleHeader::CONNECTION, String::from("close")),
            ];
            let Ok(head) = render_head(200, &headers, body.len()) else {
                return ServeOutcome::Close(None);
            };
            let writer = ResponseWriter::new(conn, WriterConfig::default(), ctx);
            write_response(writer, head, body).await
        }))
    }
}

/// Wraps [`DurableHandler`] to strip `route_prefix` before delegating and preserve `route_prefix`
/// on `Location` headers returned by `PUT`.
struct PrefixedDurableServe {
    inner: DurableHandler,
    service: Arc<DurableService<DurableStream>>,
    route_prefix: String,
}

impl PrefixedDurableServe {
    fn new(
        inner: DurableHandler,
        service: Arc<DurableService<DurableStream>>,
        route_prefix: String,
    ) -> Self {
        Self {
            inner,
            service,
            route_prefix,
        }
    }

    fn strip_prefix(&self, path: &str) -> String {
        let prefix = self.route_prefix.trim_end_matches('/');
        if prefix.is_empty() {
            return path.to_owned();
        }
        if let Some(rest) = path.strip_prefix(prefix) {
            if rest.is_empty() || rest.starts_with('/') {
                return rest.to_owned();
            }
        }
        path.to_owned()
    }

    fn rewrite_location(&self, value: &mut String, host: Option<&str>) {
        let prefix = self.route_prefix.trim_end_matches('/');
        if !prefix.is_empty() && value.starts_with('/') && !value.starts_with(prefix) {
            *value = format!("{prefix}{value}");
        }
        if let Some(host) = host {
            if value.starts_with('/') {
                *value = format!("http://{host}{value}");
            }
        }
    }
}

impl Serve for PrefixedDurableServe {
    fn serve(
        &self,
        ctx: Ctx,
        mut req: SimpleIncomingRequest,
        conn: Connection,
    ) -> ConnectionResult {
        let stripped = self.strip_prefix(&req.request_url.url);
        req.request_url.url.clone_from(&stripped);

        if req.method != SimpleMethod::PUT || self.route_prefix.trim_end_matches('/').is_empty() {
            return self.inner.serve(ctx, req, conn);
        }

        let service = Arc::clone(&self.service);
        let route_prefix = self.route_prefix.clone();
        let headers = req.headers.clone();
        let queries = req.request_url.queries.clone();
        let host = headers
            .iter()
            .find(|(k, _)| k.to_string().eq_ignore_ascii_case("host"))
            .and_then(|(_, vals)| vals.first().cloned());
        let body_stream = req.take_async_body();
        let max_body_bytes = service.limits().max_body_bytes;

        ConnectionResult::Async(Box::pin(async move {
            let mut body = Vec::new();
            if let Some(mut stream) = body_stream {
                while let Some(item) = stream.next().await {
                    match item {
                        Ok(bytes) => {
                            if body.len().saturating_add(bytes.len()) > max_body_bytes {
                                let msg = b"request body is too large";
                                let resp_headers = [(
                                    SimpleHeader::CONTENT_TYPE,
                                    String::from("text/plain; charset=utf-8"),
                                )];
                                if let Ok(head) = render_head(413, &resp_headers, msg.len()) {
                                    let writer =
                                        ResponseWriter::new(conn, WriterConfig::default(), ctx);
                                    return write_response(writer, head, msg.to_vec()).await;
                                }
                                return ServeOutcome::Close(None);
                            }
                            body.extend_from_slice(&bytes);
                        }
                        Err(_) => return ServeOutcome::Close(None),
                    }
                }
            }

            let name = match stream_name_from_path(&stripped) {
                Ok(name) => name,
                Err(err) => {
                    let resp = durable_error_response(&err);
                    let Ok(head) = render_head(resp.status, &resp.headers, resp.body.len()) else {
                        return ServeOutcome::Close(None);
                    };
                    let writer = ResponseWriter::new(conn, WriterConfig::default(), ctx);
                    return write_response(writer, head, resp.body).await;
                }
            };

            let durable_req = DurableRequest {
                method: SimpleMethod::PUT,
                name,
                headers,
                queries,
                body,
            };

            let mut resp = match durable_dispatch(&service, &ctx, durable_req).await {
                Ok(resp) => resp,
                Err(err) => durable_error_response(&err),
            };

            let rewriter = Self {
                inner: DurableHandler::create(&ctx),
                service: Arc::clone(&service),
                route_prefix,
            };
            for (key, value) in &mut resp.headers {
                if *key == SimpleHeader::LOCATION {
                    rewriter.rewrite_location(value, host.as_deref());
                }
            }

            let Ok(head) = render_head(resp.status, &resp.headers, resp.body.len()) else {
                return ServeOutcome::Close(None);
            };
            let writer = ResponseWriter::new(conn, WriterConfig::default(), ctx);
            write_response(writer, head, resp.body).await
        }))
    }
}

struct AuthorizedStreamH1Serve {
    service: Arc<DurableService<DurableStream>>,
    config: StreamServerConfig,
    authorizer: Arc<dyn Authorizer>,
    audit_recorder: Option<Arc<dyn StreamGuardAuditRecorder>>,
}

impl Serve for AuthorizedStreamH1Serve {
    fn serve(
        &self,
        ctx: Ctx,
        mut req: SimpleIncomingRequest,
        conn: Connection,
    ) -> ConnectionResult {
        let service = Arc::clone(&self.service);
        let config = self.config.clone();
        let authorizer = Arc::clone(&self.authorizer);
        let audit_recorder = self.audit_recorder.clone();
        let method = req.method.to_string();
        let path = req.request_uri.path().to_owned();
        let query = req.request_uri.query();
        let mut req_headers = Vec::new();
        for (name, values) in &req.headers {
            let key = name.to_string();
            for value in values {
                req_headers.push((key.clone(), value.clone()));
            }
        }
        let is_write_method = matches!(req.method, SimpleMethod::PUT | SimpleMethod::POST);
        let inline_body = match req.body.take() {
            Some(foundation_http::SendSafeBody::Bytes(bytes)) => Some(bytes),
            Some(foundation_http::SendSafeBody::Text(text)) => Some(text.into_bytes()),
            other => {
                req.body = other;
                None
            }
        };
        let body_stream = if inline_body.is_none() && is_write_method {
            req.take_async_body()
        } else {
            None
        };
        let max_bytes = service.limits().max_body_bytes;

        ConnectionResult::Async(Box::pin(async move {
            let mut body = inline_body.unwrap_or_default();
            let mut oversized = body.len() > max_bytes;
            if let Some(mut stream) = body_stream {
                while let Some(item) = stream.next().await {
                    match item {
                        Ok(bytes) => {
                            if body.len().saturating_add(bytes.len()) > max_bytes {
                                oversized = true;
                            } else {
                                body.extend_from_slice(&bytes);
                            }
                        }
                        Err(_) => return ServeOutcome::Close(None),
                    }
                }
            }
            let stream_req = StreamHttpRequest {
                method,
                path,
                query,
                headers: req_headers,
                body: if oversized {
                    vec![0u8; max_bytes + 1]
                } else {
                    body
                },
            };
            let resp = handle_stream_http_request_with_authz(
                &service,
                &ctx,
                &config,
                Some(authorizer.as_ref()),
                audit_recorder.as_deref(),
                stream_req,
            )
            .await;
            let mut headers: Vec<(SimpleHeader, String)> = resp
                .headers
                .into_iter()
                .map(|(k, v)| (SimpleHeader::from(k), v))
                .collect();
            headers.push((SimpleHeader::CONNECTION, String::from("close")));
            let Ok(head) = render_head(resp.status, &headers, resp.body.len()) else {
                return ServeOutcome::Close(None);
            };
            let writer = ResponseWriter::new(conn, WriterConfig::default(), ctx);
            write_response(writer, head, resp.body).await
        }))
    }
}

struct StreamH2ServeAdapter {
    service: Arc<DurableService<DurableStream>>,
    config: StreamServerConfig,
    authorizer: Option<Arc<dyn Authorizer>>,
    audit_recorder: Option<Arc<dyn StreamGuardAuditRecorder>>,
}

impl H2Serve for StreamH2ServeAdapter {
    fn serve_h2(
        &self,
        ctx: Ctx,
        header: SimpleIncomingRequestHeader,
        body: PipeReceiver<H2IncomingFrame>,
        tx: PipeSender<H2Frame>,
    ) -> BoxFuture<'static, io::Result<()>> {
        let service = Arc::clone(&self.service);
        let config = self.config.clone();
        let authorizer = self.authorizer.clone();
        let audit_recorder = self.audit_recorder.clone();
        Box::pin(async move {
            let method = header.method.to_string();
            let (path, query) = match header.path.split_once('?') {
                Some((p, q)) => (p.to_owned(), Some(q.to_owned())),
                None => (header.path.clone(), None),
            };
            let mut req_headers = Vec::new();
            for (name, values) in &header.headers {
                let key = name.to_string();
                for value in values {
                    req_headers.push((key.clone(), value.clone()));
                }
            }

            let max_bytes = service.limits().max_body_bytes;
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

            let req = StreamHttpRequest {
                method,
                path,
                query,
                headers: req_headers,
                body: if oversized {
                    vec![0u8; max_bytes + 1]
                } else {
                    collected
                },
            };

            let resp = handle_stream_http_request_with_authz(
                &service,
                &ctx,
                &config,
                authorizer.as_deref(),
                audit_recorder.as_deref(),
                req,
            )
            .await;
            let headers: Vec<(Bytes, Bytes)> = resp
                .headers
                .into_iter()
                .map(|(k, v)| (Bytes::from(k.to_ascii_lowercase()), Bytes::from(v)))
                .collect();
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

fn build_h1_app(
    service: &Arc<DurableService<DurableStream>>,
    backend_kind: StreamBackendKind,
    app_ctx: &Ctx,
    config: &NativeStreamServerConfig,
    authorizer: Option<&Arc<dyn Authorizer>>,
    audit_recorder: Option<&Arc<dyn StreamGuardAuditRecorder>>,
) -> HttpApp<Arc<dyn Serve>> {
    let mut app = HttpApp::<Arc<dyn Serve>>::with_ctx(app_ctx.clone());

    let healthz: Arc<dyn Serve> = Arc::new(HealthzServe {
        backend: backend_kind,
    });
    app.router.add_route(SimpleMethod::GET, "/healthz", healthz);

    if config.stream.enable_connectrpc {
        let adapter = Arc::new(ConnectRpcAdapter::new(Arc::clone(service)));
        let rpc: Arc<dyn Serve> = Arc::new(ConnectRpcServe::from_arc(Arc::new(
            durable_stream_router(adapter).into_handler(),
        )));
        for path in STREAM_PROCEDURES {
            app.router.add_route_any(path, &rpc);
        }
    }

    if config.stream.enable_websocket {
        let ws: Arc<dyn Serve> = Arc::new(DurableWsHandler::create(app_ctx));
        app.router
            .add_route(SimpleMethod::GET, &config.stream.ws_path, ws);
    }

    if let Some(authz) = authorizer {
        let guarded: Arc<dyn Serve> = Arc::new(AuthorizedStreamH1Serve {
            service: Arc::clone(service),
            config: config.stream.clone(),
            authorizer: Arc::clone(authz),
            audit_recorder: audit_recorder.cloned(),
        });
        app.router.set_fallback(guarded);
    } else {
        let http_handler = DurableHandler::create(app_ctx);
        let prefixed: Arc<dyn Serve> = Arc::new(PrefixedDurableServe::new(
            http_handler,
            Arc::clone(service),
            config.stream.route_prefix.clone(),
        ));
        app.router.set_fallback(prefixed);
    }
    app
}

fn build_h2_app(
    service: &Arc<DurableService<DurableStream>>,
    app_ctx: &Ctx,
    config: &NativeStreamServerConfig,
    authorizer: Option<&Arc<dyn Authorizer>>,
    audit_recorder: Option<&Arc<dyn StreamGuardAuditRecorder>>,
) -> HttpApp<Arc<dyn H2Serve>> {
    let mut app = HttpApp::<Arc<dyn H2Serve>>::with_ctx(app_ctx.clone());

    if config.stream.enable_connectrpc {
        let adapter = Arc::new(ConnectRpcAdapter::new(Arc::clone(service)));
        let rpc: Arc<dyn H2Serve> = Arc::new(ConnectRpcServeH2::new(
            durable_stream_router(adapter).into_handler(),
        ));
        for path in STREAM_PROCEDURES {
            app.route_any_h2(path, Arc::clone(&rpc));
        }
    }

    let rest: Arc<dyn H2Serve> = Arc::new(StreamH2ServeAdapter {
        service: Arc::clone(service),
        config: config.stream.clone(),
        authorizer: authorizer.cloned(),
        audit_recorder: audit_recorder.cloned(),
    });
    app.router.set_fallback(rest);
    app
}

#[cfg(feature = "h3")]
fn start_h3_listener(
    service: &Arc<DurableService<DurableStream>>,
    config: &NativeStreamServerConfig,
    shutdown: &Arc<ShutdownSignal>,
) -> Result<SocketAddr, StreamHostError> {
    let cert_pem = config.tls_cert_pem.as_deref().ok_or_else(|| {
        StreamHostError::InvalidConfig(String::from("HTTP/3 requires tls_cert_pem"))
    })?;
    let key_pem = config.tls_key_pem.as_deref().ok_or_else(|| {
        StreamHostError::InvalidConfig(String::from("HTTP/3 requires tls_key_pem"))
    })?;
    let udp_bind = config.udp_bind_addr.unwrap_or(config.bind_addr);
    let adapter = Arc::new(ConnectRpcAdapter::new(Arc::clone(service)));
    let rpc: Arc<dyn H3Serve> = Arc::new(ConnectRpcServeH3::new(
        durable_stream_router(adapter).into_handler(),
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
    .map_err(|err| StreamHostError::Bind(format!("failed to start HTTP/3 listener: {err}")))
}

fn spawn_tcp_server(
    app: ServerApp,
    bind_addr: SocketAddr,
    server_config: ServerConfig,
    shutdown: &Arc<ShutdownSignal>,
) -> Result<(SocketAddr, JoinHandle<()>), StreamHostError> {
    let listener = TcpListener::bind(bind_addr)
        .map_err(|err| StreamHostError::Bind(format!("failed to bind TCP {bind_addr}: {err}")))?;
    let local_addr = listener
        .local_addr()
        .map_err(|err| StreamHostError::Bind(format!("failed to read TCP local_addr: {err}")))?;
    let http_server = HttpServer::from_app_with_config(app, &local_addr.to_string(), server_config);
    let signal = Arc::clone(shutdown);
    let handle = std::thread::Builder::new()
        .name(format!("stream-http {local_addr}"))
        .spawn(move || {
            http_server.serve_with_listener(&listener, &signal);
        })
        .map_err(|err| {
            StreamHostError::Bind(format!("failed to spawn TCP server thread: {err}"))
        })?;
    Ok((local_addr, handle))
}

/// Fluent builder for [`NativeStreamServer`].
pub struct NativeStreamServerBuilder {
    config: NativeStreamServerConfig,
    ctx: Option<Ctx>,
    vfs: Arc<dyn DurableStreamVfs>,
    backend_kind: StreamBackendKind,
    authorizer: Option<Arc<dyn Authorizer>>,
    audit_recorder: Option<Arc<dyn StreamGuardAuditRecorder>>,
}

impl Default for NativeStreamServerBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl NativeStreamServerBuilder {
    /// Creates a builder bound to `127.0.0.1:0` with [`MemoryVfs`] and `NativeProtocolMode::Http1`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            config: NativeStreamServerConfig::default(),
            ctx: None,
            vfs: Arc::new(MemoryVfs::new()),
            backend_kind: StreamBackendKind::Memory,
            authorizer: None,
            audit_recorder: None,
        }
    }

    /// Attaches an optional [`Authorizer`] to guard stream server requests.
    #[must_use]
    pub fn with_authorizer(mut self, authorizer: Arc<dyn Authorizer>) -> Self {
        self.authorizer = Some(authorizer);
        if self.audit_recorder.is_none() {
            self.audit_recorder = Some(Arc::new(InMemoryStreamGuardAuditRecorder::new()));
        }
        self
    }

    /// Attaches a custom [`StreamGuardAuditRecorder`] for authorization and mutation audits.
    #[must_use]
    pub fn with_guard_audit_recorder(
        mut self,
        recorder: Arc<dyn StreamGuardAuditRecorder>,
    ) -> Self {
        self.audit_recorder = Some(recorder);
        self
    }

    /// Sets the TCP bind address.
    #[must_use]
    pub const fn with_bind_addr(mut self, addr: SocketAddr) -> Self {
        self.config.bind_addr = addr;
        self
    }

    /// Sets the protocol listener mode.
    #[must_use]
    pub const fn with_protocol(mut self, protocol: NativeProtocolMode) -> Self {
        self.config.protocol = protocol;
        self
    }

    /// Sets the injected runtime [`Ctx`].
    #[must_use]
    pub fn with_ctx(mut self, ctx: Ctx) -> Self {
        self.ctx = Some(ctx);
        self
    }

    /// Replaces the shared [`StreamServerConfig`].
    #[must_use]
    pub fn with_stream_config(mut self, config: StreamServerConfig) -> Self {
        self.config.stream = config;
        self
    }

    /// Replaces [`DurableLimits`] inside the stream configuration.
    #[must_use]
    pub fn with_limits(mut self, limits: DurableLimits) -> Self {
        self.config.stream.limits = limits;
        self
    }

    /// Replaces the native [`DurableHttpConfig`].
    #[must_use]
    pub const fn with_http_config(mut self, config: DurableHttpConfig) -> Self {
        self.config.http = config;
        self
    }

    /// Replaces the native [`DurableWsConfig`].
    #[must_use]
    pub const fn with_ws_config(mut self, config: DurableWsConfig) -> Self {
        self.config.ws = config;
        self
    }

    /// Selects a fresh in-memory [`MemoryVfs`].
    #[must_use]
    pub fn with_memory_vfs(mut self) -> Self {
        self.vfs = Arc::new(MemoryVfs::new());
        self.backend_kind = StreamBackendKind::Memory;
        self
    }

    /// Selects a custom [`DurableStreamVfs`] implementation.
    #[must_use]
    pub fn with_vfs(mut self, vfs: Arc<dyn DurableStreamVfs>, kind: StreamBackendKind) -> Self {
        self.vfs = vfs;
        self.backend_kind = kind;
        self
    }

    /// Selects a [`SqlVfs`] backed by any [`SqlExecutor`].
    #[must_use]
    pub fn with_sql_vfs<E: SqlExecutor + 'static>(mut self, vfs: SqlVfs<E>) -> Self {
        self.vfs = Arc::new(vfs);
        self.backend_kind = StreamBackendKind::Sql;
        self
    }

    /// Opens or creates a local [`foundation_nativeapis::native::vfs::durable_file::FileVfs`] at `root`.
    ///
    /// # Errors
    ///
    /// Returns [`StreamHostError::Storage`] when the directory cannot be created or opened.
    #[cfg(feature = "native-file-vfs")]
    pub fn with_file_vfs(
        mut self,
        root: impl AsRef<std::path::Path>,
    ) -> Result<Self, StreamHostError> {
        let vfs = foundation_nativeapis::native::vfs::durable_file::FileVfs::new(root)
            .map_err(|err| StreamHostError::Storage(err.to_string()))?;
        self.vfs = Arc::new(vfs);
        self.backend_kind = StreamBackendKind::File;
        Ok(self)
    }

    /// Selects an Amazon S3 [`foundation_nativeapis::native::vfs::s3::S3Vfs`].
    #[cfg(feature = "native-object-vfs")]
    #[must_use]
    pub fn with_s3_vfs(mut self, vfs: foundation_nativeapis::native::vfs::s3::S3Vfs) -> Self {
        self.vfs = Arc::new(vfs);
        self.backend_kind = StreamBackendKind::S3;
        self
    }

    /// Selects a Cloudflare R2 [`foundation_nativeapis::native::vfs::r2::R2Vfs`].
    #[cfg(feature = "native-object-vfs")]
    #[must_use]
    pub fn with_r2_vfs(mut self, vfs: foundation_nativeapis::native::vfs::r2::R2Vfs) -> Self {
        self.vfs = Arc::new(vfs);
        self.backend_kind = StreamBackendKind::R2;
        self
    }

    /// Starts the configured native server and returns its running handle.
    ///
    /// # Errors
    ///
    /// Returns [`StreamHostError`] when configuration validation, socket binding, or startup fails.
    pub fn start(self) -> Result<NativeStreamServerHandle, StreamHostError> {
        let ctx = self.ctx.unwrap_or_else(Ctx::host);
        let store = DurableStream::with_ctx(self.vfs, &ctx);
        let service = Arc::new(DurableService::with_limits(
            store,
            self.config.stream.limits,
        ));
        NativeStreamServer::start_with_authz(
            service,
            self.backend_kind,
            ctx,
            self.config,
            self.authorizer,
            self.audit_recorder,
        )
    }
}

/// Running handle returned by [`NativeStreamServerBuilder::start`] and [`NativeStreamServer::start`].
pub struct NativeStreamServerHandle {
    tcp_addr: SocketAddr,
    #[cfg(feature = "h3")]
    udp_addr: Option<SocketAddr>,
    route_prefix: String,
    backend_kind: StreamBackendKind,
    service: Arc<DurableService<DurableStream>>,
    shutdown: Arc<ShutdownSignal>,
    threads: Vec<JoinHandle<()>>,
}

impl NativeStreamServerHandle {
    /// Returns the bound TCP listener address.
    #[must_use]
    pub const fn tcp_addr(&self) -> SocketAddr {
        self.tcp_addr
    }

    /// Returns the bound UDP HTTP/3 listener address when HTTP/3 is active.
    #[cfg(feature = "h3")]
    #[must_use]
    pub const fn udp_addr(&self) -> Option<SocketAddr> {
        self.udp_addr
    }

    /// Returns the server root Uniform Resource Locator (URL) (`"http://<addr>"`) used by `ConnectRPC` clients.
    #[must_use]
    pub fn base_url(&self) -> String {
        format!("http://{}", self.tcp_addr)
    }

    /// Returns the stream route base URL (`"http://<addr><route_prefix>"`) used by [`crate::streams::client::StreamClientBuilder`].
    #[must_use]
    pub fn streams_url(&self) -> String {
        let prefix = self.route_prefix.trim_end_matches('/');
        format!("http://{}{}", self.tcp_addr, prefix)
    }

    /// Returns the active [`StreamBackendKind`].
    #[must_use]
    pub const fn backend_kind(&self) -> StreamBackendKind {
        self.backend_kind
    }

    /// Returns the shared [`DurableService`].
    #[must_use]
    pub const fn service(&self) -> &Arc<DurableService<DurableStream>> {
        &self.service
    }

    /// Signals all listeners to stop and joins background server threads.
    pub fn shutdown(mut self) {
        self.stop_inner();
    }

    fn stop_inner(&mut self) {
        self.shutdown.turn_on();
        for handle in self.threads.drain(..) {
            let _ = handle.join();
        }
    }
}

impl Drop for NativeStreamServerHandle {
    fn drop(&mut self) {
        self.stop_inner();
    }
}
