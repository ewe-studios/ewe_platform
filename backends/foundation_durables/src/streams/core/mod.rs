//! Transport-neutral configuration, protocol re-exports, and shared Hypertext Transfer Protocol (HTTP) adapter.

use base64::Engine as _;
use core::future::Future;
use core::pin::Pin;
use core::str::FromStr;
use core::task::{Context, Poll, Waker};
use core::time::Duration;
use derive_more::{Display, Error};
use foundation_auth::{ActionKind, Audience, AuthDecision, AuthRequest, Authorizer, PrincipalKind};
use foundation_compact::rng::Rng;
use foundation_compact::time::unix_millis;
use foundation_context::Ctx;
use foundation_core::durable::promises::shared::{GuardAuditEntry, GuardAuditStatus};
use foundation_core::durable::streams::cache::{etag, generate_cursor, CachePolicy, CursorConfig};
use foundation_core::durable::streams::BadRequestKind;
use foundation_http::shared::durable::parse::{
    decode_offset, encode_offset, parse_expires_at, parse_offset, parse_producer,
    parse_stream_closed, parse_stream_seq, parse_sub_offset, parse_ttl,
};
use foundation_http::shared::durable::status::{error_kind, header, status_for};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub use foundation_core::durable::streams::client::{
    ClientConfig, ClientError, ClientTransport, DurableClient, DynamicHeaders, ProducerBuilder,
    ProducerConfig, ReadChunk, ReadMode, ReadResult, RetryPolicy, StreamHandle,
};
pub use foundation_core::durable::streams::sql::{
    BlockStore, Durability, FlushReport, SqlExecutor, SqlVfs, SqlVfsConfig, VacuumReport,
};
pub use foundation_core::durable::streams::{
    AppendKind, AppendOutcome, AppendRequest, Chunk, CloseRequest, ContentType, CreateOutcome,
    CreateSpec, DeleteOutcome, DurableLimits, DurableService, DurableStream, DurableStreamVfs,
    Expiry, ForkSpec, MemoryVfs, Producer, ProducerId, ReadFrom, ReadLimit, ReadPage, ReadRequest,
    ResumeCursor, StoreError, StreamHead, StreamName, StreamOffset, StreamSeq, VfsError,
};

/// Default HTTP route prefix for Durable Streams endpoints.
pub const DEFAULT_STREAM_ROUTE_PREFIX: &str = "/v1/streams";

/// Default WebSocket (WS) upgrade path for Durable Streams endpoints.
pub const DEFAULT_STREAM_WS_PATH: &str = "/v1/streams/__ws";

/// Default maximum Server-Sent Events (SSE) response buffer size in bytes.
///
/// Matches the default nginx `client_max_body_size` of 1 MiB.
pub const DEFAULT_MAX_SSE_RESPONSE_BYTES: usize = 1_048_576;

/// Identifies the storage backend backing a stream host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamBackendKind {
    /// In-memory Virtual File System (VFS).
    Memory,
    /// Local filesystem VFS (`FileVfs`).
    File,
    /// Structured Query Language (SQL) VFS (`SqlVfs`) over SQLite, PostgreSQL, D1, or Durable Object (DO) SQLite.
    Sql,
    /// Amazon Simple Storage Service (S3) object VFS (`S3Vfs`).
    S3,
    /// Cloudflare R2 object VFS (`R2Vfs`).
    R2,
    /// Caller-supplied custom [`DurableStreamVfs`].
    Custom,
}

impl StreamBackendKind {
    /// Returns the stable lowercase label for health and diagnostic responses.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Memory => "memory",
            Self::File => "file",
            Self::Sql => "sql",
            Self::S3 => "s3",
            Self::R2 => "r2",
            Self::Custom => "custom",
        }
    }
}

/// Transport-neutral host configuration for Durable Streams servers and Workers.
#[derive(Clone, Debug)]
pub struct StreamServerConfig {
    /// Protocol limits applied by [`DurableService`].
    pub limits: DurableLimits,
    /// Uniform Resource Locator (URL) path prefix stripped before parsing [`StreamName`].
    pub route_prefix: String,
    /// WebSocket upgrade path on native hosts.
    pub ws_path: String,
    /// Enables WebSocket serving on native hosts.
    pub enable_websocket: bool,
    /// Enables `ewe.durable.v1.DurableStreamService` `ConnectRPC` serving.
    pub enable_connectrpc: bool,
    /// Maximum Server-Sent Events (SSE) buffer bytes emitted per single HTTP response.
    ///
    /// Defaults to `1_048_576` bytes, matching the default nginx body size.
    pub max_sse_response_bytes: usize,
}

impl Default for StreamServerConfig {
    fn default() -> Self {
        Self {
            limits: DurableLimits::default(),
            route_prefix: String::from(DEFAULT_STREAM_ROUTE_PREFIX),
            ws_path: String::from(DEFAULT_STREAM_WS_PATH),
            enable_websocket: true,
            enable_connectrpc: true,
            max_sse_response_bytes: DEFAULT_MAX_SSE_RESPONSE_BYTES,
        }
    }
}

impl StreamServerConfig {
    /// Replaces the [`DurableLimits`] configuration.
    #[must_use]
    pub fn with_limits(mut self, limits: DurableLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Replaces the URL route prefix stripped before parsing [`StreamName`].
    #[must_use]
    pub fn with_route_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.route_prefix = prefix.into();
        self
    }

    /// Replaces the native WebSocket upgrade path.
    #[must_use]
    pub fn with_ws_path(mut self, path: impl Into<String>) -> Self {
        self.ws_path = path.into();
        self
    }

    /// Enables or disables native WebSocket serving.
    #[must_use]
    pub const fn with_websocket(mut self, enabled: bool) -> Self {
        self.enable_websocket = enabled;
        self
    }

    /// Enables or disables `ConnectRPC` serving.
    #[must_use]
    pub const fn with_connectrpc(mut self, enabled: bool) -> Self {
        self.enable_connectrpc = enabled;
        self
    }

