# Feature: Durable Streams hosts, worker runtime, and unified client in `foundation_durables`

## Glossary

| Term | Definition |
| --- | --- |
| Application Programming Interface (API) | A set of Rust traits, structs, and methods that callers use to interact with a subsystem. |
| Cloudflare D1 | A serverless Structured Query Language (SQL) database service provided by Cloudflare Workers. |
| Cloudflare R2 | A Simple Storage Service (S3)-compatible object storage service provided by Cloudflare. |
| Continuous Integration (CI) | The automated build, lint, and test pipeline configured in `ci/packages.toml`. |
| Cross-Origin Resource Sharing (CORS) | A Hypertext Transfer Protocol (HTTP) header mechanism that lets browsers send requests across origins. |
| Domain-Specific Language (DSL) | The structured `given_*`, `when_*`, `then_*`, and `and_*` helpers used in acceptance tests. |
| Durable Object (DO) | A stateful Cloudflare Workers actor that runs one authoritative SQLite store and supports `alarm()` wakeups. |
| Entity Tag (ETag) | An HTTP response header that identifies a stream read version for conditional `If-None-Match` checks. |
| Hypertext Transfer Protocol (HTTP) | The wire transport protocol for Durable Streams REST routes, Server-Sent Events, and ConnectRPC calls. |
| JavaScript (JS) | The scripting runtime language used by browsers and Cloudflare Workers bindings. |
| JavaScript Object Notation (JSON) | A text data format used by JSON streams, WebSocket frames, and health endpoints. |
| Privacy-Enhanced Mail (PEM) | A Base64-encoded file format used for Transport Layer Security (TLS) certificates and private keys. |
| Quick UDP Internet Connections (QUIC) | The encrypted transport protocol underlying HTTP/3 over User Datagram Protocol (UDP). |
| Remote Procedure Call (RPC) | A typed network request and response exchange over Connect, gRPC, or gRPC-Web. |
| Representational State Transfer (REST) | The HTTP method-and-header wire style (`PUT`, `POST`, `GET`, `HEAD`, `DELETE`) defined by Durable Streams. |
| Server-Sent Events (SSE) | A one-way HTTP streaming protocol (`text/event-stream`) that pushes live stream chunks to readers. |
| Simple Storage Service (S3) | An object storage protocol used by Amazon Web Services and compatible services. |
| Structured Query Language (SQL) | The relational database language used by `SqlVfs`, `DoSqlExecutor`, and `D1Executor`. |
| Time To Live (TTL) | A sliding expiration duration in seconds set by the `Stream-TTL` header. |
| Transmission Control Protocol (TCP) | The connection-oriented network protocol used by HTTP/1.1, HTTP/2, and WebSocket listeners. |
| Transport Layer Security (TLS) | The cryptographic protocol securing HTTP/3 QUIC connections. |
| Uniform Resource Locator (URL) | The network address string used to target a stream server or endpoint. |
| User Datagram Protocol (UDP) | The datagram network protocol used by HTTP/3 QUIC listeners. |
| Virtual File System (VFS) | The swappable byte-and-metadata storage trait (`DurableStreamVfs`) under `DurableStream`. |
| WebAssembly (Wasm) | A portable compilation target verified in CI and executed by browsers and Cloudflare Workers. |
| WebSocket (WS) | A full-duplex protocol upgraded from HTTP for JSON frame stream operations. |

## Context

### 1. Module layout and Cargo feature gates

#### 1.1 Exact Rust module layout

Add `pub mod streams;` to `backends/foundation_durables/src/lib.rs` and create:

```text
backends/foundation_durables/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── promises/
│   └── streams/
│       ├── mod.rs
│       ├── core/
│       │   └── mod.rs
│       ├── native/
│       │   └── mod.rs
│       ├── worker/
│       │   └── mod.rs
│       └── client/
│           └── mod.rs
└── tests/
    └── stream_server/
        ├── main.rs
        ├── infra/
        │   ├── mod.rs
        │   └── dsl.rs
        └── acceptance/
            ├── mod.rs
            ├── http_adapter_specs.rs
            ├── native_server_specs.rs
            └── client_builder_specs.rs
```

`streams/mod.rs` exposes:
- `pub mod core;` (always compiled on native and WebAssembly (Wasm))
- `pub mod client;` (always compiled on native and Wasm)
- `#[cfg(not(target_family = "wasm"))] pub mod native;`
- `#[cfg(all(target_family = "wasm", feature = "worker"))] pub mod worker;`

#### 1.2 Exact Cargo dependencies, feature gates, lockfiles, and CI matrix

Keep all existing dependencies and features in `backends/foundation_durables/Cargo.toml` unchanged, and add:

```toml
[dependencies]
base64 = { workspace = true }
foundation_nativeapis = { workspace = true, optional = true, default-features = false }
```

Update `[features]` in `backends/foundation_durables/Cargo.toml` as follows:

```toml
[features]
default = ["multi"]
multi = [
    "foundation_core/multi",
    "foundation_http/multi",
    "foundation_connectrpc/rpc_multi",
]
h3 = [
    "multi",
    "foundation_http/quic",
    "foundation_connectrpc/h3",
]
native-file-vfs = [
    "dep:foundation_nativeapis",
    "foundation_nativeapis/vfs-native",
]
native-object-vfs = [
    "dep:foundation_nativeapis",
    "foundation_nativeapis/vfs-object-netio",
]
wasm-client = [
    "foundation_connectrpc/wasm-fetch",
    "dep:wasm-bindgen",
    "dep:wasm-bindgen-futures",
    "dep:web-sys",
    "dep:js-sys",
]
worker = [
    "dep:foundation_db",
    "dep:foundation_netio",
    "dep:worker",
    "dep:wasm-bindgen",
    "dep:wasm-bindgen-futures",
    "dep:web-sys",
    "dep:js-sys",
    "foundation_http/wasm-bindgen-http",
    "foundation_db/do-sql",
    "foundation_connectrpc/wasm-fetch",
]
worker-r2 = [
    "worker",
    "dep:foundation_nativeapis",
    "foundation_nativeapis/vfs-object-wasm",
]
testing = [
    "foundation_core/test-clock",
    "foundation_connectrpc/testing",
]

[[test]]
name = "stream_server"
path = "tests/stream_server/main.rs"
required-features = ["multi", "testing"]
```

