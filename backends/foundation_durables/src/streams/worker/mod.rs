//! Cloudflare Workers and Durable Objects host for Durable Streams (`wasm32` only).
//!
//! Library code in this module never calls `valtron::initialize_pool`.

use crate::streams::core::{
    append_wait, base_headers, cursor_value, error_to_http_response, extract_stream_name,
    handle_stream_http_request_with_authz, has_empty_offset, is_binary_content_type,
    parse_query_map, payload_too_large_response, render_page_body, sse_control_event,
    sse_control_json, sse_data_event, wait_or_timeout, BlockStore, DurableService, DurableStream,
    InMemoryStreamGuardAuditRecorder, ReadFrom, ReadLimit, ReadRequest, SqlVfs, SqlVfsConfig,
    StoreError, StreamGuardAuditRecorder, StreamHostError, StreamHttpRequest, StreamServerConfig,
    DEFAULT_STREAM_ROUTE_PREFIX,
};
use async_trait::async_trait;
use base64::Engine as _;
use core::time::Duration;
use foundation_auth::Authorizer;
use foundation_compact::crypto::Blake3Hasher;
use foundation_connectrpc::shared::durable::proto::v1::durable_stream_service::procedure;
use foundation_connectrpc::shared::durable::{durable_stream_router, ConnectRpcAdapter};
use foundation_connectrpc::{
    request_body_from_stream, CallHooks, ConnectRpcHandler, ConnectSink, RequestBody,
};
use foundation_context::Ctx;
use foundation_core::durable::streams::cache::CachePolicy;
use foundation_core::durable::streams::sql::{BlockError, BlockFuture};
use foundation_core::durable::streams::BadRequestKind;
use foundation_db::{D1Executor, DoSqlExecutor};
use foundation_errstacks::ErrorTrace;
use foundation_http::shared::app::HttpApp;
use foundation_http::shared::durable::parse::parse_offset;
use foundation_http::shared::durable::status::header;
use foundation_http::shared::serve::ServeError;
use foundation_http::wasm::bridge::cf::CfHttpApp;
use foundation_http::wasm::cf_conn::{CfConn, CfConnectionResult};
use foundation_http::wasm::serve_cf::{CfServe, CfServeFactory};
use foundation_netio::shared::http::{
    Extensions, Proto, SimpleHeader, SimpleHeaders, SimpleIncomingRequest, SimpleMethod,
};
use futures::{SinkExt, StreamExt};
use serde_json::json;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};
use wasm_bindgen::{JsCast, JsError};
use wasm_bindgen_futures::spawn_local;

/// Default Cloudflare binding name for the Durable Streams Durable Object (DO) namespace.
pub const DEFAULT_STREAM_BINDING: &str = "DURABLE_STREAMS";

/// Default singleton Durable Object instance name.
pub const DEFAULT_STREAM_OBJECT_NAME: &str = "streams";

/// Default maximum incoming request body size in bytes (8 MiB, matching `DurableLimits::max_body_bytes`).
pub const DEFAULT_WORKER_MAX_REQUEST_BYTES: usize = 8 * 1024 * 1024;

/// Default bounded queue depth for streaming response chunks.
pub const DEFAULT_WORKER_RESPONSE_QUEUE: usize = 32;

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

/// Configurable limits for [`StreamWorkerHost`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamWorkerLimits {
    /// Maximum incoming request body size in bytes.
    pub max_request_bytes: usize,
    /// Bounded queue depth for streaming response chunks.
    pub response_queue: usize,
}

impl Default for StreamWorkerLimits {
    fn default() -> Self {
        Self {
            max_request_bytes: DEFAULT_WORKER_MAX_REQUEST_BYTES,
            response_queue: DEFAULT_WORKER_RESPONSE_QUEUE,
        }
    }
}

impl StreamWorkerLimits {
    /// Replaces the maximum incoming request body size in bytes.
    #[must_use]
    pub const fn with_max_request_bytes(mut self, bytes: usize) -> Self {
        self.max_request_bytes = bytes;
        self
    }

    /// Replaces the bounded response queue depth.
    #[must_use]
    pub const fn with_response_queue(mut self, depth: usize) -> Self {
        self.response_queue = depth;
        self
    }
}