    /// Replaces the maximum SSE response buffer size in bytes.
    #[must_use]
    pub const fn with_max_sse_response_bytes(mut self, bytes: usize) -> Self {
        self.max_sse_response_bytes = bytes;
        self
    }

    /// Validates configuration bounds and route paths.
    ///
    /// # Errors
    ///
    /// Returns [`StreamHostError::InvalidConfig`] when any limit is zero or a route path is malformed.
    pub fn validate(&self) -> Result<(), StreamHostError> {
        if self.limits.max_body_bytes == 0 {
            return Err(StreamHostError::InvalidConfig(String::from(
                "limits.max_body_bytes must be greater than zero",
            )));
        }
        if self.max_sse_response_bytes == 0 {
            return Err(StreamHostError::InvalidConfig(String::from(
                "max_sse_response_bytes must be greater than zero",
            )));
        }
        if !self.route_prefix.is_empty() && !self.route_prefix.starts_with('/') {
            return Err(StreamHostError::InvalidConfig(String::from(
                "route_prefix must be empty or start with '/'",
            )));
        }
        if self.enable_websocket && !self.ws_path.starts_with('/') {
            return Err(StreamHostError::InvalidConfig(String::from(
                "ws_path must start with '/' when WebSocket is enabled",
            )));
        }
        Ok(())
    }
}

/// Errors produced by Durable Streams host configuration, binding, and storage layers.
#[derive(Debug, Display, Error)]
pub enum StreamHostError {
    /// Host configuration failed validation.
    #[display("invalid stream host config: {_0}")]
    InvalidConfig(#[error(not(source))] String),
    /// Listener binding or server startup failed.
    #[display("stream host bind error: {_0}")]
    Bind(#[error(not(source))] String),
    /// Backing storage initialization or operation failed.
    #[display("stream host storage error: {_0}")]
    Storage(#[error(not(source))] String),
    /// Protocol store operation returned a [`StoreError`].
    #[display("stream store error: {_0}")]
    Store(StoreError),
}

impl From<StoreError> for StreamHostError {
    fn from(err: StoreError) -> Self {
        Self::Store(err)
    }
}

/// Transport-neutral HTTP request passed to [`StreamHttpAdapter`].
#[derive(Clone, Debug)]
pub struct StreamHttpRequest {
    /// HTTP method (`GET`, `HEAD`, `PUT`, `POST`, `DELETE`, `OPTIONS`).
    pub method: String,
    /// Request path without query string (for example `"/v1/streams/orders"`).
    pub path: String,
    /// Optional raw query string without a leading `?`.
    pub query: Option<String>,
    /// Request headers as `(name, value)` pairs.
    pub headers: Vec<(String, String)>,
    /// Request body bytes, bounded by `DurableLimits::max_body_bytes`.
    pub body: Vec<u8>,
}

/// Transport-neutral HTTP response returned by [`StreamHttpAdapter`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamHttpResponse {
    /// HTTP status code.
    pub status: u16,
    /// Response headers in wire order.
    pub headers: Vec<(String, String)>,
    /// Response body bytes.
    pub body: Vec<u8>,
}

impl StreamHttpResponse {
    /// Returns the first header value whose name matches `name` without case.
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// Boxed future returned by [`StreamGuardAuditRecorder`] methods.
pub type StreamAuditFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, String>> + Send + 'a>>;

/// Server-boundary guard audit recorder for Durable Streams servers.
pub trait StreamGuardAuditRecorder: Send + Sync {
    /// Persists a new [`GuardAuditEntry`] (`AuthorizationDenied` or `Pending` mutation audit).
    fn record(&self, entry: GuardAuditEntry) -> StreamAuditFuture<'_, GuardAuditEntry>;

    /// Transitions a `Pending` [`GuardAuditEntry`] to `Succeeded` or `Failed`.
    fn update_outcome<'a>(
        &'a self,
        audit_id: &'a str,
        status: GuardAuditStatus,
        reason: Option<String>,
        updated_at_ms: u64,
    ) -> StreamAuditFuture<'a, GuardAuditEntry>;

    /// Lists recorded [`GuardAuditEntry`] items in insertion order.
    fn list(&self) -> StreamAuditFuture<'_, Vec<GuardAuditEntry>>;
}

/// Default in-memory [`StreamGuardAuditRecorder`] used when an authorizer is attached.
#[derive(Default)]
pub struct InMemoryStreamGuardAuditRecorder {
    entries: Mutex<Vec<GuardAuditEntry>>,
}

impl InMemoryStreamGuardAuditRecorder {
    /// Creates an empty in-memory guard audit recorder.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns a synchronous snapshot of all recorded [`GuardAuditEntry`] items.
    #[must_use]
    pub fn snapshot(&self) -> Vec<GuardAuditEntry> {
        self.entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

impl StreamGuardAuditRecorder for InMemoryStreamGuardAuditRecorder {
    fn record(&self, entry: GuardAuditEntry) -> StreamAuditFuture<'_, GuardAuditEntry> {
        let mut guard = self
            .entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.push(entry.clone());
        Box::pin(async move { Ok(entry) })
    }

    fn update_outcome<'a>(
        &'a self,
        audit_id: &'a str,
        status: GuardAuditStatus,
        reason: Option<String>,
        updated_at_ms: u64,
    ) -> StreamAuditFuture<'a, GuardAuditEntry> {
        let mut guard = self
            .entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let result = if let Some(entry) = guard.iter_mut().find(|e| e.audit_id == audit_id) {
            entry.status = status;
            entry.reason = reason;
            entry.updated_at_ms = updated_at_ms;
            Ok(entry.clone())
        } else {
            Err(format!("unknown guard audit entry: {audit_id}"))
        };
        Box::pin(async move { result })
    }

    fn list(&self) -> StreamAuditFuture<'_, Vec<GuardAuditEntry>> {
        let snapshot = self.snapshot();
        Box::pin(async move { Ok(snapshot) })
    }
}