Ensure `web-sys` features on `target_family = "wasm"` include `"Headers"`, `"Request"`, `"RequestInit"`, `"Response"`, `"ResponseInit"`, `"ReadableStream"`, `"ReadableStreamDefaultReader"`, and `"ReadableStreamReadResult"` (or use `js_sys::Reflect::get` on the read result object in `WasmFetchStreamTransport::open_sse`).

Update both lockfiles and the Continuous Integration (CI) package matrix:
- Update root `Cargo.lock` and `backends/foundation_durables/examples/cf-promise/Cargo.lock` after manifest edits.
- Update `[packages.foundation_durables]` in `ci/packages.toml`:
  - Add `"native-file-vfs,native-object-vfs"` to `runs` and `clippy-runs`.
  - Add `"--no-default-features --features worker-r2"` to `wasm-runs`.

Verify that `wasm-client` compiles on `wasm32-unknown-unknown` without enabling `worker` or `multi`.
Verify that `worker` and `worker-r2` compile on `wasm32-unknown-unknown` without enabling `multi`.

---

### 2. Layer 1: `streams::core` (transport-neutral config, re-exports, and HTTP adapter)

#### 2.1 Re-exports and configuration types

`backends/foundation_durables/src/streams/core/mod.rs` re-exports core protocol types from `foundation_core::durable::streams`:
- `DurableService`, `DurableStream`, `DurableStreamVfs`, `DurableLimits`, `MemoryVfs`
- `StreamName`, `StreamOffset`, `StreamSeq`, `ContentType`, `Chunk`, `Expiry`
- `CreateSpec`, `CreateOutcome`, `AppendRequest`, `AppendOutcome`, `AppendKind`, `CloseRequest`, `DeleteOutcome`, `ForkSpec`, `Producer`, `ProducerId`
- `ReadFrom`, `ReadLimit`, `ReadPage`, `ReadRequest`, `ResumeCursor`, `StreamHead`, `StoreError`, `VfsError`
- `sql::{SqlVfs, SqlVfsConfig, SqlExecutor, BlockStore, Durability, FlushReport, VacuumReport}`
- `client::{DurableClient, ClientConfig, ClientError, ClientTransport, ReadMode, ReadChunk, ReadResult, StreamHandle, ProducerBuilder, ProducerConfig, RetryPolicy, DynamicHeaders}`

Define shared configuration and error types (`StreamServerConfig` derives `Clone, Debug` without `PartialEq, Eq` so it matches `DurableLimits`):

```rust
/// Default HTTP route prefix for Durable Streams endpoints.
pub const DEFAULT_STREAM_ROUTE_PREFIX: &str = "/v1/streams";

/// Default WebSocket upgrade path for Durable Streams endpoints.
pub const DEFAULT_STREAM_WS_PATH: &str = "/v1/streams/__ws";

/// Identifies the storage backend backing a stream host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamBackendKind {
    /// In-memory Virtual File System (VFS).
    Memory,
    /// Local filesystem VFS (`FileVfs`).
    File,
    /// Structured Query Language (SQL) VFS (`SqlVfs`) over SQLite, PostgreSQL, D1, or DO SQLite.
    Sql,
    /// Amazon Simple Storage Service (S3) object VFS (`S3Vfs`).
    S3,
    /// Cloudflare R2 object VFS (`R2Vfs`).
    R2,
    /// Caller-supplied custom `DurableStreamVfs`.
    Custom,
}

/// Transport-neutral host configuration for Durable Streams servers and Workers.
#[derive(Clone, Debug)]
pub struct StreamServerConfig {
    /// Protocol limits applied by [`DurableService`].
    pub limits: DurableLimits,
    /// URL path prefix stripped before parsing [`StreamName`] (default `"/v1/streams"`).
    pub route_prefix: String,
    /// WebSocket upgrade path on native hosts (default `"/v1/streams/__ws"`).
    pub ws_path: String,
    /// Enables WebSocket serving on native hosts (default `true`).
    pub enable_websocket: bool,
    /// Enables `ewe.durable.v1.DurableStreamService` ConnectRPC serving (default `true`).
    pub enable_connectrpc: bool,
    /// Maximum Server-Sent Events (SSE) buffer bytes emitted per single HTTP response (default `1_048_576`, matching nginx default body size).
    pub max_sse_response_bytes: usize,
}
```

`StreamServerConfig` implements `Default` and fluent builders:
- `with_limits(self, limits: DurableLimits) -> Self`
- `with_route_prefix(self, prefix: impl Into<String>) -> Self`
- `with_ws_path(self, path: impl Into<String>) -> Self`
- `with_websocket(self, enabled: bool) -> Self`
- `with_connectrpc(self, enabled: bool) -> Self`
- `with_max_sse_response_bytes(self, bytes: usize) -> Self`

Define `StreamHostError` (`derive_more::Display`, `derive_more::Error`):
- `InvalidConfig(String)`
- `Bind(String)`
- `Storage(String)`
- `Store(StoreError)`

#### 2.2 Shared HTTP adapter (`StreamHttpAdapter`)

`foundation_http::native::durable` supports native targets only.
To share wire parsing across native hosts, Cloudflare Workers, and Wasm, `streams::core` defines `StreamHttpAdapter` over `foundation_http::shared::durable::{parse, status}` and `foundation_core::durable::streams::cache::{etag, generate_cursor, CachePolicy, CursorConfig}`.