struct IncomingBody(Mutex<Option<RequestBody<'static>>>);

impl IncomingBody {
    fn new(body: RequestBody<'static>) -> Self {
        Self(Mutex::new(Some(body)))
    }

    fn take(&self) -> Option<RequestBody<'static>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

struct ServedStreams {
    service: Arc<DurableService<DurableStream>>,
    rpc_handler: Arc<ConnectRpcHandler>,
    config: StreamServerConfig,
    limits: StreamWorkerLimits,
    authorizer: Option<Arc<dyn Authorizer>>,
    audit_recorder: Option<Arc<dyn StreamGuardAuditRecorder>>,
}

fn headers_from_web(headers: &web_sys::Headers) -> SimpleHeaders {
    let mut out = SimpleHeaders::new();
    let entries = js_sys::Array::from(&headers.entries());
    for entry in entries.iter() {
        let pair = js_sys::Array::from(&entry);
        if let (Some(key), Some(value)) = (pair.get(0).as_string(), pair.get(1).as_string()) {
            out.entry(SimpleHeader::from(key)).or_default().push(value);
        }
    }
    out
}

fn incoming_from_web_request(
    req: &web_sys::Request,
    max_body_bytes: usize,
    response_queue: usize,
) -> Result<SimpleIncomingRequest, JsError> {
    let url = req.url();
    let request_uri = foundation_http::wasm::bridge::parse_request_uri(&url)
        .map_err(|error| JsError::new(&error))?;
    let method = SimpleMethod::from(req.method());
    let headers = headers_from_web(&req.headers());

    let mut extensions = Extensions::default();
    if let Some(stream) = req.body() {
        extensions.insert(IncomingBody::new(request_body_from_stream(
            stream,
            response_queue.max(1),
            Some(max_body_bytes.saturating_add(1)),
        )));
    }

    SimpleIncomingRequest::builder()
        .with_parsed_url(url)
        .with_uri(request_uri)
        .with_method(method)
        .with_proto(Proto::HTTP11)
        .with_headers(headers)
        .with_extensions(extensions)
        .build()
        .map_err(|error| JsError::new(&format!("failed to build request: {error}")))
}

struct StreamConnectService;

impl CfServeFactory for StreamConnectService {
    fn create(_ctx: &Ctx) -> Self {
        Self
    }
}

#[async_trait(?Send)]
impl CfServe for StreamConnectService {
    async fn serve_cf(
        &self,
        ctx: Ctx,
        req: SimpleIncomingRequest,
        conn: &mut CfConn,
    ) -> CfConnectionResult {
        let Some(served) = ctx.get::<ServedStreams>() else {
            conn.set_status(500);
            conn.set_header("content-type", "text/plain; charset=utf-8");
            conn.set_body(b"Ctx holds no served streams handler".to_vec());
            return CfConnectionResult::Ok;
        };

        let body = req
            .extensions
            .as_ref()
            .and_then(|ext| ext.get::<IncomingBody>())
            .and_then(IncomingBody::take)
            .unwrap_or_else(|| Box::pin(futures::stream::empty()));

        let (sink, handle) = ConnectSink::new_pair_with_capacity(served.limits.response_queue);
        let handler = Arc::clone(&served.rpc_handler);
        let streaming = req.request_uri.path().ends_with("/Subscribe");
        if streaming {
            spawn_local(async move {
                if let Err(error) = handler
                    .dispatch_to(ctx, req, body, Box::new(sink), CallHooks::default())
                    .await
                {
                    tracing::debug!(%error, "ConnectRPC stream subscribe sink closed");
                }
            });
        } else if let Err(error) = handler
            .dispatch_to(ctx, req, body, Box::new(sink), CallHooks::default())
            .await
        {
            tracing::debug!(%error, "ConnectRPC stream unary sink closed");
        }

        let response = if streaming {
            handle.wait_response().await
        } else {
            handle.into_response()
        };
        if let Some(response) = response {
            conn.set_response(response);
            CfConnectionResult::Ok
        } else {
            let error = ServeError::InternalError {
                status: 500,
                reason: String::from("ConnectRPC handler produced no response"),
            };
            CfConnectionResult::Close(Some(ErrorTrace::new(error)))
        }
    }
}

struct StreamRestService;

impl CfServeFactory for StreamRestService {
    fn create(_ctx: &Ctx) -> Self {
        Self
    }
}

fn write_http_response(conn: &mut CfConn, resp: crate::streams::core::StreamHttpResponse) {
    conn.set_status(resp.status);
    for (k, v) in resp.headers {
        conn.append_header(&k, &v);
    }
    conn.set_body(resp.body);
}

#[async_trait(?Send)]
impl CfServe for StreamRestService {
    async fn serve_cf(
        &self,
        ctx: Ctx,
        req: SimpleIncomingRequest,
        conn: &mut CfConn,
    ) -> CfConnectionResult {
        let Some(served) = ctx.get::<ServedStreams>() else {
            conn.set_status(500);
            conn.set_header("content-type", "text/plain; charset=utf-8");
            conn.set_body(b"Ctx holds no served streams handler".to_vec());
            return CfConnectionResult::Ok;
        };

        let method = req.method.to_string();
        let path = req.request_uri.path().to_owned();
        let query = req.request_uri.query();

        // Streaming SSE path on Cloudflare Workers using a pull-based JS ReadableStream.
        if method.eq_ignore_ascii_case("GET") && path.trim_end_matches('/') != "/healthz" {
            let queries = parse_query_map(query.as_deref());
            if queries.get("live").map(String::as_str) == Some("sse") {
                return serve_worker_sse(&served, &ctx, &path, query.as_deref(), &queries, conn)
                    .await;
            }
        }

        let max_body = served
            .service
            .limits()
            .max_body_bytes
            .min(served.limits.max_request_bytes);
        let mut body_bytes = Vec::new();
        if let Some(mut stream) = req
            .extensions
            .as_ref()
            .and_then(|ext| ext.get::<IncomingBody>())
            .and_then(IncomingBody::take)
        {
            while let Some(chunk_res) = stream.next().await {
                match chunk_res {
                    Ok(chunk) => {
                        if body_bytes.len().saturating_add(chunk.len()) > max_body {
                            write_http_response(conn, payload_too_large_response());
                            return CfConnectionResult::Ok;
                        }
                        body_bytes.extend_from_slice(&chunk);
                    }
                    Err(err) => {
                        let msg = err.to_string();
                        if msg.contains("limit") || msg.contains("too large") {
                            write_http_response(conn, payload_too_large_response());
                        } else {
                            write_http_response(
                                conn,
                                error_to_http_response(&StoreError::BadRequest(
                                    BadRequestKind::Body,
                                )),
                            );
                        }
                        return CfConnectionResult::Ok;
                    }
                }
            }
        }

        let mut req_headers = Vec::new();
        for (name, values) in &req.headers {
            let key = name.to_string();
            for value in values {
                req_headers.push((key.clone(), value.clone()));
            }
        }

        let http_req = StreamHttpRequest {
            method,
            path,
            query,
            headers: req_headers,
            body: body_bytes,
        };

        let resp = handle_stream_http_request_with_authz(
            &served.service,
            &ctx,
            &served.config,
            served.authorizer.as_deref(),
            served.audit_recorder.as_deref(),
            http_req,
        )
        .await;
        write_http_response(conn, resp);
        CfConnectionResult::Ok
    }
}

async fn serve_worker_sse(
    served: &ServedStreams,
    ctx: &Ctx,
    path: &str,
    raw_query: Option<&str>,
    queries: &BTreeMap<String, String>,
    conn: &mut CfConn,
) -> CfConnectionResult {
    if has_empty_offset(raw_query) {
        write_http_response(
            conn,
            error_to_http_response(&StoreError::BadRequest(BadRequestKind::Offset)),
        );
        return CfConnectionResult::Ok;
    }

    let name = match extract_stream_name(path, &served.config.route_prefix) {
        Ok(name) => name,
        Err(err) => {
            write_http_response(conn, error_to_http_response(&err));
            return CfConnectionResult::Ok;
        }
    };

    let mut next = match queries.get("offset") {
        Some(value) => match parse_offset(value) {
            Ok(from) => from,
            Err(err) => {
                write_http_response(conn, error_to_http_response(&err));
                return CfConnectionResult::Ok;
            }
        },
        None => ReadFrom::Start,
    };

    let head = match served.service.head(&name).await {
        Ok(head) => head,
        Err(err) => {
            write_http_response(conn, error_to_http_response(&err));
            return CfConnectionResult::Ok;
        }
    };

    let binary = is_binary_content_type(&head.content_type);
    let client_cursor_val = queries.get("cursor").and_then(|v| v.parse::<u64>().ok());

    let mut headers = SimpleHeaders::new();
    for (k, v) in base_headers() {
        headers.entry(SimpleHeader::from(k)).or_default().push(v);
    }
    headers
        .entry(SimpleHeader::CONTENT_TYPE)
        .or_default()
        .push(String::from("text/event-stream"));
    headers
        .entry(SimpleHeader::CACHE_CONTROL)
        .or_default()
        .push(CachePolicy::NoCache.header_value().to_owned());
    if binary {
        headers
            .entry(SimpleHeader::from(String::from(
                header::STREAM_SSE_DATA_ENCODING,
            )))
            .or_default()
            .push(String::from("base64"));
    }

    let capacity = served.limits.response_queue.max(1);
    let (mut tx, rx) = futures::channel::mpsc::channel::<Vec<u8>>(capacity);
    let response =
        match foundation_netio::wasm::response::streaming_response_with(200, &headers, rx) {
            Ok(response) => response,
            Err(err) => {
                let error = ServeError::InternalError {
                    status: 500,
                    reason: format!("failed to create SSE stream response: {err:?}"),
                };
                return CfConnectionResult::Close(Some(ErrorTrace::new(error)));
            }
        };

    let service = Arc::clone(&served.service);
    let sse_ctx = ctx.fork();
    let content_type = head.content_type;

    spawn_local(async move {
        let deadline =
            sse_ctx.clock().now() + Duration::from_millis(service.limits().sse_lifetime_ms);
        let mut first = true;
        loop {
            let signal = append_wait(&service, &name);
            let Ok(page) = service
                .read(
                    &name,
                    ReadRequest {
                        from: next.clone(),
                        limit: ReadLimit::default(),
                    },
                )
                .await
            else {
                break;
            };

            let sent_data = !page.chunks.is_empty();
            if sent_data {
                let raw = render_page_body(&content_type, &page);
                let payload = if binary {
                    base64::engine::general_purpose::STANDARD
                        .encode(raw)
                        .into_bytes()
                } else {
                    raw
                };
                if tx.send(sse_data_event(&payload)).await.is_err() {
                    break;
                }
            }

            let closed = page.cursor.closed;
            let send_control = sent_data || closed || first;
            first = false;
            if send_control {
                let cursor = (!closed).then(|| cursor_value(&sse_ctx, client_cursor_val));
                let control = sse_control_event(&sse_control_json(
                    &page.cursor.next,
                    cursor,
                    page.cursor.up_to_date || closed,
                    closed,
                ));
                if tx.send(control).await.is_err() {
                    break;
                }
            }

            if closed {
                break;
            }

            next = ReadFrom::Offset(page.cursor.next.clone());
            let now = sse_ctx.clock().now();
            if now >= deadline {
                break;
            }
            if !sent_data {
                wait_or_timeout(signal, deadline.saturating_duration_since(now), &sse_ctx).await;
            }
        }
        tx.close_channel();
    });

    conn.set_response(response);
    CfConnectionResult::Ok
}

/// Cloudflare Worker host serving Durable Streams REST, Server-Sent Events (SSE), and `ConnectRPC`.
pub struct StreamWorkerHost {
    service: Arc<DurableService<DurableStream>>,
    rpc_handler: Arc<ConnectRpcHandler>,
    app_ctx: Ctx,
    app: CfHttpApp,
    config: StreamServerConfig,
    limits: StreamWorkerLimits,
    authorizer: Option<Arc<dyn Authorizer>>,
    audit_recorder: Option<Arc<dyn StreamGuardAuditRecorder>>,
}

impl StreamWorkerHost {
    /// Creates a [`StreamWorkerHost`] backed by `service`, `ctx`, `config`, and `limits`.
    #[must_use]
    pub fn new(
        service: Arc<DurableService<DurableStream>>,
        ctx: Ctx,
        config: StreamServerConfig,
        limits: StreamWorkerLimits,
    ) -> Self {
        let adapter = Arc::new(ConnectRpcAdapter::new(Arc::clone(&service)));
        let rpc_handler = Arc::new(durable_stream_router(adapter).into_handler());

        let app_ctx = ctx.fork();
        app_ctx.store(ServedStreams {
            service: Arc::clone(&service),
            rpc_handler: Arc::clone(&rpc_handler),
            config: config.clone(),
            limits: limits.clone(),
            authorizer: None,
            audit_recorder: None,
        });

        let mut app = HttpApp::<Arc<dyn CfServe>>::with_ctx(app_ctx.clone());
        if config.enable_connectrpc {
            for path in STREAM_PROCEDURES {
                app.route_any_cf::<StreamConnectService>(path);
            }
        }
        app.route_any_cf::<StreamRestService>("/healthz");
        let fallback: Arc<dyn CfServe> = Arc::new(StreamRestService::create(&app_ctx));
        app.router.set_fallback(fallback);

        Self {
            service,
            rpc_handler,
            app_ctx,
            app: CfHttpApp::from_app(app),
            config,
            limits,
            authorizer: None,
            audit_recorder: None,
        }
    }

    /// Attaches an optional [`Authorizer`] to guard stream Worker requests.
    #[must_use]
    pub fn with_authorizer(mut self, authorizer: Arc<dyn Authorizer>) -> Self {
        self.authorizer = Some(authorizer);
        if self.audit_recorder.is_none() {
            self.audit_recorder = Some(Arc::new(InMemoryStreamGuardAuditRecorder::new()));
        }
        self.sync_served_streams();
        self
    }

    /// Attaches a custom [`StreamGuardAuditRecorder`] for authorization and mutation audits.
    #[must_use]
    pub fn with_guard_audit_recorder(
        mut self,
        recorder: Arc<dyn StreamGuardAuditRecorder>,
    ) -> Self {
        self.audit_recorder = Some(recorder);
        self.sync_served_streams();
        self
    }

    fn sync_served_streams(&self) {
        self.app_ctx.store(ServedStreams {
            service: Arc::clone(&self.service),
            rpc_handler: Arc::clone(&self.rpc_handler),
            config: self.config.clone(),
            limits: self.limits.clone(),
            authorizer: self.authorizer.clone(),
            audit_recorder: self.audit_recorder.clone(),
        });
    }

    /// Builds a [`StreamWorkerHost`] backed by Cloudflare D1 (`D1Executor`) and [`crate::streams::core::SqlVfs`].
    ///
    /// # Errors
    ///
    /// Returns [`StreamHostError`] when the D1 binding cannot be opened or configuration is invalid.
    pub fn from_d1(
        env: &wasm_bindgen::JsValue,
        binding: &str,
        blocks: Arc<dyn BlockStore>,
        ctx: Ctx,
        sql_config: SqlVfsConfig,
        server_config: StreamServerConfig,
        limits: StreamWorkerLimits,
    ) -> Result<Self, StreamHostError> {
        server_config.validate()?;
        let executor = D1Executor::from_env(env, binding).map_err(|err| {
            StreamHostError::Storage(format!("failed to open D1 binding {binding}: {err:?}"))
        })?;
        let vfs = Arc::new(SqlVfs::new(Arc::new(executor), blocks, &ctx, sql_config));
        let store = DurableStream::with_ctx(vfs, &ctx);
        let service = Arc::new(DurableService::with_limits(store, server_config.limits));
        Ok(Self::new(service, ctx, server_config, limits))
    }

    /// Returns the underlying [`DurableService`].
    #[must_use]
    pub const fn service(&self) -> &Arc<DurableService<DurableStream>> {
        &self.service
    }

    /// Returns the host [`StreamServerConfig`].
    #[must_use]
    pub const fn config(&self) -> &StreamServerConfig {
        &self.config
    }

    /// Returns the active [`StreamWorkerLimits`].
    #[must_use]
    pub const fn limits(&self) -> &StreamWorkerLimits {
        &self.limits
    }

    /// Handles one incoming Cloudflare Worker request.
    ///
    /// # Errors
    ///
    /// Returns `worker::Error` when request translation or response construction fails.
    pub async fn fetch(&self, req: worker::Request) -> worker::Result<worker::Response> {
        let max_body = self
            .service
            .limits()
            .max_body_bytes
            .min(self.limits.max_request_bytes);
        let incoming = incoming_from_web_request(req.inner(), max_body, self.limits.response_queue)
            .map_err(|error| worker::Error::RustError(format!("invalid request: {error:?}")))?;
        let response = self
            .app
            .dispatch(self.app_ctx.fork(), incoming)
            .await
            .map_err(|error| worker::Error::RustError(format!("dispatch failed: {error:?}")))?;
        Ok(worker::Response::from(response))
    }
}

/// In-memory fallback [`BlockStore`] used by [`DurableStreamDo`] when no cold-tier bucket is set.
#[derive(Default)]
struct InMemoryBlockStore {
    blocks: Mutex<BTreeMap<String, Vec<u8>>>,
}

impl BlockStore for InMemoryBlockStore {
    fn put(&self, key: &str, bytes: Vec<u8>) -> BlockFuture<'_, ()> {
        let key = key.to_owned();
        Box::pin(async move {
            self.blocks
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(key, bytes);
            Ok(())
        })
    }

    fn get_range(&self, key: &str, start: u64, len: usize) -> BlockFuture<'_, Vec<u8>> {
        let key = key.to_owned();
        Box::pin(async move {
            let guard = self.blocks.lock().unwrap_or_else(PoisonError::into_inner);
            let Some(data) = guard.get(&key) else {
                return Err(BlockError::NotFound);
            };
            let start_idx = usize::try_from(start)
                .map_err(|_| BlockError::Invalid("range start out of bounds"))?;
            let end_idx = start_idx
                .checked_add(len)
                .ok_or(BlockError::Invalid("range overflow"))?;
            if end_idx > data.len() {
                return Err(BlockError::Invalid("short block range"));
            }
            Ok(data[start_idx..end_idx].to_vec())
        })
    }
}

