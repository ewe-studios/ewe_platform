# Plan for Durable Streams hosts, worker runtime, and unified client

Feature: [01-durables-streams-hosts.md](../../../features/01-durables-streams-hosts.md).
Data model plan: [01-durables-streams-hosts.md](../../data-models/01-durables-streams-hosts.md).

## Scope

This plan covers Story 11 (`11-durables-streams`), Feature 01 (`01-durables-streams-hosts`) inside `backends/foundation_durables`.

Affected files:
- `backends/foundation_durables/Cargo.toml`, root `Cargo.lock`, `backends/foundation_durables/examples/cf-promise/Cargo.lock`, `ci/packages.toml` (`[packages.foundation_durables]`)
- `backends/foundation_durables/src/lib.rs` (`pub mod streams;`)
- `backends/foundation_durables/src/streams/{mod.rs, core/mod.rs, native/mod.rs, worker/mod.rs, client/mod.rs}`
- `backends/foundation_durables/tests/stream_server/`

## Outcomes

- `streams::core` provides transport-neutral `StreamHttpAdapter`, `StreamServerConfig`, `StreamBackendKind`, and core re-exports compiling on both native and WebAssembly (Wasm).
- `streams::native` mounts REST (`PrefixedDurableServe` wrapping `DurableHandler`), WebSocket (`DurableWsHandler`), and ConnectRPC (`ConnectRpcAdapter`) over one shared `DurableService`.
- `streams::worker` provides `StreamWorkerHost` (including `from_d1`, incremental `IncomingBody` capping, and streaming SSE via `CfConn::set_response`), `DurableStreamDo` (backed by `DoSqlExecutor` + `SqlVfs` + optional R2 cold tier), and `StreamEdgeRouter`.
- `streams::client` provides unified `StreamClientBuilder` over native `NetioTransport`, `wasm-client` `WasmFetchStreamTransport`, and `worker` `StubStreamTransport`.

## Models and database

- Data model plan: [01-durables-streams-hosts.md](../../data-models/01-durables-streams-hosts.md).
- Database plan: omitted because Story 11 adds no new database schema migrations. It reuses existing `foundation_core::durable::streams::sql::SqlVfs` wired to `foundation_db::DoSqlExecutor` (borrowing `state._inner().storage()` so `worker::State` stays intact for `alarm()`) and `foundation_db::D1Executor` (`StreamWorkerHost::from_d1`).

## Agreed technical direction and governing rules

| Outcome | Decision and governing rule | Responsibility and dependency | Prohibited choice and reason | Evidence |
| --- | --- | --- | --- | --- |
| Zero wire duplication | Wrap `DurableHandler`, `DurableWsHandler`, `ConnectRpcAdapter`, `foundation_http::shared::durable::{parse, status}`, and `NetioTransport`. | `streams::{core, native, worker, client}` | Do not reimplement HTTP/WS/ConnectRPC codecs. | Story 11 settled design |
| Runtime hygiene | Never call `valtron::initialize_pool`, `SystemTime::now()`, or `thread_rng()` in `foundation_durables::streams`. | All stream host modules | Violates Project Rule 11 and breaks single-threaded Wasm/host pools. | Story 11 settled design |
| Streaming I/O | Drain `IncomingBody` against `max_body_bytes` incrementally; stream Worker SSE via `CfConn::set_response` + JS `ReadableStream`; stream `open_sse` via `ReadableStreamDefaultReader`. | `streams::worker`, `streams::client` | Buffering unbounded request or SSE bodies violates Project Rule 4. | Story 11 settled design |
| Event-driven wakeups | Park long-poll and live waits via `service.notifier(&name)` + `Waker` or Valtron `TaskStatus::Depends`. | `streams::core`, `streams::worker` | Never busy-spin in a `TaskStatus::Wait` loop. | Story 11 settled design |
| DO storage lifetime | Borrow `state._inner().storage()` -> `DoSqlExecutor::new(storage)` in `DurableStreamDo` instead of moving `state`. | `streams::worker::DurableStreamDo` | Moving `state` prevents `alarm()` from calling `state.storage().set_alarm(...)`. | Story 11 settled design |

## Design

### 1. Cargo dependencies, features, lockfiles, and CI matrix