```rust
/// Transport-neutral HTTP request passed to [`StreamHttpAdapter`].
#[derive(Clone, Debug)]
pub struct StreamHttpRequest {
    /// HTTP method (`GET`, `HEAD`, `PUT`, `POST`, `DELETE`, `OPTIONS`).
    pub method: String,
    /// Request path without query string (for example `"/v1/streams/orders"`).
    pub path: String,
    /// Optional raw query string without leading `?`.
    pub query: Option<String>,
    /// Request headers as `(name, value)` pairs.
    pub headers: Vec<(String, String)>,
    /// Request body bytes (already bounded by `DurableLimits::max_body_bytes`).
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

/// Shared HTTP dispatcher for Durable Streams across native and WebAssembly hosts.
pub struct StreamHttpAdapter {
    service: Arc<DurableService<DurableStream>>,
    ctx: Ctx,
    config: StreamServerConfig,
}
```

Public methods on `StreamHttpAdapter`:
- `pub fn new(service: Arc<DurableService<DurableStream>>, ctx: Ctx, config: StreamServerConfig) -> Self`
- `pub fn service(&self) -> &Arc<DurableService<DurableStream>>`
- `pub fn config(&self) -> &StreamServerConfig`
- `pub async fn handle_request(&self, req: StreamHttpRequest) -> StreamHttpResponse`

Convenience free function:
- `pub async fn handle_stream_http_request(service: &DurableService<DurableStream>, ctx: &Ctx, config: &StreamServerConfig, req: StreamHttpRequest) -> StreamHttpResponse`

Exact protocol rules enforced by `StreamHttpAdapter`:
1. **`GET /healthz`**: Returns `200 OK`, `Content-Type: application/json`, body `{"status":"ok"}`.
2. **Body size check**: If `req.body.len() > service.limits().max_body_bytes`, returns `413 Payload Too Large` with `X-Error-Kind: payload_too_large`.
3. **Stream name extraction**: Strips `config.route_prefix` (if present and non-empty), trims leading `/`, and calls `StreamName::parse`. Invalid names return `400 Bad Request` (`status_for`).
4. **`OPTIONS`**: Returns `204 No Content` with Cross-Origin Resource Sharing (CORS) headers (`Access-Control-Allow-Origin: *`, `Access-Control-Allow-Methods: GET, HEAD, PUT, POST, DELETE, OPTIONS`, `Access-Control-Allow-Headers: *`, `Access-Control-Expose-Headers: *`).
5. **`PUT`**: Parses `Content-Type`, `Stream-TTL` (`parse_ttl`), `Stream-Expires-At` (`parse_expires_at`), `Stream-Closed` (`parse_stream_closed`), `Stream-Forked-From`, `Stream-Fork-Offset` (`decode_offset`), and `Stream-Fork-Sub-Offset` (`parse_sub_offset`). Calls `service.create`. Returns `201 Created` (when `outcome.created`) or `200 OK` (idempotent match) with `Content-Type`, `Stream-Next-Offset` (`encode_offset`), optional `Stream-Closed: true`, and `Location: <route_prefix>/<name>` (or `/<name>` when `route_prefix` is empty) on `201 Created` for parity with `DurableHandler`.
6. **`POST`**: Parses `Content-Type`, `Stream-Seq` (`parse_stream_seq`), `Producer-Id`/`Producer-Epoch`/`Producer-Seq` (`parse_producer`), and `Stream-Closed` (`parse_stream_closed`). Empty body with `close == true` calls `service.close`; empty body with `close == false` returns `400 Bad Request`. Non-empty body calls `service.append`. Returns `200 OK` (for `AppendKind::Created`) or `204 No Content` (for `AppendKind::Duplicate`) with `Stream-Next-Offset`, optional `Producer-Seq`, and optional `Stream-Closed: true`.
7. **`GET`**: Parses `offset` (`parse_offset`, default `ReadFrom::Start`), `live` (`None` catch-up, `"long-poll"`, or `"sse"`), and `cursor`.
   - **Catch-up**: Reads one page via `service.read`. Computes Entity Tag (`ETag`) via `etag(...)` and checks `If-None-Match` (returns `304 Not Modified` with `ETag` and `Stream-Next-Offset` on match). Sets `Content-Type`, `Stream-Next-Offset`, `Stream-Up-To-Date: true` (when caught up), `Stream-Closed: true` (when closed), and `ETag`. Frames `application/json` chunks as a JavaScript Object Notation (JSON) array `[...]`; concatenates raw bytes for non-JSON streams.
   - **Long-poll**: Reads immediately; if empty and open, parks on `service.notifier(&name)` using an event-driven `Waker` (or Valtron `TaskStatus::Depends` in Valtron task contexts) bounded by `DurableLimits::long_poll_timeout_ms` via the injected `Ctx` timer. Never busy-spins or polls in a loop. Returns `204 No Content` with `Stream-Next-Offset`, `Stream-Up-To-Date: true`, and `Stream-Cursor` on timeout, or `200 OK` with data when woken.
   - **SSE**: Reads available page and emits `event: data` frames (base64-encoded with `Stream-SSE-Data-Encoding: base64` for binary content types) followed by `event: control` JSON frame (`streamNextOffset`, `streamCursor`, `upToDate`, `streamClosed`) bounded by `config.max_sse_response_bytes`, with `Content-Type: text/event-stream` and `Cache-Control: no-cache`.
8. **`HEAD`**: Calls `service.head`. Returns `200 OK` with empty body, `Content-Type`, `Stream-Next-Offset`, `Cache-Control: no-store`, optional `Stream-Closed: true`, and optional `Stream-TTL` or `Stream-Expires-At`.
9. **`DELETE`**: Calls `service.delete`. Returns `204 No Content`.
10. **Error mapping**: Maps every `StoreError` through `foundation_http::shared::durable::status::{status_for, error_kind}`, setting `X-Error-Kind` and error-specific headers (`Producer-Epoch` on `Fenced`, `Producer-Expected-Seq` / `Producer-Received-Seq` on `SequenceGap`, `Stream-Closed: true` and `Stream-Next-Offset` on `Closed`, `Retry-After` on `RateLimited`).