/// Shared HTTP dispatcher for Durable Streams across native and WebAssembly (Wasm) hosts.
pub struct StreamHttpAdapter {
    service: Arc<DurableService<DurableStream>>,
    ctx: Ctx,
    config: StreamServerConfig,
    authorizer: Option<Arc<dyn Authorizer>>,
    audit_recorder: Option<Arc<dyn StreamGuardAuditRecorder>>,
}

impl StreamHttpAdapter {
    /// Creates a new [`StreamHttpAdapter`] wrapping `service`, `ctx`, and `config`.
    #[must_use]
    pub fn new(
        service: Arc<DurableService<DurableStream>>,
        ctx: Ctx,
        config: StreamServerConfig,
    ) -> Self {
        Self {
            service,
            ctx,
            config,
            authorizer: None,
            audit_recorder: None,
        }
    }

    /// Attaches an optional [`Authorizer`] to guard stream HTTP requests.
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

    /// Returns the active [`StreamGuardAuditRecorder`], if any.
    #[must_use]
    pub const fn guard_audit_recorder(&self) -> Option<&Arc<dyn StreamGuardAuditRecorder>> {
        self.audit_recorder.as_ref()
    }

    /// Dispatches one HTTP request against the underlying [`DurableService`].
    pub async fn handle_request(&self, req: StreamHttpRequest) -> StreamHttpResponse {
        handle_stream_http_request_with_authz(
            &self.service,
            &self.ctx,
            &self.config,
            self.authorizer.as_deref(),
            self.audit_recorder.as_deref(),
            req,
        )
        .await
    }
}

/// Dispatches one [`StreamHttpRequest`] against `service` using `ctx` and `config`.
pub async fn handle_stream_http_request(
    service: &DurableService<DurableStream>,
    ctx: &Ctx,
    config: &StreamServerConfig,
    req: StreamHttpRequest,
) -> StreamHttpResponse {
    handle_stream_http_request_with_authz(service, ctx, config, None, None, req).await
}

fn parse_stream_audience(raw: Option<&str>) -> Audience {
    match raw.map(str::trim) {
        Some(v) if v.eq_ignore_ascii_case("human") => Audience::Human,
        Some(v) if v.eq_ignore_ascii_case("agent") => Audience::Agent,
        Some(v) if v.eq_ignore_ascii_case("worker") => Audience::Worker,
        _ => Audience::Any,
    }
}

fn stream_audit_id(ctx: &Ctx, now_ms: u64) -> String {
    let rand_val = {
        let rng = ctx.rng();
        #[allow(clippy::redundant_closure_for_method_calls)]
        let mut guard = rng.lock().unwrap_or_else(|err| err.into_inner());
        guard.next_u64()
    };
    format!("saud-{now_ms:016x}-{rand_val:016x}")
}

fn stream_authz_error_response(status: u16, kind: &str, message: &str) -> StreamHttpResponse {
    let mut headers = base_headers();
    headers.push((String::from(header::ERROR_KIND), kind.to_owned()));
    headers.push((
        String::from("Content-Type"),
        String::from("application/json"),
    ));
    let body = serde_json::json!({
        "code": kind,
        "message": message,
    })
    .to_string()
    .into_bytes();
    StreamHttpResponse {
        status,
        headers,
        body,
    }
}