struct InitializedDo {
    vfs: Arc<SqlVfs<DoSqlExecutor>>,
    host: Arc<StreamWorkerHost>,
}

/// Reusable Cloudflare Durable Object host backed by `DoSqlExecutor` and `SqlVfs`.
pub struct DurableStreamDo {
    state: worker::State,
    raw_state: worker::worker_sys::DurableObjectState,
    env: worker::Env,
    ctx: Ctx,
    blocks: Option<Arc<dyn BlockStore>>,
    #[cfg(feature = "worker-r2")]
    r2_binding: Option<(String, String)>,
    sql_config: SqlVfsConfig,
    server_config: StreamServerConfig,
    limits: StreamWorkerLimits,
    runtime: RefCell<Option<InitializedDo>>,
}

impl DurableStreamDo {
    /// Builds a [`DurableStreamDo`] with default configuration and an in-memory fallback block store.
    #[must_use]
    pub fn new(state: worker::State, env: worker::Env, ctx: Ctx) -> Self {
        let raw_state = state._inner();
        let state_js: wasm_bindgen::JsValue = raw_state.clone().into();
        let state = worker::State::from(
            state_js.unchecked_into::<worker::worker_sys::DurableObjectState>(),
        );
        Self {
            state,
            raw_state,
            env,
            ctx,
            blocks: None,
            #[cfg(feature = "worker-r2")]
            r2_binding: None,
            sql_config: SqlVfsConfig::default(),
            server_config: StreamServerConfig::default(),
            limits: StreamWorkerLimits::default(),
            runtime: RefCell::new(None),
        }
    }

