# Durable Streams hosts and clients in `foundation_durables`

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
| Remote Procedure Call (RPC) | A typed network request and response exchange over Connect, gRPC, or gRPC-Web. |
| Representational State Transfer (REST) | The HTTP method-and-header wire style (`PUT`, `POST`, `GET`, `HEAD`, `DELETE`) defined by Durable Streams. |
| Server-Sent Events (SSE) | A one-way HTTP streaming protocol (`text/event-stream`) that pushes live stream chunks to readers. |
| Simple Storage Service (S3) | An object storage protocol used by Amazon Web Services and compatible services. |
| Structured Query Language (SQL) | The relational database language used by `SqlVfs`, `DoSqlExecutor`, and `D1Executor`. |
| Time To Live (TTL) | A sliding expiration duration in seconds set by the `Stream-TTL` header. |
| Transmission Control Protocol (TCP) | The connection-oriented network protocol used by HTTP/1.1, HTTP/2, and WebSocket listeners. |
| Uniform Resource Locator (URL) | The network address string used to target a stream server or endpoint. |
| User Datagram Protocol (UDP) | The datagram network protocol used by HTTP/3 Quick UDP Internet Connections (QUIC) listeners. |
| Virtual File System (VFS) | The swappable byte-and-metadata storage trait (`DurableStreamVfs`) under `DurableStream`. |
| WebAssembly (Wasm) | A portable compilation target verified in CI and executed by browsers and Cloudflare Workers. |
| WebSocket (WS) | A full-duplex protocol upgraded from HTTP for JSON frame stream operations. |

## Product goals

- `../../GOAL.md`

## Context

`foundation_durables` currently hosts `foundation_durables::promises`, which wraps durable promises in native servers, Cloudflare Durable Object (DO) hosts, and remote clients.
The workspace already implements every Durable Streams building block across lower crates:
- `foundation_core::durable::streams` provides the transport-neutral `DurableService`, `DurableStream`, `DurableLimits`, `MemoryVfs`, `SqlVfs`, and `DurableClient`.
- `foundation_http` provides shared Hypertext Transfer Protocol (HTTP) parsers (`shared::durable::{parse, status}`), the native HTTP handler (`native::durable::DurableHandler`), and the WebSocket (WS) handler (`native::durable_ws::DurableWsHandler`).
- `foundation_connectrpc` provides `ConnectRpcAdapter` and `durable_stream_router` for `ewe.durable.v1.DurableStreamService`.
- `foundation_netio` provides the native `NetioTransport` implementing `ClientTransport`.
- `foundation_db` provides `DoSqlExecutor` and `D1Executor` for `SqlVfs` on Cloudflare Workers.
- `foundation_nativeapis` provides `FileVfs`, `S3Vfs`, `R2Vfs`, and `R2BlockStore`.

Callers currently assemble these pieces by hand on each platform.
WebAssembly (Wasm) callers also lack a shared `ClientTransport` over Fetch and a reusable Durable Object host for streams.

Story 11 adds `foundation_durables::streams` beside `foundation_durables::promises` without duplicating protocol logic:
- **`streams::core`**: Shared configuration (`StreamServerConfig`, `StreamBackendKind`), core re-exports, and `StreamHttpAdapter`. `StreamHttpAdapter` uses `foundation_http::shared::durable::{parse, status}` so native and Wasm hosts share identical HTTP semantics.
- **`streams::native`**: `NativeStreamServer` and `NativeStreamServerBuilder` mounting `DurableHandler`, `DurableWsHandler`, and `ConnectRpcAdapter` over `MemoryVfs`, `FileVfs`, `SqlVfs`, `S3Vfs`, or `R2Vfs`. The HTTP adapter strips `route_prefix` before delegating to `DurableHandler` and rewrites `Location`, so all surfaces resolve the same `StreamName`. `NativeStreamServerHandle` exposes `base_url()` for ConnectRPC and `streams_url()` for stream clients.
- **`streams::worker`**: Reusable `StreamWorkerHost`, `DurableStreamDo`, and `StreamEdgeRouter` over Cloudflare Workers `worker::Request`, `DoSqlExecutor`, optional `R2BlockStore`, and optional `D1Executor`. `StreamWorkerHost` drains `IncomingBody` incrementally against `max_body_bytes` and streams Server-Sent Events (SSE) via `CfConn::set_response`. `DurableStreamDo` builds `DoSqlExecutor::new(state._inner().storage())` so it keeps `worker::State` for `alarm()`.
- **`streams::client`**: Unified `StreamClientBuilder` supporting native (`NetioTransport`), browser and Worker Wasm (`WasmFetchStreamTransport`), and Worker-to-DO calls (`StubStreamTransport`).

```mermaid
flowchart LR
    Client["StreamClientBuilder (Native / Wasm / Stub)"] -->|"HTTP / SSE / ConnectRPC"| Edge["NativeStreamServer or StreamEdgeRouter"]
    Edge -->|"Native TCP/UDP"| NativeHost["Prefixed DurableHandler + DurableWsHandler + ConnectRpcAdapter"]
    Edge -->|"Cloudflare DO Stub"| WorkerHost["DurableStreamDo + StreamWorkerHost"]
    NativeHost --> Service["DurableService (foundation_core)"]
    WorkerHost --> Adapter["StreamHttpAdapter + CfConn SSE + ConnectRpcAdapter"]
    Adapter --> Service
    Service --> Vfs["MemoryVfs / FileVfs / SqlVfs / S3Vfs / R2Vfs"]
```
*Caption: `foundation_durables::streams` composes native servers, Cloudflare Durable Object hosts, and unified clients over one `DurableService` core.*