/// Dispatches one [`StreamHttpRequest`] with optional [`Authorizer`] and [`StreamGuardAuditRecorder`].
#[allow(clippy::too_many_lines)]
pub async fn handle_stream_http_request_with_authz(
    service: &DurableService<DurableStream>,
    ctx: &Ctx,
    config: &StreamServerConfig,
    authorizer: Option<&dyn Authorizer>,
    audit_recorder: Option<&dyn StreamGuardAuditRecorder>,
    req: StreamHttpRequest,
) -> StreamHttpResponse {
    let method = req.method.to_ascii_uppercase();
    let clean_path = req.path.trim_end_matches('/');

    if method == "GET" && clean_path == "/healthz" {
        return StreamHttpResponse {
            status: 200,
            headers: vec![(
                String::from("Content-Type"),
                String::from("application/json"),
            )],
            body: br#"{"status":"ok"}"#.to_vec(),
        };
    }

    if method == "OPTIONS" {
        return StreamHttpResponse {
            status: 204,
            headers: cors_preflight_headers(),
            body: Vec::new(),
        };
    }

    if req.body.len() > service.limits().max_body_bytes {
        return payload_too_large_response();
    }

    let now_ms = u64::try_from(unix_millis(ctx.clock().wall_now()).max(0)).unwrap_or(0);
    let mut pending_audit_id: Option<String> = None;

    if let Some(authz) = authorizer {
        let (action_name, action_kind) = match method.as_str() {
            "GET" | "HEAD" => ("streams.read", ActionKind::Read),
            "PUT" => ("streams.create", ActionKind::Write),
            "POST" => ("streams.append", ActionKind::Write),
            "DELETE" => ("streams.delete", ActionKind::Destructive),
            _ => {
                return StreamHttpResponse {
                    status: 405,
                    headers: base_headers(),
                    body: b"method not allowed".to_vec(),
                };
            }
        };

        let principal_kind = header_value(&req.headers, "x-principal-kind")
            .and_then(|v| PrincipalKind::from_str(v.trim()).ok());
        let subject = header_value(&req.headers, "x-principal-subject")
            .map_or_default(str::trim)
            .to_owned();
        let resource_scope = header_value(&req.headers, "x-action-scope")
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_owned);
        let audience = parse_stream_audience(header_value(&req.headers, "x-audience"));
        let approval_id = header_value(&req.headers, "x-approval-id")
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_owned);

        let auth_req = AuthRequest {
            principal_kind,
            subject: subject.clone(),
            action_name: action_name.to_owned(),
            action_kind,
            audience,
            resource_scope: resource_scope.clone(),
            now_ms,
            approval_id: approval_id.clone(),
        };

        // Authorization runs strictly before checking whether the target stream exists.
        match authz.authorize(&auth_req).await {
            AuthDecision::Allow => {
                if matches!(action_kind, ActionKind::Write | ActionKind::Destructive) {
                    if let Some(recorder) = audit_recorder {
                        let audit_id = stream_audit_id(ctx, now_ms);
                        let entry = GuardAuditEntry {
                            audit_id: audit_id.clone(),
                            event_type: String::from("mutation_audit"),
                            status: GuardAuditStatus::Pending,
                            principal_kind: principal_kind.map_or_else(
                                || String::from("anonymous"),
                                |k| k.as_str().to_owned(),
                            ),
                            principal_subject: subject,
                            action_name: action_name.to_owned(),
                            action_kind: action_kind.as_str().to_owned(),
                            resource_scope,
                            approval_id,
                            reason: None,
                            occurred_at_ms: now_ms,
                            updated_at_ms: now_ms,
                            details: serde_json::json!({}),
                        };
                        if let Err(err) = recorder.record(entry).await {
                            return stream_authz_error_response(500, "audit_failure", &err);
                        }
                        pending_audit_id = Some(audit_id);
                    }
                }
            }
            AuthDecision::Deny { reason } => {
                if let Some(recorder) = audit_recorder {
                    let entry = GuardAuditEntry {
                        audit_id: stream_audit_id(ctx, now_ms),
                        event_type: String::from("authorization_denied"),
                        status: GuardAuditStatus::Recorded,
                        principal_kind: principal_kind
                            .map_or_else(|| String::from("anonymous"), |k| k.as_str().to_owned()),
                        principal_subject: subject,
                        action_name: action_name.to_owned(),
                        action_kind: action_kind.as_str().to_owned(),
                        resource_scope,
                        approval_id,
                        reason: Some(reason.clone()),
                        occurred_at_ms: now_ms,
                        updated_at_ms: now_ms,
                        details: serde_json::json!({}),
                    };
                    if let Err(err) = recorder.record(entry).await {
                        return stream_authz_error_response(500, "audit_failure", &err);
                    }
                }
                return stream_authz_error_response(403, "permission_denied", &reason);
            }
            AuthDecision::RequireApproval { reason, .. } => {
                return stream_authz_error_response(412, "approval_required", &reason);
            }
        }
    }

    let name = match extract_stream_name(&req.path, &config.route_prefix) {
        Ok(name) => name,
        Err(err) => {
            if let (Some(audit_id), Some(recorder)) = (&pending_audit_id, audit_recorder) {
                let done_ms =
                    u64::try_from(unix_millis(ctx.clock().wall_now()).max(0)).unwrap_or(now_ms);
                let _ = recorder
                    .update_outcome(
                        audit_id,
                        GuardAuditStatus::Failed,
                        Some(err.to_string()),
                        done_ms,
                    )
                    .await;
            }
            return error_to_http_response(&err);
        }
    };

    let result = match method.as_str() {
        "PUT" => handle_put(service, config, name, &req.headers, req.body).await,
        "POST" => handle_post(service, &name, &req.headers, req.body).await,
        "GET" => {
            if has_empty_offset(req.query.as_deref()) {
                Err(StoreError::BadRequest(BadRequestKind::Offset))
            } else {
                let queries = parse_query_map(req.query.as_deref());
                handle_get(service, ctx, config, &name, &req.headers, &queries).await
            }
        }
        "HEAD" => handle_head(service, &name).await,
        "DELETE" => handle_delete(service, &name).await,
        _ => Ok(StreamHttpResponse {
            status: 405,
            headers: base_headers(),
            body: b"method not allowed".to_vec(),
        }),
    };

    let resp = match result {
        Ok(resp) => resp,
        Err(err) => error_to_http_response(&err),
    };

    if let (Some(audit_id), Some(recorder)) = (&pending_audit_id, audit_recorder) {
        let done_ms = u64::try_from(unix_millis(ctx.clock().wall_now()).max(0)).unwrap_or(now_ms);
        let (status, reason) = if resp.status < 400 {
            (GuardAuditStatus::Succeeded, None)
        } else {
            (
                GuardAuditStatus::Failed,
                Some(format!("http status {}", resp.status)),
            )
        };
        if let Err(err) = recorder
            .update_outcome(audit_id, status, reason, done_ms)
            .await
        {
            return stream_authz_error_response(500, "audit_failure", &err);
        }
    }

    resp
}

/// Builds a `413 Payload Too Large` response matching the Durable Streams error contract.
#[must_use]
pub(crate) fn payload_too_large_response() -> StreamHttpResponse {
    let mut headers = base_headers();
    headers.push((
        String::from(header::ERROR_KIND),
        String::from("payload_too_large"),
    ));
    headers.push((
        String::from("Content-Type"),
        String::from("text/plain; charset=utf-8"),
    ));
    StreamHttpResponse {
        status: 413,
        headers,
        body: b"request body exceeds max_body_bytes".to_vec(),
    }
}

/// Maps a [`StoreError`] to a [`StreamHttpResponse`] with protocol error headers.
#[must_use]
pub(crate) fn error_to_http_response(error: &StoreError) -> StreamHttpResponse {
    let mut headers = base_headers();
    match error {
        StoreError::Fenced { current_epoch } => headers.push((
            String::from(header::PRODUCER_EPOCH),
            current_epoch.to_string(),
        )),
        StoreError::SequenceGap { expected, received } => {
            headers.push((
                String::from(header::PRODUCER_EXPECTED_SEQ),
                expected.to_string(),
            ));
            headers.push((
                String::from(header::PRODUCER_RECEIVED_SEQ),
                received.to_string(),
            ));
        }
        StoreError::RateLimited {
            retry_after: Some(delay),
        } => {
            headers.push((String::from("Retry-After"), delay.as_secs().to_string()));
        }
        StoreError::Closed { tail } => {
            headers.push((String::from(header::STREAM_CLOSED), String::from("true")));
            headers.push((
                String::from(header::STREAM_NEXT_OFFSET),
                encode_offset(tail),
            ));
        }
        _ => {}
    }
    headers.push((
        String::from(header::ERROR_KIND),
        String::from(error_kind(error)),
    ));
    headers.push((
        String::from("Content-Type"),
        String::from("text/plain; charset=utf-8"),
    ));
    StreamHttpResponse {
        status: status_for(error),
        headers,
        body: error.to_string().into_bytes(),
    }
}

