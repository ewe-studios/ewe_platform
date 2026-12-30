//! Transport-neutral configuration, protocol re-exports, and shared Hypertext Transfer Protocol (HTTP) adapter.

use derive_more::{Display, Error};
use foundation_context::Ctx;
use std::sync::Arc;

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

/// Shared HTTP dispatcher for Durable Streams across native and WebAssembly (Wasm) hosts.
pub struct StreamHttpAdapter {
    service: Arc<DurableService<DurableStream>>,
    ctx: Ctx,
    config: StreamServerConfig,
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
        }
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

    /// Dispatches one HTTP request against the underlying [`DurableService`].
    pub async fn handle_request(&self, req: StreamHttpRequest) -> StreamHttpResponse {
        handle_stream_http_request(&self.service, &self.ctx, &self.config, req).await
    }
}

/// Dispatches one [`StreamHttpRequest`] against `service` using `ctx` and `config`.
#[allow(clippy::unused_async)]
pub async fn handle_stream_http_request(
    _service: &DurableService<DurableStream>,
    _ctx: &Ctx,
    _config: &StreamServerConfig,
    _req: StreamHttpRequest,
) -> StreamHttpResponse {
    todo!("Story 11 Step 2")
}