In `backends/foundation_durables/Cargo.toml`:
- Add `base64 = { workspace = true }` and `foundation_nativeapis = { workspace = true, optional = true, default-features = false }`.
- Ensure `web-sys` on `target_family = "wasm"` enables `"Headers"`, `"Request"`, `"RequestInit"`, `"Response"`, `"ResponseInit"`, `"ReadableStream"`, `"ReadableStreamDefaultReader"`, and `"ReadableStreamReadResult"` (or use `js_sys::Reflect::get`).
- Features:
  - `default = ["multi"]`
  - `multi`, `h3`, `testing`
  - `native-file-vfs = ["dep:foundation_nativeapis", "foundation_nativeapis/vfs-native"]`
  - `native-object-vfs = ["dep:foundation_nativeapis", "foundation_nativeapis/vfs-object-netio"]`
  - `wasm-client = ["foundation_connectrpc/wasm-fetch", "dep:wasm-bindgen", "dep:wasm-bindgen-futures", "dep:web-sys", "dep:js-sys"]`
  - `worker = ["dep:foundation_db", "dep:foundation_netio", "dep:worker", "dep:wasm-bindgen", "dep:wasm-bindgen-futures", "dep:web-sys", "dep:js-sys", "foundation_http/wasm-bindgen-http", "foundation_db/do-sql", "foundation_connectrpc/wasm-fetch"]`
  - `worker-r2 = ["worker", "dep:foundation_nativeapis", "foundation_nativeapis/vfs-object-wasm"]`
- Add `[[test]] name = "stream_server" path = "tests/stream_server/main.rs" required-features = ["multi", "testing"]`.
- Update root `Cargo.lock`, `backends/foundation_durables/examples/cf-promise/Cargo.lock`, and `[packages.foundation_durables]` in `ci/packages.toml` (add `"native-file-vfs,native-object-vfs"` to `runs` / `clippy-runs` and `"--no-default-features --features worker-r2"` to `wasm-runs`).

### 2. Layer 1: `streams::core` (`StreamHttpAdapter`)

Protocol rules:
1. `GET /healthz`: `200 OK`, `application/json`, `{"status":"ok"}`.
2. Body cap: `req.body.len() > service.limits().max_body_bytes` -> `413 Payload Too Large`, `X-Error-Kind: payload_too_large`.
3. Stream name: strip `config.route_prefix`, trim leading `/`, parse via `StreamName::parse`.
4. `OPTIONS`: `204 No Content` with permissive CORS headers (`Allow-Origin: *`, `Allow-Methods: GET, HEAD, PUT, POST, DELETE, OPTIONS`, `Allow-Headers: *`, `Expose-Headers: *`).
5. `PUT`: parse `Content-Type`, `Stream-TTL`, `Stream-Expires-At`, `Stream-Closed`, `Stream-Forked-From`, `Stream-Fork-Offset`, `Stream-Fork-Sub-Offset`; return `201 Created` (with `Location: <route_prefix>/<name>` or `/<name>`) or `200 OK` (idempotent match).
6. `POST`: parse `Content-Type`, `Stream-Seq`, `Producer-Id`/`Producer-Epoch`/`Producer-Seq`, `Stream-Closed`; empty body + `close == true` calls `service.close`; empty body + `close == false` returns `400`; non-empty body calls `service.append` returning `200` (`Created`) or `204` (`Duplicate`).
7. `GET`: parse `offset` (default `ReadFrom::Start`), `live` (`None`, `"long-poll"`, `"sse"`), `cursor`. Catch-up sets `ETag` (`304 Not Modified` on `If-None-Match`), frames `application/json` chunks as `[...]`. Long-poll parks on `service.notifier(&name)` bounded by `long_poll_timeout_ms`. SSE emits `event: data` (base64 + `Stream-SSE-Data-Encoding: base64` for binary) and `event: control` JSON frames bounded by `config.max_sse_response_bytes`.
8. `HEAD`: `200 OK` empty body with `Content-Type`, `Stream-Next-Offset`, `Cache-Control: no-store`, optional `Stream-Closed`, `Stream-TTL` / `Stream-Expires-At`.
9. `DELETE`: `204 No Content`.
10. Errors: map via `foundation_http::shared::durable::status::{status_for, error_kind}` with `X-Error-Kind` and error headers (`Producer-Epoch`, `Producer-Expected-Seq`, `Producer-Received-Seq`, `Stream-Closed`, `Stream-Next-Offset`, `Retry-After`).

### 3. Layer 2: `streams::native` (`NativeStreamServer`)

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

- `NativeStreamServer::builder()` and `NativeStreamServer::start(...)` return `Result<NativeStreamServerHandle, StreamHostError>`.
- `NativeStreamServerBuilder` supports `with_bind_addr`, `with_protocol`, `with_ctx`, `with_stream_config`, `with_limits`, `with_http_config`, `with_ws_config`, `with_memory_vfs`, `with_vfs`, `with_sql_vfs`, `with_file_vfs` (`native-file-vfs`), `with_s3_vfs` / `with_r2_vfs` (`native-object-vfs`).
- `NativeStreamServerHandle` exposes `tcp_addr()`, `udp_addr()` (`h3`), `base_url()`, `streams_url()`, `backend_kind()`, `service()`, `shutdown()`.
- `PrefixedDurableServe` strips `route_prefix` before delegating to `DurableHandler` and rewrites `Location` on `201 Created`.
- Mounts all eight `ewe.durable.v1.DurableStreamService` RPCs (`Create`, `Append`, `Read`, `Subscribe`, `Head`, `Close`, `Delete`, `Fork`) on HTTP/1.1, HTTP/2, and HTTP/3 (`h3`), plus `H2Serve` adapter for HTTP/2 REST.