/// Extracts and validates a [`StreamName`] from `path` after stripping `route_prefix`.
///
/// # Errors
///
/// Returns [`StoreError::BadRequest`] when the resulting name is invalid.
pub(crate) fn extract_stream_name(
    path: &str,
    route_prefix: &str,
) -> Result<StreamName, StoreError> {
    let path_only = path.split('?').next().unwrap_or(path);
    let prefix = route_prefix.trim_end_matches('/');
    let stripped = if prefix.is_empty() {
        path_only
    } else {
        path_only.strip_prefix(prefix).unwrap_or(path_only)
    };
    let raw = stripped.trim_start_matches('/');
    StreamName::parse(raw)
}

/// Returns `true` when the raw query string contains an empty `offset=` parameter.
#[must_use]
pub(crate) fn has_empty_offset(query: Option<&str>) -> bool {
    query.is_some_and(|q| q.split('&').any(|pair| pair == "offset="))
}

/// Parses a raw query string (without leading `?`) into key-value pairs.
#[must_use]
pub(crate) fn parse_query_map(query: Option<&str>) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let Some(raw) = query else {
        return map;
    };
    for pair in raw.split('&') {
        if pair.is_empty() {
            continue;
        }
        if let Some((k, v)) = pair.split_once('=') {
            map.insert(k.to_owned(), v.to_owned());
        } else {
            map.insert(pair.to_owned(), String::new());
        }
    }
    map
}

/// Returns `true` when `content_type` requires base64 encoding in SSE data events.
#[must_use]
pub(crate) fn is_binary_content_type(content_type: &ContentType) -> bool {
    !(content_type.is_json() || content_type.as_str().starts_with("text/"))
}

/// Renders one [`ReadPage`] into its wire body bytes.
#[must_use]
pub(crate) fn render_page_body(content_type: &ContentType, page: &ReadPage) -> Vec<u8> {
    let mut body = Vec::new();
    if content_type.is_json() {
        body.push(b'[');
        for (index, chunk) in page.chunks.iter().enumerate() {
            if index > 0 {
                body.push(b',');
            }
            body.extend_from_slice(chunk.as_bytes());
        }
        body.push(b']');
    } else {
        for chunk in &page.chunks {
            body.extend_from_slice(chunk.as_bytes());
        }
    }
    body
}

/// Formats one Server-Sent Events (SSE) `data` frame.
#[must_use]
pub(crate) fn sse_data_event(payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + 16);
    out.extend_from_slice(b"event: data\n");
    let mut start = 0;
    let mut index = 0;
    let mut wrote_any = false;
    while index < payload.len() {
        if matches!(payload[index], b'\r' | b'\n') {
            out.extend_from_slice(b"data:");
            out.extend_from_slice(&payload[start..index]);
            out.push(b'\n');
            wrote_any = true;
            if payload[index] == b'\r' && payload.get(index + 1) == Some(&b'\n') {
                index += 1;
            }
            start = index + 1;
        }
        index += 1;
    }
    if start < payload.len() || !wrote_any {
        out.extend_from_slice(b"data:");
        out.extend_from_slice(&payload[start..]);
        out.push(b'\n');
    }
    out.push(b'\n');
    out
}

/// Formats one SSE `control` frame.
#[must_use]
pub(crate) fn sse_control_event(json: &str) -> Vec<u8> {
    format!("event: control\ndata:{json}\n\n").into_bytes()
}

/// Builds the JSON payload for one SSE `control` event.
#[must_use]
pub(crate) fn sse_control_json(
    next: &StreamOffset,
    cursor: Option<u64>,
    up_to_date: bool,
    closed: bool,
) -> String {
    let mut object = serde_json::Map::new();
    object.insert(
        String::from("streamNextOffset"),
        serde_json::Value::String(encode_offset(next)),
    );
    if let Some(cursor) = cursor {
        object.insert(
            String::from("streamCursor"),
            serde_json::Value::String(cursor.to_string()),
        );
    }
    if up_to_date {
        object.insert(String::from("upToDate"), serde_json::Value::Bool(true));
    }
    if closed {
        object.insert(String::from("streamClosed"), serde_json::Value::Bool(true));
    }
    serde_json::Value::Object(object).to_string()
}

/// Computes the next CDN collapsing cursor using the injected clock and entropy in `ctx`.
#[must_use]
pub(crate) fn cursor_value(ctx: &Ctx, client: Option<u64>) -> u64 {
    let now = u64::try_from(unix_millis(ctx.clock().wall_now()).max(0)).unwrap_or(0) / 1_000;
    let jitter = {
        let rng = ctx.rng();
        #[allow(clippy::redundant_closure_for_method_calls)]
        let mut rng = rng.lock().unwrap_or_else(|err| err.into_inner());
        (rng.next_u64() % 3600) + 1
    };
    generate_cursor(client, now, &CursorConfig::default(), jitter)
}

/// One-shot future that wakes when a stream appends or closes.
pub(crate) struct AppendWait {
    fired: Arc<AtomicBool>,
    waker: Arc<Mutex<Option<Waker>>>,
}

impl Future for AppendWait {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.fired.load(Ordering::SeqCst) {
            return Poll::Ready(());
        }
        *self
            .waker
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(cx.waker().clone());
        if self.fired.load(Ordering::SeqCst) {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    }
}