    /// Attaches a custom cold-tier [`BlockStore`].
    #[must_use]
    pub fn with_block_store(mut self, blocks: Arc<dyn BlockStore>) -> Self {
        self.blocks = Some(blocks);
        self
    }

    /// Attaches a Cloudflare R2 cold-tier `R2BlockStore` resolved from `bucket_binding` and `prefix`.
    #[cfg(feature = "worker-r2")]
    #[must_use]
    pub fn with_r2_bucket(
        mut self,
        bucket_binding: impl Into<String>,
        prefix: impl Into<String>,
    ) -> Self {
        self.r2_binding = Some((bucket_binding.into(), prefix.into()));
        self
    }

    /// Replaces the [`SqlVfsConfig`].
    #[must_use]
    pub fn with_sql_config(mut self, config: SqlVfsConfig) -> Self {
        self.sql_config = config;
        self
    }

    /// Replaces the [`StreamServerConfig`].
    #[must_use]
    pub fn with_server_config(mut self, config: StreamServerConfig) -> Self {
        self.server_config = config;
        self
    }

    /// Replaces the [`StreamWorkerLimits`].
    #[must_use]
    pub const fn with_limits(mut self, limits: StreamWorkerLimits) -> Self {
        self.limits = limits;
        self
    }

    fn resolve_block_store(&self) -> worker::Result<Arc<dyn BlockStore>> {
        if let Some(blocks) = &self.blocks {
            return Ok(Arc::clone(blocks));
        }
        #[cfg(feature = "worker-r2")]
        if let Some((bucket_binding, prefix)) = &self.r2_binding {
            let bucket =
                foundation_db::wasm::bindgen::R2Bucket::from_env(self.env.as_ref(), bucket_binding)
                    .map_err(|err| {
                        worker::Error::RustError(format!(
                            "failed to open R2 binding {bucket_binding}: {err:?}"
                        ))
                    })?;
            return Ok(Arc::new(
                foundation_nativeapis::wasm::vfs::r2_blocks::R2BlockStore::new(bucket, prefix),
            ));
        }
        let _ = &self.env;
        Ok(Arc::new(InMemoryBlockStore::default()))
    }