### 4. Layer 3: `streams::worker` (`StreamWorkerHost`, `DurableStreamDo`, `StreamEdgeRouter`)

- `StreamWorkerHost` mounts all eight ConnectRPC procedures via `ConnectRpcAdapter` + `ConnectSink` (`spawn_local` for `Subscribe`), plus `CfServe` enforcing incremental `IncomingBody` caps, delegating unary/catch-up/long-poll to `StreamHttpAdapter`, and streaming `live=sse` via `CfConn::set_response` over a JS `ReadableStream` subscribed to `service.notifier(&name)`.
- `StreamWorkerHost::from_d1(...)` wires `foundation_db::D1Executor` + `SqlVfs`.
- `DurableStreamDo` lazily initializes `DoSqlExecutor::new(state._inner().storage())` + `SqlVfs` (with optional `with_block_store` / `with_r2_bucket` under `worker-r2`) and runs `SqlVfs::flush` + `SqlVfs::vacuum` inside `alarm()`.
- `StreamEdgeRouter` handles `GET /healthz` on the edge and routes ConnectRPC paths via `X-Stream-Name` (or `DEFAULT_STREAM_OBJECT_NAME` fallback in `PerStream`/`Sharded`).

### 5. Layer 4: `streams::client` (`StreamClientBuilder`)

- Native (`#[cfg(not(target_family = "wasm"))]`) uses `NetioTransport` with configurable `connect_timeout` (`10s`) and `read_timeout` (`60s`).
- Wasm (`#[cfg(all(target_family = "wasm", feature = "wasm-client"))]`) uses `WasmFetchStreamTransport` invoking global `fetch` wrapped in `SendWrapper` and streaming `open_sse` via `ReadableStreamDefaultReader`.
- Worker (`#[cfg(all(target_family = "wasm", feature = "worker"))]`) provides `StubStreamTransport` via `StreamClientBuilder::from_do_stub(stub, streams_url)`.

## Code layout

- `backends/foundation_durables/Cargo.toml`
- `backends/foundation_durables/src/lib.rs`
- `backends/foundation_durables/src/streams/{mod.rs, core/mod.rs, native/mod.rs, worker/mod.rs, client/mod.rs}`
- `backends/foundation_durables/tests/stream_server/{main.rs, infra/{mod.rs, dsl.rs}, acceptance/{mod.rs, http_adapter_specs.rs, native_server_specs.rs, client_builder_specs.rs}}`

## Implementation steps

1. Update `backends/foundation_durables/Cargo.toml`, lockfiles, `ci/packages.toml`, `src/lib.rs`, and `src/streams/mod.rs`.
2. Implement `streams::core` (`StreamBackendKind`, `StreamServerConfig`, `StreamHostError`, `StreamHttpRequest`, `StreamHttpResponse`, `StreamHttpAdapter`, `handle_stream_http_request`).
3. Implement `streams::native` (`NativeStreamServer`, `NativeStreamServerConfig`, `NativeStreamServerBuilder`, `NativeStreamServerHandle`, `PrefixedDurableServe`).
4. Implement `streams::worker` (`StreamWorkerLimits`, `StreamWorkerHost`, `DurableStreamDo`, `StreamEdgeRouting`, `StreamEdgeRouter`).
5. Implement `streams::client` (`StreamClientBuilder`, `WasmFetchStreamTransport`, `StubStreamTransport`).
6. Add strict `ewe_specs` acceptance tests under `tests/stream_server/` (zero `#[path]`) and verify native and Wasm builds.

## Executable specification

```text
acceptance-source: backends/foundation_durables/tests/stream_server/main.rs
acceptance-package: foundation_durables
acceptance-target: stream_server
```

## Tests and evidence

- `cargo test -p foundation_durables --test stream_server --features multi,testing`
- `cargo test -p foundation_durables --test stream_server --features native-file-vfs,native-object-vfs,testing`
- `cargo check -p foundation_durables --target wasm32-unknown-unknown --no-default-features --features wasm-client`
- `cargo check -p foundation_durables --target wasm32-unknown-unknown --no-default-features --features worker`
- `cargo check -p foundation_durables --target wasm32-unknown-unknown --no-default-features --features worker-r2`

## Risks and rollback

- Risk: Wasm feature bleed (`multi` leaking into `wasm-client` or `worker`). Mitigation: explicit `wasm32-unknown-unknown --no-default-features` CI checks.
- Rollback: `streams` is an additive module in `foundation_durables`; reverting leaves `promises` untouched.

## Owner approval

- Status: Approved (migrated from Story 11 approved specification).