/// Registers a wake callback on the stream notifier before performing a read.
#[must_use]
pub(crate) fn append_wait(
    service: &DurableService<DurableStream>,
    name: &StreamName,
) -> AppendWait {
    let fired = Arc::new(AtomicBool::new(false));
    let waker: Arc<Mutex<Option<Waker>>> = Arc::new(Mutex::new(None));
    match service.notifier(name) {
        Some(notifier) => {
            let fired_flag = Arc::clone(&fired);
            let slot = Arc::clone(&waker);
            notifier.register(Box::new(move || {
                fired_flag.store(true, Ordering::SeqCst);
                if let Some(w) = slot
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .take()
                {
                    w.wake();
                }
            }));
        }
        None => fired.store(true, Ordering::SeqCst),
    }
    AppendWait { fired, waker }
}

struct First<A, B> {
    first: A,
    second: B,
}

impl<A, B> Future for First<A, B>
where
    A: Future<Output = ()> + Unpin,
    B: Future<Output = ()> + Unpin,
{
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let this = self.get_mut();
        if Pin::new(&mut this.first).poll(cx).is_ready() {
            return Poll::Ready(());
        }
        if Pin::new(&mut this.second).poll(cx).is_ready() {
            return Poll::Ready(());
        }
        Poll::Pending
    }
}

/// Parks until `wait` fires or `timeout` elapses on the injected `ctx` timer.
pub(crate) async fn wait_or_timeout(wait: AppendWait, timeout: Duration, ctx: &Ctx) {
    let Ok(timer) = ctx.try_timer() else {
        return;
    };
    let deadline = ctx.clock().now() + timeout;
    let sleep = timer.sleep_until(ctx.fork(), deadline);
    First {
        first: wait,
        second: sleep,
    }
    .await;
}

pub(crate) fn base_headers() -> Vec<(String, String)> {
    vec![
        (String::from("X-Content-Type-Options"), String::from("nosniff")),
        (
            String::from("Cross-Origin-Resource-Policy"),
            String::from("cross-origin"),
        ),
        (
            String::from("Access-Control-Expose-Headers"),
            String::from(
                "Stream-Next-Offset, Stream-Cursor, Stream-Up-To-Date, Stream-Closed, ETag, Location, X-Error-Kind",
            ),
        ),
    ]
}

fn cors_preflight_headers() -> Vec<(String, String)> {
    let mut headers = base_headers();
    headers.push((
        String::from("Access-Control-Allow-Origin"),
        String::from("*"),
    ));
    headers.push((
        String::from("Access-Control-Allow-Methods"),
        String::from("GET, HEAD, PUT, POST, DELETE, OPTIONS"),
    ));
    headers.push((
        String::from("Access-Control-Allow-Headers"),
        String::from("*"),
    ));
    headers.push((
        String::from("Access-Control-Expose-Headers"),
        String::from("*"),
    ));
    headers.push((
        String::from("Access-Control-Max-Age"),
        String::from("86400"),
    ));
    headers
}

fn header_value<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.as_str())
}

fn client_cursor(queries: &BTreeMap<String, String>) -> Option<u64> {
    queries.get("cursor").and_then(|v| v.parse::<u64>().ok())
}

async fn handle_put(
    service: &DurableService<DurableStream>,
    config: &StreamServerConfig,
    name: StreamName,
    headers: &[(String, String)],
    body: Vec<u8>,
) -> Result<StreamHttpResponse, StoreError> {
    let content_type = header_value(headers, "content-type")
        .map(ContentType::parse)
        .transpose()?;
    let closed = parse_stream_closed(header_value(headers, "stream-closed"));
    let ttl = header_value(headers, "stream-ttl")
        .map(parse_ttl)
        .transpose()?;
    let expires_at = header_value(headers, "stream-expires-at")
        .map(parse_expires_at)
        .transpose()?;
    let expires = Expiry::from_headers(ttl, expires_at)?;

    let fork_from = header_value(headers, "stream-forked-from");
    let fork_sub = header_value(headers, "stream-fork-sub-offset");
    if fork_sub.is_some() && fork_from.is_none() {
        return Err(StoreError::BadRequest(BadRequestKind::Fork));
    }
    let fork = fork_from
        .map(|source| -> Result<ForkSpec, StoreError> {
            let source = StreamName::parse(source.trim_start_matches('/'))?;
            let at = header_value(headers, "stream-fork-offset")
                .map(decode_offset)
                .transpose()?;
            let sub_offset = match fork_sub {
                Some(value) => parse_sub_offset(value)?,
                None => 0,
            };
            Ok(ForkSpec {
                source,
                at,
                sub_offset,
            })
        })
        .transpose()?;

    let spec = CreateSpec {
        content_type,
        expires,
        closed,
        initial: (!body.is_empty()).then(|| Chunk::new(body)),
        fork,
    };

    let outcome = service.create(name.clone(), spec).await?;
    let status = if outcome.created { 201 } else { 200 };
    let mut response_headers = base_headers();
    response_headers.push((
        String::from("Content-Type"),
        outcome.head.content_type.as_str().to_owned(),
    ));
    if outcome.created {
        let prefix = config.route_prefix.trim_end_matches('/');
        let location = if prefix.is_empty() {
            format!("/{}", name.as_str())
        } else {
            format!("{prefix}/{}", name.as_str())
        };
        response_headers.push((String::from("Location"), location));
    }
    response_headers.push((
        String::from(header::STREAM_NEXT_OFFSET),
        encode_offset(&outcome.head.tail),
    ));
    if outcome.head.closed {
        response_headers.push((String::from(header::STREAM_CLOSED), String::from("true")));
    }

    Ok(StreamHttpResponse {
        status,
        headers: response_headers,
        body: Vec::new(),
    })
}