    fn ensure_initialized(
        &self,
    ) -> worker::Result<(Arc<SqlVfs<DoSqlExecutor>>, Arc<StreamWorkerHost>)> {
        if let Some(init) = self.runtime.borrow().as_ref() {
            return Ok((Arc::clone(&init.vfs), Arc::clone(&init.host)));
        }

        self.server_config
            .validate()
            .map_err(|err| worker::Error::RustError(err.to_string()))?;

        // Borrow the underlying storage handle so `DurableStreamDo` keeps `self.state` for `alarm()`.
        let storage = self.raw_state.storage().map_err(worker::Error::from)?;
        let storage_js: wasm_bindgen::JsValue = storage.into();
        let executor = Arc::new(DoSqlExecutor::new(storage_js.unchecked_into()));
        let blocks = self.resolve_block_store()?;

        let vfs = Arc::new(SqlVfs::new(
            executor,
            blocks,
            &self.ctx,
            self.sql_config.clone(),
        ));
        let vfs_clone = Arc::clone(&vfs);
        let vfs_dyn: Arc<dyn crate::streams::core::DurableStreamVfs> = vfs_clone;
        let store = DurableStream::with_ctx(vfs_dyn, &self.ctx);
        let service = Arc::new(DurableService::with_limits(
            store,
            self.server_config.limits,
        ));
        let host = Arc::new(StreamWorkerHost::new(
            service,
            self.ctx.fork(),
            self.server_config.clone(),
            self.limits.clone(),
        ));

        *self.runtime.borrow_mut() = Some(InitializedDo {
            vfs: Arc::clone(&vfs),
            host: Arc::clone(&host),
        });
        Ok((vfs, host))
    }