## Rust runtime

Valtron (`#[valtron_test]`) runs native tests, and `wasm32-unknown-unknown` runs Wasm client and Cloudflare Worker targets.
Library code never calls `valtron::initialize_pool`.
Any Valtron task in `foundation_durables::streams` that waits on input/output (I/O), live stream tail notifications, or signals parks with `TaskStatus::Depends` or event-driven `Notifier` and `Waker` wakeups.
Tasks never busy-spin on `TaskStatus::Wait` loops or poll unnecessarily.

## Owner's outcome

As an application developer, I want native server builders, Cloudflare Durable Object hosts, and native plus WebAssembly clients in `foundation_durables::streams` so I can host and consume Durable Streams with the same workflow as `foundation_durables::promises`.

## Start

`foundation_durables` exports `pub mod promises` with `promises::{core, http, client, native, worker}` and strict `ewe_specs` acceptance tests in `tests/promise_server/`.
Lower crates already provide `DurableService`, `DurableLimits`, `MemoryVfs`, `SqlVfs`, `DurableClient`, `DurableHandler`, `DurableWsHandler`, `ConnectRpcAdapter`, `NetioTransport`, `DoSqlExecutor`, `D1Executor`, `FileVfs`, `S3Vfs`, `R2Vfs`, and `R2BlockStore`.

## Behaviours

- B1: `foundation_durables` exports `pub mod streams` with submodules `core`, `client`, native-only `native`, and `wasm32` `worker`-gated `worker`.
- B2: `streams::core` defines `StreamServerConfig` (deriving `Clone, Debug`), `StreamBackendKind`, `StreamHostError`, `StreamHttpRequest`, `StreamHttpResponse`, and `StreamHttpAdapter`. `StreamHttpAdapter` serves `PUT` (including `Location`), `POST`, `GET` (catch-up, long-poll, SSE), `HEAD`, `DELETE`, `OPTIONS`, and `GET /healthz`.
- B3: `streams::native` provides `NativeStreamServer`, `NativeStreamServerBuilder`, `NativeStreamServerConfig`, and `NativeStreamServerHandle`. It wraps `DurableHandler` to strip `route_prefix` and rewrite `Location`, mounts `DurableWsHandler` and `ConnectRpcAdapter`, and exposes `base_url()` and `streams_url()`.
- B4: `streams::worker` provides `StreamWorkerLimits`, `StreamWorkerHost`, `DurableStreamDo`, `StreamEdgeRouting`, and `StreamEdgeRouter`. `StreamWorkerHost` enforces `max_body_bytes` incrementally while draining `IncomingBody`, serves unary/long-poll responses via `StreamHttpAdapter`, and streams SSE via `CfConn::set_response` over a JS `ReadableStream`. `DurableStreamDo` borrows `state._inner().storage()` for `DoSqlExecutor::new`, keeps `worker::State` for `alarm()`, and supports optional `R2BlockStore` (`worker-r2`) or `D1Executor`. `StreamEdgeRouter` handles `/healthz` and ConnectRPC paths in all routing modes.
- B5: `streams::client` provides `StreamClientBuilder` returning `DurableClient`. Native builds default to `NetioTransport`. Wasm builds with `wasm-client` default to `WasmFetchStreamTransport` (implementing `ClientTransport` including `open_sse` over `web_sys::ReadableStreamDefaultReader`). Worker builds also expose `StubStreamTransport` over `worker::Stub`.
- B6: Cargo feature gates (`native-file-vfs`, `native-object-vfs`, `worker-r2`, `wasm-client`, `worker`, `h3`, `multi`, `testing`) keep default builds lean, and `ci/packages.toml` plus both lockfiles match the feature matrix.
- B7: Strict `ewe_specs` acceptance tests live in `backends/foundation_durables/tests/stream_server/` with zero `#[path]` attributes and zero inline `#[cfg(test)]` modules.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | 01-durables-streams-hosts | after-feature | Acceptance tests in `tests/stream_server/` pass for `StreamHttpAdapter`, `NativeStreamServer`, and `StreamClientBuilder`, and Wasm builds pass for `wasm-client`, `worker`, and `worker-r2`. |
| 02 | 02-story-verification | after-story | Full verification passes on macOS, Kiri Linux, and WebAssembly (Wasm) Continuous Integration (CI) targets. |

## Authority and boundaries

This story owns:
- `backends/foundation_durables/Cargo.toml` feature gates and `stream_server` test target
- Root `Cargo.lock`, `backends/foundation_durables/examples/cf-promise/Cargo.lock`, and `[packages.foundation_durables]` in `ci/packages.toml`
- `backends/foundation_durables/src/lib.rs` and `backends/foundation_durables/src/streams/{mod.rs, core/mod.rs, native/mod.rs, worker/mod.rs, client/mod.rs}`
- Strict `ewe_specs` acceptance tests in `backends/foundation_durables/tests/stream_server/`

Webhook subscription management (`foundation_event_stream`), new storage engine implementations, and changes to the wire protocol in `foundation_core` remain outside this story.