async fn handle_post(
    service: &DurableService<DurableStream>,
    name: &StreamName,
    headers: &[(String, String)],
    body: Vec<u8>,
) -> Result<StreamHttpResponse, StoreError> {
    let close = parse_stream_closed(header_value(headers, "stream-closed"));
    let producer = parse_producer(
        header_value(headers, "producer-id"),
        header_value(headers, "producer-epoch"),
        header_value(headers, "producer-seq"),
    )?;
    let stream_seq = header_value(headers, "stream-seq").map(parse_stream_seq);

    let outcome = if body.is_empty() {
        if !close {
            return Err(StoreError::BadRequest(BadRequestKind::Body));
        }
        service
            .close(
                name,
                CloseRequest {
                    final_chunk: None,
                    producer: producer.clone(),
                },
            )
            .await?
    } else {
        let Some(ct_value) = header_value(headers, "content-type") else {
            return Err(StoreError::BadRequest(BadRequestKind::Body));
        };
        let content_type = ContentType::parse(ct_value)?;
        service
            .append(
                name,
                AppendRequest {
                    chunk: Chunk::new(body),
                    content_type: Some(content_type),
                    stream_seq,
                    producer: producer.clone(),
                    close,
                },
            )
            .await?
    };

    let mut response_headers = base_headers();
    response_headers.push((
        String::from(header::STREAM_NEXT_OFFSET),
        encode_offset(&outcome.cursor.next),
    ));
    if let Some(producer) = &producer {
        response_headers.push((
            String::from(header::PRODUCER_EPOCH),
            producer.epoch.to_string(),
        ));
        response_headers.push((
            String::from(header::PRODUCER_SEQ),
            outcome.producer_seq.unwrap_or(producer.seq).to_string(),
        ));
    }
    if outcome.closed {
        response_headers.push((String::from(header::STREAM_CLOSED), String::from("true")));
    }

    let status = match outcome.kind {
        AppendKind::Created => 200,
        AppendKind::Duplicate => 204,
    };

    Ok(StreamHttpResponse {
        status,
        headers: response_headers,
        body: Vec::new(),
    })
}

async fn handle_get(
    service: &DurableService<DurableStream>,
    ctx: &Ctx,
    config: &StreamServerConfig,
    name: &StreamName,
    headers: &[(String, String)],
    queries: &BTreeMap<String, String>,
) -> Result<StreamHttpResponse, StoreError> {
    match queries.get("live").map(String::as_str) {
        None => handle_catch_up(service, ctx, name, headers, queries).await,
        Some("long-poll") => handle_long_poll(service, ctx, name, queries).await,
        Some("sse") => handle_sse(service, ctx, config, name, queries).await,
        Some(_) => Err(StoreError::BadRequest(BadRequestKind::Header)),
    }
}

async fn handle_catch_up(
    service: &DurableService<DurableStream>,
    ctx: &Ctx,
    name: &StreamName,
    headers: &[(String, String)],
    queries: &BTreeMap<String, String>,
) -> Result<StreamHttpResponse, StoreError> {
    let from = match queries.get("offset") {
        Some(value) => parse_offset(value)?,
        None => ReadFrom::Start,
    };
    let from_tail = matches!(from, ReadFrom::Tail);

    let head = service.head(name).await?;
    let page = service
        .read(
            name,
            ReadRequest {
                from,
                limit: ReadLimit::default(),
            },
        )
        .await?;

    let body = render_page_body(&head.content_type, &page);
    let closed = page.cursor.closed;
    let tag = etag(name.as_str(), 0, body.len() as u64, closed);
    if header_value(headers, "if-none-match") == Some(tag.as_str()) {
        let mut resp_headers = base_headers();
        resp_headers.push((String::from("ETag"), tag));
        resp_headers.push((
            String::from(header::STREAM_NEXT_OFFSET),
            encode_offset(&page.cursor.next),
        ));
        return Ok(StreamHttpResponse {
            status: 304,
            headers: resp_headers,
            body: Vec::new(),
        });
    }

    let mut response_headers = base_headers();
    response_headers.push((
        String::from("Content-Type"),
        head.content_type.as_str().to_owned(),
    ));
    response_headers.push((
        String::from(header::STREAM_NEXT_OFFSET),
        encode_offset(&page.cursor.next),
    ));
    if page.cursor.up_to_date {
        response_headers.push((
            String::from(header::STREAM_UP_TO_DATE),
            String::from("true"),
        ));
    }
    if closed {
        response_headers.push((String::from(header::STREAM_CLOSED), String::from("true")));
    } else {
        response_headers.push((
            String::from(header::STREAM_CURSOR),
            cursor_value(ctx, client_cursor(queries)).to_string(),
        ));
    }
    response_headers.push((String::from("ETag"), tag));
    response_headers.push((
        String::from("Cache-Control"),
        if from_tail {
            CachePolicy::NoStore
        } else {
            CachePolicy::Public
        }
        .header_value()
        .to_owned(),
    ));

    Ok(StreamHttpResponse {
        status: 200,
        headers: response_headers,
        body,
    })
}