    /// Lazily initializes `DoSqlExecutor` and `SqlVfs` and handles one incoming Worker request.
    ///
    /// # Errors
    ///
    /// Returns `worker::Error` when initialization or request handling fails.
    pub async fn fetch(&self, req: worker::Request) -> worker::Result<worker::Response> {
        let (_vfs, host) = self.ensure_initialized()?;
        host.fetch(req).await
    }

    /// Runs cold-tier `SqlVfs::flush` and `SqlVfs::vacuum` maintenance during a Durable Object alarm.
    ///
    /// # Errors
    ///
    /// Returns `worker::Error` when maintenance or alarm rescheduling fails.
    pub async fn alarm(&self) -> worker::Result<worker::Response> {
        let (vfs, _host) = self.ensure_initialized()?;
        let flush = vfs
            .flush()
            .await
            .map_err(|err| worker::Error::RustError(format!("SqlVfs flush failed: {err}")))?;
        let vacuum = vfs
            .vacuum()
            .await
            .map_err(|err| worker::Error::RustError(format!("SqlVfs vacuum failed: {err}")))?;

        let delay_ms = i64::try_from(self.sql_config.batch_age.as_millis())
            .unwrap_or(1_000)
            .max(1);
        let _ = self.state.storage().set_alarm(delay_ms).await;

        worker::Response::from_json(&json!({
            "blocks_put": flush.blocks_put,
            "rows_delivered": flush.rows_delivered,
            "rows_removed": vacuum.rows_removed,
        }))
    }
}