---

### 3. Layer 2: `streams::native` (native multi-protocol server host)

`backends/foundation_durables/src/streams/native/mod.rs` uses `#[cfg(not(target_family = "wasm"))]`.
It wraps existing native handlers without reimplementing HTTP, WebSocket (WS), or ConnectRPC wire logic:
- HTTP Durable Streams: `foundation_http::native::durable::{DurableHandler, DurableHttpConfig}`
- WebSocket Durable Streams: `foundation_http::native::durable_ws::{DurableWsHandler, DurableWsConfig}`
- ConnectRPC Durable Streams: `foundation_connectrpc::shared::durable::{ConnectRpcAdapter, durable_stream_router}`

```mermaid
sequenceDiagram
    participant Client
    participant HttpServer as "foundation_http::HttpServer"
    participant Rpc as "ConnectRpcAdapter"
    participant Ws as "DurableWsHandler"
    participant Prefix as "PrefixedDurableServe"
    participant Http as "DurableHandler"
    participant Service as "DurableService"

    Client->>HttpServer: POST /ewe.durable.v1.DurableStreamService/Create
    HttpServer->>Rpc: ConnectRpcServe / ConnectRpcServeH2
    Rpc->>Service: create(...)

    Client->>HttpServer: GET /v1/streams/__ws (Upgrade: websocket)
    HttpServer->>Ws: upgrade & JSON frame dispatch
    Ws->>Service: append(...) / read(...)

    Client->>HttpServer: PUT/POST/GET/HEAD/DELETE /v1/streams/:name
    HttpServer->>Prefix: strip route_prefix & rewrite Location
    Prefix->>Http: DurableHandler (streaming + SSE + long-poll)
    Http->>Service: create/append/read/head/delete
```
*Caption: `NativeStreamServer` routes ConnectRPC, WebSocket, and prefix-stripped REST HTTP requests to one shared `DurableService`.*

#### 3.1 Public signatures

Re-export `NativeProtocolMode` from `crate::promises::native::NativeProtocolMode` so both modules share the same enum.

```rust
/// Listener and protocol configuration for [`NativeStreamServer`].
#[derive(Clone, Debug)]
pub struct NativeStreamServerConfig {
    /// Bind address for Transmission Control Protocol (TCP) listeners.
    pub bind_addr: SocketAddr,
    /// Optional bind address for the User Datagram Protocol (UDP) HTTP/3 listener.
    #[cfg(feature = "h3")]
    pub udp_bind_addr: Option<SocketAddr>,
    /// Privacy-Enhanced Mail (PEM) Transport Layer Security (TLS) certificate chain for HTTP/3 QUIC connections.
    #[cfg(feature = "h3")]
    pub tls_cert_pem: Option<Vec<u8>>,
    /// PEM-encoded TLS private key for HTTP/3 QUIC connections.
    #[cfg(feature = "h3")]
    pub tls_key_pem: Option<Vec<u8>>,
    /// Protocol listener mode (`Http1`, `Http2`, `Both`, or `Http3` / `Any` with `h3`).
    pub protocol: NativeProtocolMode,
    /// Shared stream server configuration.
    pub stream: StreamServerConfig,
    /// Native HTTP adapter discard limits.
    pub http: DurableHttpConfig,
    /// Native WebSocket adapter frame limits.
    pub ws: DurableWsConfig,
}

/// Entry point for starting a native Durable Streams server.
pub struct NativeStreamServer;

impl NativeStreamServer {
    /// Creates a [`NativeStreamServerBuilder`] bound to `127.0.0.1:0` with `MemoryVfs`.
    #[must_use]
    pub fn builder() -> NativeStreamServerBuilder;

    /// Starts listeners backed by an existing `service` and `config`.
    ///
    /// # Errors
    ///
    /// Returns [`StreamHostError`] when socket binding or server initialization fails.
    pub fn start(
        service: Arc<DurableService<DurableStream>>,
        backend_kind: StreamBackendKind,
        ctx: Ctx,
        config: NativeStreamServerConfig,
    ) -> Result<NativeStreamServerHandle, StreamHostError>;
}

/// Fluent builder for [`NativeStreamServer`].
pub struct NativeStreamServerBuilder { /* ... */ }

impl NativeStreamServerBuilder {
    /// Creates a builder bound to `127.0.0.1:0` with `MemoryVfs` and `NativeProtocolMode::Http1`.
    #[must_use]
    pub fn new() -> Self;
    #[must_use]
    pub fn with_bind_addr(self, addr: SocketAddr) -> Self;
    #[must_use]
    pub fn with_protocol(self, protocol: NativeProtocolMode) -> Self;
    #[must_use]
    pub fn with_ctx(self, ctx: Ctx) -> Self;
    #[must_use]
    pub fn with_stream_config(self, config: StreamServerConfig) -> Self;
    #[must_use]
    pub fn with_limits(self, limits: DurableLimits) -> Self;
    #[must_use]
    pub fn with_http_config(self, config: DurableHttpConfig) -> Self;
    #[must_use]
    pub fn with_ws_config(self, config: DurableWsConfig) -> Self;
    #[must_use]
    pub fn with_memory_vfs(self) -> Self;
    #[must_use]
    pub fn with_vfs(self, vfs: Arc<dyn DurableStreamVfs>, kind: StreamBackendKind) -> Self;
    #[must_use]
    pub fn with_sql_vfs<E: SqlExecutor + 'static>(self, vfs: SqlVfs<E>) -> Self;
    #[cfg(feature = "native-file-vfs")]
    pub fn with_file_vfs(self, root: impl AsRef<std::path::Path>) -> Result<Self, StreamHostError>;
    #[cfg(feature = "native-object-vfs")]
    #[must_use]
    pub fn with_s3_vfs(self, vfs: foundation_nativeapis::native::vfs::s3::S3Vfs) -> Self;
    #[cfg(feature = "native-object-vfs")]
    #[must_use]
    pub fn with_r2_vfs(self, vfs: foundation_nativeapis::native::vfs::r2::R2Vfs) -> Self;
    /// Starts the configured native server and returns its running handle.
    pub fn start(self) -> Result<NativeStreamServerHandle, StreamHostError>;
}

/// Running handle returned by [`NativeStreamServerBuilder::start`] and [`NativeStreamServer::start`].
pub struct NativeStreamServerHandle { /* ... */ }

impl NativeStreamServerHandle {
    #[must_use]
    pub const fn tcp_addr(&self) -> SocketAddr;
    #[cfg(feature = "h3")]
    #[must_use]
    pub const fn udp_addr(&self) -> Option<SocketAddr>;
    /// Returns the server root URL (`"http://<addr>"`) used by ConnectRPC clients.
    #[must_use]
    pub fn base_url(&self) -> String;
    /// Returns the stream route base URL (`"http://<addr><route_prefix>"`) used by [`StreamClientBuilder`].
    #[must_use]
    pub fn streams_url(&self) -> String;
    #[must_use]
    pub const fn backend_kind(&self) -> StreamBackendKind;
    #[must_use]
    pub const fn service(&self) -> &Arc<DurableService<DurableStream>>;
    pub fn shutdown(mut self);
}
```