async fn handle_long_poll(
    service: &DurableService<DurableStream>,
    ctx: &Ctx,
    name: &StreamName,
    queries: &BTreeMap<String, String>,
) -> Result<StreamHttpResponse, StoreError> {
    let Some(value) = queries.get("offset") else {
        return Err(StoreError::BadRequest(BadRequestKind::Offset));
    };
    let from = parse_offset(value)?;
    let client = client_cursor(queries);
    let content_type = service.head(name).await?.content_type;

    let signal = append_wait(service, name);
    let mut page = service
        .read(
            name,
            ReadRequest {
                from,
                limit: ReadLimit::default(),
            },
        )
        .await?;

    if page.chunks.is_empty() && !page.cursor.closed {
        let timeout = Duration::from_millis(service.limits().long_poll_timeout_ms);
        wait_or_timeout(signal, timeout, ctx).await;
        page = service
            .read(
                name,
                ReadRequest {
                    from: ReadFrom::Offset(page.cursor.next.clone()),
                    limit: ReadLimit::default(),
                },
            )
            .await?;
    }

    let closed = page.cursor.closed;
    let mut headers = base_headers();
    headers.push((
        String::from(header::STREAM_NEXT_OFFSET),
        encode_offset(&page.cursor.next),
    ));
    if page.cursor.up_to_date || closed {
        headers.push((
            String::from(header::STREAM_UP_TO_DATE),
            String::from("true"),
        ));
    }
    if closed {
        headers.push((String::from(header::STREAM_CLOSED), String::from("true")));
    } else {
        headers.push((
            String::from(header::STREAM_CURSOR),
            cursor_value(ctx, client).to_string(),
        ));
    }
    headers.push((
        String::from("Cache-Control"),
        CachePolicy::NoCache.header_value().to_owned(),
    ));

    if page.chunks.is_empty() {
        return Ok(StreamHttpResponse {
            status: 204,
            headers,
            body: Vec::new(),
        });
    }

    headers.push((
        String::from("Content-Type"),
        content_type.as_str().to_owned(),
    ));
    Ok(StreamHttpResponse {
        status: 200,
        headers,
        body: render_page_body(&content_type, &page),
    })
}

async fn handle_sse(
    service: &DurableService<DurableStream>,
    ctx: &Ctx,
    config: &StreamServerConfig,
    name: &StreamName,
    queries: &BTreeMap<String, String>,
) -> Result<StreamHttpResponse, StoreError> {
    let from = match queries.get("offset") {
        Some(value) => parse_offset(value)?,
        None => ReadFrom::Start,
    };
    let head = service.head(name).await?;
    let page = service
        .read(
            name,
            ReadRequest {
                from,
                limit: ReadLimit::default(),
            },
        )
        .await?;

    let binary = is_binary_content_type(&head.content_type);
    let mut headers = base_headers();
    headers.push((
        String::from("Content-Type"),
        String::from("text/event-stream"),
    ));
    headers.push((
        String::from("Cache-Control"),
        CachePolicy::NoCache.header_value().to_owned(),
    ));
    if binary {
        headers.push((
            String::from(header::STREAM_SSE_DATA_ENCODING),
            String::from("base64"),
        ));
    }

    let mut body = Vec::new();
    let cap = config.max_sse_response_bytes;
    if !page.chunks.is_empty() {
        let raw = render_page_body(&head.content_type, &page);
        let payload = if binary {
            base64::engine::general_purpose::STANDARD
                .encode(raw)
                .into_bytes()
        } else {
            raw
        };
        let frame = sse_data_event(&payload);
        if body.len().saturating_add(frame.len()) <= cap {
            body.extend_from_slice(&frame);
        }
    }

    let closed = page.cursor.closed;
    let cursor = (!closed).then(|| cursor_value(ctx, client_cursor(queries)));
    let control = sse_control_event(&sse_control_json(
        &page.cursor.next,
        cursor,
        page.cursor.up_to_date || closed,
        closed,
    ));
    if body.len().saturating_add(control.len()) <= cap {
        body.extend_from_slice(&control);
    }

    Ok(StreamHttpResponse {
        status: 200,
        headers,
        body,
    })
}

async fn handle_head(
    service: &DurableService<DurableStream>,
    name: &StreamName,
) -> Result<StreamHttpResponse, StoreError> {
    let head = service.head(name).await?;
    let mut headers = base_headers();
    headers.push((
        String::from("Content-Type"),
        head.content_type.as_str().to_owned(),
    ));
    headers.push((
        String::from(header::STREAM_NEXT_OFFSET),
        encode_offset(&head.tail),
    ));
    headers.push((
        String::from("Cache-Control"),
        CachePolicy::NoStore.header_value().to_owned(),
    ));
    headers.push((
        String::from("ETag"),
        etag(name.as_str(), 0, offset_length(&head.tail), head.closed),
    ));
    if head.closed {
        headers.push((String::from(header::STREAM_CLOSED), String::from("true")));
    }
    match head.expires {
        Some(Expiry::Ttl(ttl)) => {
            headers.push((String::from(header::STREAM_TTL), ttl.as_secs().to_string()));
        }
        Some(Expiry::Absolute(millis)) => {
            if let Some(value) = format_expires_at(millis) {
                headers.push((String::from(header::STREAM_EXPIRES_AT), value));
            }
        }
        None => {}
    }

    Ok(StreamHttpResponse {
        status: 200,
        headers,
        body: Vec::new(),
    })
}

async fn handle_delete(
    service: &DurableService<DurableStream>,
    name: &StreamName,
) -> Result<StreamHttpResponse, StoreError> {
    service.delete(name).await?;
    Ok(StreamHttpResponse {
        status: 204,
        headers: base_headers(),
        body: Vec::new(),
    })
}

fn offset_length(offset: &StreamOffset) -> u64 {
    let bytes = offset.as_bytes();
    let take = bytes.len().min(8);
    let mut buf = [0_u8; 8];
    buf[8 - take..].copy_from_slice(&bytes[bytes.len() - take..]);
    u64::from_be_bytes(buf)
}

/// Formats UNIX milliseconds as an RFC 3339 UTC timestamp (`YYYY-MM-DDTHH:MM:SS.sssZ`).
fn format_expires_at(millis: i64) -> Option<String> {
    let secs = millis.div_euclid(1_000);
    let ms = millis.rem_euclid(1_000);
    let days = secs.div_euclid(86_400);
    let sod = secs.rem_euclid(86_400);
    let hour = sod / 3_600;
    let minute = (sod % 3_600) / 60;
    let second = sod % 60;

    let z = days.checked_add(719_468)?;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(month <= 2);

    if ms == 0 {
        Some(format!(
            "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z"
        ))
    } else {
        Some(format!(
            "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{ms:03}Z"
        ))
    }
}