/// Strategy for mapping a stream name to a Cloudflare Durable Object instance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StreamEdgeRouting {
    /// Routes every stream to one singleton Durable Object instance.
    Singleton {
        /// Logical Durable Object instance name.
        object_name: String,
    },
    /// Routes `/v1/streams/<name>` to the Durable Object instance named `<name>`.
    PerStream,
    /// Hashes `<name>` with BLAKE3 modulo `shard_count` into `shard-<index>`.
    Sharded {
        /// Number of shards. Values of zero map to shard 0.
        shard_count: u32,
    },
}

/// Edge Worker router forwarding Durable Streams traffic to Durable Object stubs.
#[derive(Clone, Debug)]
pub struct StreamEdgeRouter {
    binding: String,
    route_prefix: String,
    routing: StreamEdgeRouting,
}

impl Default for StreamEdgeRouter {
    fn default() -> Self {
        Self::new()
    }
}

impl StreamEdgeRouter {
    /// Creates a router with default binding, route prefix, and per-stream routing.
    #[must_use]
    pub fn new() -> Self {
        Self {
            binding: String::from(DEFAULT_STREAM_BINDING),
            route_prefix: String::from(DEFAULT_STREAM_ROUTE_PREFIX),
            routing: StreamEdgeRouting::PerStream,
        }
    }