Key native wiring rules:
1. Store `DurableStream::with_ctx(vfs, &ctx)`, `DurableLimits`, `DurableHttpConfig`, and `DurableWsConfig` into `app_ctx = ctx.fork()`.
2. Mount `GET /healthz` returning `200 OK` JSON `{"status":"ok","backend":"..."}`.
3. When `config.stream.enable_connectrpc` is true, mount all eight `ewe.durable.v1.DurableStreamService` procedures (`Create`, `Append`, `Read`, `Subscribe`, `Head`, `Close`, `Delete`, `Fork`) on HTTP/1.1 (`ConnectRpcServe`), HTTP/2 (`ConnectRpcServeH2`), and HTTP/3 (`ConnectRpcServeH3` when `h3` is active).
4. When `config.stream.enable_websocket` is true, mount `DurableWsHandler` at `config.stream.ws_path` on HTTP/1.1.
5. Wrap `DurableHandler` in a `Serve` adapter (`PrefixedDurableServe`) as the HTTP/1.1 fallback route:
   - Strip `config.stream.route_prefix` from `req.request_url.url` before delegating to `DurableHandler`, so HTTP (`PUT /v1/streams/orders`), ConnectRPC (`StreamName("orders")`), and WebSocket (`"orders"`) resolve the exact same `StreamName("orders")`.
   - Rewrite the `Location` response header when `route_prefix` is non-empty so `201 Created` responses preserve `route_prefix`.
6. For HTTP/2 plain HTTP stream requests, mount a thin `H2Serve` adapter delegating to `StreamHttpAdapter` so HTTP/2 clients call both ConnectRPC and REST stream endpoints.
7. Never call `valtron::initialize_pool` inside `streams::native`.

---

### 4. Layer 3: `streams::worker` (Cloudflare Durable Objects and Workers)

`backends/foundation_durables/src/streams/worker/mod.rs` uses `#[cfg(all(target_family = "wasm", feature = "worker"))]`.
It mirrors `promises::worker` and never calls `valtron::initialize_pool`.

#### 4.1 Constants, limits, and `StreamWorkerHost`

```rust
/// Default Cloudflare binding name for the Durable Streams Durable Object namespace.
pub const DEFAULT_STREAM_BINDING: &str = "DURABLE_STREAMS";

/// Default singleton Durable Object instance name.
pub const DEFAULT_STREAM_OBJECT_NAME: &str = "streams";

/// Configurable limits for [`StreamWorkerHost`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamWorkerLimits {
    /// Maximum incoming request body size in bytes (default `8_388_608`, matching `DurableLimits::max_body_bytes`).
    pub max_request_bytes: usize,
    /// Bounded queue depth for streaming response chunks (default `32`).
    pub response_queue: usize,
}
```

`StreamWorkerHost` wraps `CfHttpApp` (`foundation_http::wasm::bridge::cf::CfHttpApp`) and mounts:
- All eight `ewe.durable.v1.DurableStreamService` ConnectRPC procedures via `ConnectRpcAdapter` + `ConnectSink` (using `spawn_local` for server-streaming `Subscribe`, matching `PromiseConnectService`).
- A `CfServe` service for `/healthz`, `<route_prefix>/*`, and fallback:
  - Enforce `service.limits().max_body_bytes` (capped by `limits.max_request_bytes`) incrementally while draining `IncomingBody` before constructing `StreamHttpRequest`. Return `413 Payload Too Large` with `X-Error-Kind: payload_too_large` as soon as the byte count exceeds the limit, without buffering unbounded bodies.
  - Delegate unary, catch-up, and long-poll requests to `StreamHttpAdapter`.
  - For `GET` requests with `live=sse`, run a dedicated streaming SSE path using `CfConn::set_response` over a JavaScript (`JS`) `ReadableStream` subscribed to `service.notifier(&name)`. Emit `event: data` and `event: control` frames incrementally as the stream advances without buffering the full response.
- Convenience constructors:
  - `StreamWorkerHost::new(service: Arc<DurableService<DurableStream>>, ctx: Ctx, config: StreamServerConfig, limits: StreamWorkerLimits) -> Self`
  - `StreamWorkerHost::from_d1(env: &wasm_bindgen::JsValue, binding: &str, blocks: Arc<dyn BlockStore>, ctx: Ctx, sql_config: SqlVfsConfig, server_config: StreamServerConfig, limits: StreamWorkerLimits) -> Result<Self, StreamHostError>` (wires `foundation_db::D1Executor` + `SqlVfs`)
  - `pub async fn fetch(&self, req: worker::Request) -> worker::Result<worker::Response>`

