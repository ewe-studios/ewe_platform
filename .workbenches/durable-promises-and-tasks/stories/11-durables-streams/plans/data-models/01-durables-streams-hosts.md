# Data models for Durable Streams hosts, worker runtime, and unified client

Feature: [01-durables-streams-hosts.md](../../features/01-durables-streams-hosts.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| `StreamBackendKind` | Identifies backing VFS (`Memory`, `File`, `Sql`, `S3`, `R2`, `Custom`) | `foundation_durables::streams::core` | Health check and multi-backend support |
| `StreamServerConfig` | Transport-neutral host configuration (`limits`, `route_prefix`, `ws_path`, `enable_websocket`, `enable_connectrpc`, `max_sse_response_bytes`) | `foundation_durables::streams::core` | Configurable bounds law |
| `StreamHostError` | Typed host startup/config/storage error (`InvalidConfig`, `Bind`, `Storage`, `Store`) | `foundation_durables::streams::core` | Host lifecycle errors |
| `StreamHttpRequest` / `StreamHttpResponse` | Transport-neutral HTTP request/response envelopes for `StreamHttpAdapter` | `foundation_durables::streams::core` | Shared HTTP adapter scenarios |
| `NativeStreamServerConfig` | Native TCP/UDP/TLS/protocol/HTTP/WS configuration | `foundation_durables::streams::native` | Multi-protocol native host |
| `StreamWorkerLimits` | Cloudflare Worker incoming body cap and streaming response queue depth | `foundation_durables::streams::worker` | Streaming I/O and bounded config |
| `StreamEdgeRouting` | Routing strategy (`Singleton`, `PerStream`, `Sharded { shard_count }`) | `foundation_durables::streams::worker` | Deterministic edge routing invariant |

## Model definition for `StreamServerConfig`

Derives `Clone, Debug` (without `PartialEq, Eq` so it matches `DurableLimits`).

| Field | Meaning | Type | Required | Default | Validation / notes |
| --- | --- | --- | --- | --- | --- |
| `limits` | Protocol limits applied by `DurableService` | `DurableLimits` | No | `DurableLimits::default()` | Controls `max_body_bytes`, `long_poll_timeout_ms`, etc. |
| `route_prefix` | URL path prefix stripped before parsing `StreamName` | `String` | No | `"/v1/streams"` (`DEFAULT_STREAM_ROUTE_PREFIX`) | Rewritten onto `Location` header on `201 Created` |
| `ws_path` | WebSocket upgrade path on native hosts | `String` | No | `"/v1/streams/__ws"` (`DEFAULT_STREAM_WS_PATH`) | Mounted when `enable_websocket` is `true` |
| `enable_websocket` | Enables WebSocket serving on native hosts | `bool` | No | `true` | Native HTTP/1.1 |
| `enable_connectrpc` | Enables `ewe.durable.v1.DurableStreamService` ConnectRPC serving | `bool` | No | `true` | Mounted on HTTP/1.1, HTTP/2, and HTTP/3 (`h3`) |
| `max_sse_response_bytes` | Maximum SSE buffer bytes per single HTTP response | `usize` | No | `1_048_576` (1 MiB, matching nginx default) | Bounds non-streaming adapter SSE responses |

## Model definition for `StreamHttpRequest` and `StreamHttpResponse`

- `StreamHttpRequest`: `method: String`, `path: String`, `query: Option<String>`, `headers: Vec<(String, String)>`, `body: Vec<u8>` (already bounded by `DurableLimits::max_body_bytes`).
- `StreamHttpResponse`: `status: u16`, `headers: Vec<(String, String)>`, `body: Vec<u8>`.

## Model definition for `NativeStreamServerConfig`

- `bind_addr: SocketAddr` (default `127.0.0.1:0`)
- `#[cfg(feature = "h3")] udp_bind_addr: Option<SocketAddr>`, `tls_cert_pem: Option<Vec<u8>>`, `tls_key_pem: Option<Vec<u8>>`
- `protocol: NativeProtocolMode` (re-exported from `crate::promises::native::NativeProtocolMode`)
- `stream: StreamServerConfig`
- `http: DurableHttpConfig`
- `ws: DurableWsConfig`

## Model definition for `StreamWorkerLimits` and `StreamEdgeRouting`

- `StreamWorkerLimits`:
  - `max_request_bytes: usize` (default `8_388_608`, matching `DurableLimits::max_body_bytes`)
  - `response_queue: usize` (default `32`)
- `StreamEdgeRouting`:
  - `Singleton { object_name: String }`
  - `PerStream` (default)
  - `Sharded { shard_count: u32 }` (BLAKE3 hash of `stream_name` modulo `shard_count` -> `"shard-{index}"`)
- Default constants: `DEFAULT_STREAM_BINDING = "DURABLE_STREAMS"`, `DEFAULT_STREAM_OBJECT_NAME = "streams"`.

## Relationships and model diagram

```mermaid
erDiagram
    StreamServerConfig ||--|| DurableLimits : "embeds"
    NativeStreamServerConfig ||--|| StreamServerConfig : "embeds"
    StreamEdgeRouter ||--|| StreamEdgeRouting : "uses strategy"
```

## State transitions

Host lifecycle is stateless per request; `NativeStreamServerHandle::shutdown` and `Drop` signal `ShutdownSignal` to stop active TCP/UDP listeners cleanly.

## Compatibility requirements

- Re-exports all core protocol types from `foundation_core::durable::streams` without breaking existing `foundation_durables::promises` APIs.
- Feature `wasm-client` compiles on `wasm32-unknown-unknown` without enabling `worker` or `multi`; `worker` and `worker-r2` compile on `wasm32-unknown-unknown` without `multi`.

## Owner approval

- Status: Approved (migrated from Story 11 approved specification).