    /// Replaces the Durable Object namespace binding name.
    #[must_use]
    pub fn with_binding(mut self, binding: impl Into<String>) -> Self {
        self.binding = binding.into();
        self
    }

    /// Replaces the URL route prefix stripped before extracting stream names.
    #[must_use]
    pub fn with_route_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.route_prefix = prefix.into();
        self
    }

    /// Replaces the Durable Object routing strategy.
    #[must_use]
    pub fn with_routing(mut self, routing: StreamEdgeRouting) -> Self {
        self.routing = routing;
        self
    }

    /// Resolves the target Durable Object instance name for `stream_name`.
    #[must_use]
    pub fn object_name_for(&self, stream_name: &str) -> String {
        match &self.routing {
            StreamEdgeRouting::Singleton { object_name } => object_name.clone(),
            StreamEdgeRouting::PerStream => stream_name.to_owned(),
            StreamEdgeRouting::Sharded { shard_count } => {
                if *shard_count == 0 {
                    return String::from("shard-0");
                }
                let digest = Blake3Hasher::hash_bytes(stream_name.as_bytes());
                let raw = u32::from_le_bytes([digest[0], digest[1], digest[2], digest[3]]);
                let index = raw % *shard_count;
                format!("shard-{index}")
            }
        }
    }

    /// Forwards one incoming request to the resolved Durable Object stub.
    ///
    /// # Errors
    ///
    /// Returns `worker::Error` when the namespace binding or stub fetch fails.
    pub async fn fetch(
        &self,
        env: &worker::Env,
        req: worker::Request,
    ) -> worker::Result<worker::Response> {
        let path = req.path();
        let clean_path = path.trim_end_matches('/');

        if clean_path == "/healthz" {
            return worker::Response::from_json(&json!({ "status": "ok" }));
        }

        let object_name = if path.starts_with("/ewe.durable.v1.DurableStreamService/") {
            match &self.routing {
                StreamEdgeRouting::Singleton { object_name } => object_name.clone(),
                StreamEdgeRouting::PerStream | StreamEdgeRouting::Sharded { .. } => {
                    let header_name = req
                        .headers()
                        .get("x-stream-name")
                        .ok()
                        .flatten()
                        .map(|s| s.trim().to_owned())
                        .filter(|s| !s.is_empty());
                    match header_name {
                        Some(stream_name) => self.object_name_for(&stream_name),
                        None => String::from(DEFAULT_STREAM_OBJECT_NAME),
                    }
                }
            }
        } else {
            let prefix = self.route_prefix.trim_end_matches('/');
            let stripped = if !prefix.is_empty() {
                path.strip_prefix(prefix).unwrap_or(&path)
            } else {
                path.as_str()
            };
            let stream_name = stripped.trim_start_matches('/');
            if stream_name.is_empty() {
                let body =
                    json!({ "error": format!("missing stream name in path: {path}") }).to_string();
                let mut resp = worker::Response::error(body, 400)?;
                resp.headers_mut().set("content-type", "application/json")?;
                return Ok(resp);
            }
            self.object_name_for(stream_name)
        };

        let namespace = env.durable_object(&self.binding)?;
        let stub = namespace.id_from_name(&object_name)?.get_stub()?;
        stub.fetch_with_request(req).await
    }
}