#### 4.2 `DurableStreamDo` (Cloudflare Durable Object host)

```rust
/// Reusable Cloudflare Durable Object host backed by [`DoSqlExecutor`] and [`SqlVfs`].
pub struct DurableStreamDo { /* ... */ }

impl DurableStreamDo {
    /// Builds a [`DurableStreamDo`] with an in-memory fallback block store when no cold-tier R2 bucket is attached.
    #[must_use]
    pub fn new(state: worker::State, env: worker::Env, ctx: Ctx) -> Self;
    /// Attaches a custom cold-tier [`BlockStore`].
    #[must_use]
    pub fn with_block_store(self, blocks: Arc<dyn BlockStore>) -> Self;
    /// Attaches a Cloudflare R2 cold-tier [`R2BlockStore`] resolved from `bucket_binding` and `prefix`.
    #[cfg(feature = "worker-r2")]
    #[must_use]
    pub fn with_r2_bucket(self, bucket_binding: impl Into<String>, prefix: impl Into<String>) -> Self;
    #[must_use]
    pub fn with_sql_config(self, config: SqlVfsConfig) -> Self;
    #[must_use]
    pub fn with_server_config(self, config: StreamServerConfig) -> Self;
    #[must_use]
    pub fn with_limits(self, limits: StreamWorkerLimits) -> Self;
    /// Lazily initializes `DoSqlExecutor` + `SqlVfs` and handles one incoming Worker request.
    pub async fn fetch(&self, req: worker::Request) -> worker::Result<worker::Response>;
    /// Runs cold-tier [`SqlVfs::flush`] and [`SqlVfs::vacuum`] maintenance during a Durable Object alarm.
    pub async fn alarm(&self) -> worker::Result<worker::Response>;
}
```

Initialization rule for `DurableStreamDo`:
- Borrow `state._inner().storage()`, convert it to `DurableObjectStorage`, and call `DoSqlExecutor::new(storage)` directly instead of moving `state` into `DoSqlExecutor::from_state`.
- Retain `worker::State` inside `DurableStreamDo` so `alarm()` can schedule follow-up alarms via `state.storage().set_alarm(...)`.

#### 4.3 `StreamEdgeRouter` (Edge Worker routing to Durable Objects)

```rust
/// Strategy for mapping a stream name to a Cloudflare Durable Object instance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StreamEdgeRouting {
    /// Routes every stream to one singleton Durable Object instance.
    Singleton { object_name: String },
    /// Routes `/v1/streams/<name>` to the Durable Object instance named `<name>`.
    PerStream,
    /// Hashes `<name>` with BLAKE3 modulo `shard_count` into `shard-<index>`.
    Sharded { shard_count: u32 },
}

/// Edge Worker router forwarding Durable Streams traffic to Durable Object stubs.
#[derive(Clone, Debug)]
pub struct StreamEdgeRouter {
    binding: String,
    route_prefix: String,
    routing: StreamEdgeRouting,
}

impl StreamEdgeRouter {
    #[must_use]
    pub fn new() -> Self; // defaults: binding = "DURABLE_STREAMS", route_prefix = "/v1/streams", routing = PerStream
    #[must_use]
    pub fn with_binding(self, binding: impl Into<String>) -> Self;
    #[must_use]
    pub fn with_route_prefix(self, prefix: impl Into<String>) -> Self;
    #[must_use]
    pub fn with_routing(self, routing: StreamEdgeRouting) -> Self;
    /// Resolves the target Durable Object instance name for `stream_name`.
    #[must_use]
    pub fn object_name_for(&self, stream_name: &str) -> String;
    /// Forwards one incoming request to the resolved Durable Object stub.
    pub async fn fetch(&self, env: &worker::Env, req: worker::Request) -> worker::Result<worker::Response>;
}
```

Non-prefixed path rules in `StreamEdgeRouter::fetch`:
- **`GET /healthz`**: Handled directly on the edge Worker with `200 OK` JSON `{"status":"ok"}` (or forwarded to `DEFAULT_STREAM_OBJECT_NAME` when configured).
- **ConnectRPC paths (`/ewe.durable.v1.DurableStreamService/*`)**: In `Singleton`, route to `object_name`. In `PerStream` or `Sharded`, inspect optional `X-Stream-Name` header to select the target via `object_name_for`, or fall back to `DEFAULT_STREAM_OBJECT_NAME` when the header is absent.

---

### 5. Layer 4: `streams::client` (unified native + Wasm + DO stub client)

`backends/foundation_durables/src/streams/client/mod.rs` provides one consistent `StreamClientBuilder` across all targets.

#### 5.1 Transports

1. **Native (`#[cfg(not(target_family = "wasm"))]`)**:
   - Uses `foundation_netio::native::durable::NetioTransport` directly.
   - Supports configurable `connect_timeout` (default `10s`) and `read_timeout` (default `60s`).
2. **Wasm Fetch (`#[cfg(all(target_family = "wasm", feature = "wasm-client"))]`)**:
   - `WasmFetchStreamTransport` implements `foundation_core::durable::streams::client::ClientTransport`.
   - Builds `web_sys::Request` with `RequestInit`, method, headers, and optional `Uint8Array` body.
   - Invokes global `fetch` via `js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("fetch"))` wrapped in `foundation_compact::SendWrapper` so it runs identically in browsers, Web Workers, and Cloudflare Workers.
   - `send(...)`: reads `response.array_buffer()` into `Vec<u8>` and extracts status and headers into `ClientResponse`.
   - `open_sse(...)`: reads `response.body()` via `web_sys::ReadableStreamDefaultReader` (using `ReadableStreamReadResult` or `js_sys::Reflect::get`), incrementally parses SSE `event:` and `data:` lines into `SseEvent` items without buffering the entire stream, and returns `SseOpen`.
3. **Worker Stub (`#[cfg(all(target_family = "wasm", feature = "worker"))]`)**:
   - `StubStreamTransport` implements `ClientTransport` over `worker::Stub` (wrapping `stub.fetch_with_request(...)` in `SendWrapper`), supporting both `send` and `open_sse` for Worker-to-DO stream calls.

#### 5.2 Unified `StreamClientBuilder`

```rust
/// Fluent builder for [`DurableClient`] across native, browser WebAssembly, and Cloudflare Workers.
pub struct StreamClientBuilder { /* ... */ }

impl StreamClientBuilder {
    /// Creates a builder targeting `streams_url` (for example `"http://127.0.0.1:4437/v1/streams"`).
    #[must_use]
    pub fn new(streams_url: impl Into<String>) -> Self;
    /// Adds a default header sent on every request.
    #[must_use]
    pub fn with_header(self, name: impl Into<String>, value: impl Into<String>) -> Self;
    /// Attaches dynamic per-attempt headers and query parameters.
    #[must_use]
    pub fn with_dynamic_headers(self, headers: Arc<dyn DynamicHeaders>) -> Self;
    /// Overrides the client [`RetryPolicy`].
    #[must_use]
    pub fn with_retry_policy(self, policy: RetryPolicy) -> Self;
    /// Overrides the runtime [`Ctx`] (clock and entropy).
    #[must_use]
    pub fn with_ctx(self, ctx: Ctx) -> Self;
    /// Overrides native HTTP connect and read timeouts.
    #[cfg(not(target_family = "wasm"))]
    #[must_use]
    pub const fn with_timeouts(self, connect: Duration, read: Duration) -> Self;
    /// Injects an explicit [`ClientTransport`] instead of the platform default.
    #[must_use]
    pub fn with_transport(self, transport: Arc<dyn ClientTransport>) -> Self;
    /// Creates a builder wired to a Cloudflare Durable Object stub via [`StubStreamTransport`].
    #[cfg(all(target_family = "wasm", feature = "worker"))]
    #[must_use]
    pub fn from_do_stub(stub: worker::Stub, streams_url: impl Into<String>) -> Self;
    /// Builds the configured [`DurableClient`].
    #[must_use]
    pub fn build(self) -> DurableClient;
}
```

---

## Scenarios

```gherkin
Feature: Durable Streams hosts, worker runtime, and unified client

  Rule: StreamHttpAdapter enforces Durable Streams HTTP semantics identically without sockets

    Scenario: Create, append, read, head, and delete a stream through StreamHttpAdapter
      Given a StreamHttpAdapter over MemoryVfs with route_prefix "/v1/streams"
      When a caller sends PUT "/v1/streams/events" with Content-Type "application/json"
      And sends POST "/v1/streams/events" with body "{\"id\":1}" and Stream-Seq "0001"
      And sends GET "/v1/streams/events?offset=-1"
      Then PUT returns 201 with Stream-Next-Offset and Location "/v1/streams/events"
      And POST returns 200 with an advanced Stream-Next-Offset
      And GET returns 200 with JSON array "[{\"id\":1}]", ETag, and Stream-Up-To-Date "true"
      And GET with matching If-None-Match returns 304 Not Modified
      And HEAD returns 200 with empty body and matching Stream-Next-Offset
      And DELETE returns 204 and subsequent HEAD returns 404 with X-Error-Kind "not_found"

    Scenario: StreamHttpAdapter enforces Stream-Seq ordering, closed streams, and body limits
      Given a StreamHttpAdapter with max_body_bytes 64
      When a caller appends with a non-increasing Stream-Seq
      Then POST returns 409 with X-Error-Kind "stream_seq_conflict"
      When a caller sends a 65-byte body
      Then POST returns 413 with X-Error-Kind "payload_too_large"
      When a caller closes the stream with Stream-Closed "true" and appends again
      Then the post-close append returns 409 with X-Error-Kind "closed" and Stream-Closed "true"

    Scenario: StreamHttpAdapter serves SSE and long-poll catch-up responses
      Given a StreamHttpAdapter with an open stream containing one binary chunk
      When a caller sends GET "/v1/streams/bin?offset=-1&live=sse"
      Then GET returns 200 with Content-Type "text/event-stream" and Stream-SSE-Data-Encoding "base64"
      And the body contains an "event: data" frame and an "event: control" frame

  Rule: NativeStreamServer mounts HTTP, WebSocket, and ConnectRPC over one DurableService

    Scenario: NativeStreamServer serves HTTP REST, WebSocket, and ConnectRPC against one store
      Given a NativeStreamServer started via NativeStreamServer::builder() on "127.0.0.1:0" with MemoryVfs, WebSocket enabled, and ConnectRPC enabled
      When a StreamClientBuilder::new(handle.streams_url()) client creates stream "orders" and appends "hello" over HTTP
      And a ConnectRPC DurableStreamServiceClient pointed at handle.base_url() reads "orders" from the start
      And a WebSocket client appends " world" to "orders"
      Then the HTTP client reads "hello world" with Stream-Up-To-Date "true"
      And shutting down NativeStreamServerHandle stops the listener cleanly

    Scenario: NativeStreamServer supports FileVfs when native-file-vfs is active
      Given a temporary directory and NativeStreamServerBuilder configured with with_file_vfs
      When a client creates a stream at handle.streams_url() and appends bytes
      Then the server persists stream data under the configured directory and serves reads accurately

  Rule: StreamClientBuilder and Wasm/Worker targets compile and behave consistently

    Scenario: StreamClientBuilder works end-to-end against NativeStreamServer
      Given a running NativeStreamServer on loopback
      When a caller builds a DurableClient via StreamClientBuilder::new(handle.streams_url())
      Then create, append, head, catch-up read, and SSE read succeed through the unified client API

    Scenario: WebAssembly client, Cloudflare Worker, and CI feature builds compile cleanly
      Given the workspace and CI matrix in ci/packages.toml
      When cargo check runs for wasm32-unknown-unknown with --no-default-features --features wasm-client
      And cargo check runs for wasm32-unknown-unknown with --no-default-features --features worker
      And cargo check runs for wasm32-unknown-unknown with --no-default-features --features worker-r2
      And native cargo test runs with --features native-file-vfs,native-object-vfs,testing
      Then all builds and tests pass with zero errors and zero valtron::initialize_pool calls
```

## Task breakdown

1. **Cargo manifest, lockfiles, CI matrix, and module scaffolding**:
   - Update `backends/foundation_durables/Cargo.toml` with `foundation_nativeapis`, `base64`, `ReadableStreamReadResult`, features, and `[[test]] name = "stream_server"`.
   - Update root `Cargo.lock`, `backends/foundation_durables/examples/cf-promise/Cargo.lock`, and `[packages.foundation_durables]` in `ci/packages.toml`.
   - Export `pub mod streams;` in `src/lib.rs` and create `src/streams/mod.rs`.
2. **Implement `streams::core` (`src/streams/core/mod.rs`)**:
   - Add core re-exports, `StreamBackendKind`, `StreamServerConfig` (`#[derive(Clone, Debug)]`), and `StreamHostError`.
   - Implement `StreamHttpRequest`, `StreamHttpResponse`, `StreamHttpAdapter` (including `Location` on `201 Created`), and `handle_stream_http_request`.
3. **Implement `streams::native` (`src/streams/native/mod.rs`)**:
   - Implement `NativeStreamServer` (`builder` and `start`), `NativeStreamServerConfig`, `NativeStreamServerBuilder`, and `NativeStreamServerHandle` (`base_url` and `streams_url`).
   - Wrap `DurableHandler` in `PrefixedDurableServe` to strip `route_prefix` and rewrite `Location`.
   - Wire `DurableWsHandler`, `ConnectRpcAdapter`, `/healthz`, and VFS builders without calling `valtron::initialize_pool`.
4. **Implement `streams::worker` (`src/streams/worker/mod.rs`)**:
   - Implement `StreamWorkerLimits` and `StreamWorkerHost` (including `from_d1`, incremental `IncomingBody` limit checks, and `CfConn::set_response` streaming SSE over JS `ReadableStream`).
   - Implement `DurableStreamDo` using `DoSqlExecutor::new(state._inner().storage())` so `worker::State` stays intact for `alarm()`.
   - Implement `StreamEdgeRouting` and `StreamEdgeRouter` handling `/healthz` and ConnectRPC paths in all routing modes.
5. **Implement `streams::client` (`src/streams/client/mod.rs`)**:
   - Implement `StreamClientBuilder` over native `NetioTransport`, `wasm-client` `WasmFetchStreamTransport` (streaming `open_sse` with `ReadableStreamReadResult` or `js_sys::Reflect::get`), and `worker` `StubStreamTransport`.
6. **Add strict `ewe_specs` acceptance tests and verify all builds**:
   - Create `tests/stream_server/` with zero `#[path]` attributes, testing `streams_url()` and `base_url()`.
   - Run native `cargo test -p foundation_durables --test stream_server --features multi,testing` and `--features native-file-vfs,native-object-vfs,testing`.
   - Run `cargo check -p foundation_durables --target wasm32-unknown-unknown --no-default-features` for `wasm-client`, `worker`, and `worker-r2`.

## Scope

This feature owns:
- `backends/foundation_durables/Cargo.toml`
- Root `Cargo.lock`, `backends/foundation_durables/examples/cf-promise/Cargo.lock`, and `ci/packages.toml` (`[packages.foundation_durables]`)
- `backends/foundation_durables/src/lib.rs`
- `backends/foundation_durables/src/streams/{mod.rs, core/mod.rs, native/mod.rs, worker/mod.rs, client/mod.rs}`
- `backends/foundation_durables/tests/stream_server/`

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Zero Duplication | `streams::native` and `streams::worker` reuse `DurableService`, `foundation_http::shared::durable`, `DurableHandler`, `DurableWsHandler`, `ConnectRpcAdapter`, and `NetioTransport` rather than reimplementing wire codecs. |
| L2 | Runtime Hygiene | Library code in `foundation_durables::streams` never calls `valtron::initialize_pool` and never reads global clocks or randomness. |
| L3 | Configurable Bounds | All size caps, queue depths, and timeouts live on `DurableLimits`, `StreamServerConfig`, `DurableHttpConfig`, `DurableWsConfig`, and `StreamWorkerLimits` with documented defaults. |
| L4 | Streaming I/O | `StreamWorkerHost` drains `IncomingBody` against `max_body_bytes` incrementally, streams SSE via `CfConn::set_response`, and `open_sse` and `ConnectSink` consume chunks without unbounded buffering. |
| L5 | Target Isolation | Native-only modules compile under `#[cfg(not(target_family = "wasm"))]` and Worker modules compile under `#[cfg(all(target_family = "wasm", feature = "worker"))]`. |
| L6 | Event-Driven Wakeups | Any Valtron task in `foundation_durables::streams` (and any live stream wait, I/O wait, or signal wait) parks via Valtron `TaskStatus::Depends` or event-driven `Notifier` / `Waker` callbacks. Never busy-spin in a `TaskStatus::Wait` loop or use unnecessary polling timers. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | `StreamHttpAdapter` maps every `StoreError` through `foundation_http::shared::durable::status::{status_for, error_kind}` and returns `Location` on `201 Created`. |
| I2 | A stream created through HTTP, WebSocket, or ConnectRPC on `NativeStreamServer` resolves the exact same `StreamName` and is immediately visible to all other surfaces on the same host. |
| I3 | `NativeStreamServerHandle::shutdown` and `Drop` signal `ShutdownSignal` so listeners stop cleanly. |
| I4 | `StreamEdgeRouter::object_name_for` maps one stream name deterministically to the same Durable Object instance name. |
| I5 | Every test lives under `backends/foundation_durables/tests/` with zero `#[path]` attributes and zero inline `#[cfg(test)]` modules. |
