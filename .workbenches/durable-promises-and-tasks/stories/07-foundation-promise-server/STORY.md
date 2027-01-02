# Foundation promise server

## Glossary

| Term | Definition |
| --- | --- |
| Application Programming Interface (API) | A set of Rust traits, structs, and methods that callers use to interact with a subsystem. |
| Continuous Integration (CI) | The automated build, lint, and test pipeline configured in `ci/packages.toml`. |
| Domain-Specific Language (DSL) | The structured `given_*`, `when_*`, `then_*`, and `and_*` helpers used in acceptance tests. |
| Durable Object (DO) | A stateful Cloudflare Workers actor that holds one authoritative SQLite database or worker loop. |
| Hypertext Transfer Protocol (HTTP) | The network transport protocol for HTTP/1.1, HTTP/2, and HTTP/3 requests and responses. |
| JavaScript Object Notation (JSON) | A text data format used by the plain HTTP routes and Connect JSON codec. |
| Protocol Buffers (Protobuf) | The schema language in `promise.proto` that generates wire message structs and service traits. |
| Remote Procedure Call (RPC) | A typed network request and response exchange over Connect, gRPC, or gRPC-Web. |
| Representational State Transfer (REST) | Resource-oriented HTTP endpoints that accept and return JSON payloads. |
| Structured Query Language (SQL) | The relational database language used by `SqlPromiseStore` and `DoSqlStore`. |
| Time To Live (TTL) | A millisecond duration after which a worker capability registration expires unless refreshed. |
| WebAssembly (Wasm) | A portable compilation target verified in CI and executed by Cloudflare Workers. |

## Product goals

- `../../GOAL.md`

## Context

Stories 1 through 6 built the durable promise core, attached documents, `DurableTaskClient`, `DurableWorker`, child steps, and the append-only audit log inside `foundation_core` and `foundation_db`.
Those components currently execute against an in-process `LocalStoreTransport`.
Applications now need a network server and a remote transport so callers and distributed workers run durable workflows across processes and across Cloudflare Workers.

Story 7 introduces one crate, `backends/foundation_promise/`, that combines all server, client, and host layers.
The crate defines one Protocol Buffers (Protobuf) contract in `proto/ewe/promise/v1/promise.proto`.
`buffa-build` and `foundation_connectrpc_codegen` generate all wire messages, service traits, and typed Remote Procedure Call (RPC) clients at build time.

An authoritative, WebAssembly (Wasm)-safe core (`PromiseServer<S: PromiseStore>`) wraps any `PromiseStore` backend (`MemoryPromiseStore`, `SqlPromiseStore`, or `CfDoPromiseStore`).
The core verifies signed request envelopes, tracks worker capabilities with Time To Live (TTL) leases, polls claimable pending tasks, and drives `WatchPromise` settlement streams.
Two protocol adapters expose the exact same `PromiseServer<S>`: a ConnectRPC service (`PromiseRpcService<S>`) speaking Connect, gRPC, and gRPC-Web, and a plain Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON) router.

On the caller and worker side, `RemotePromiseTransport` implements `foundation_core::durable::promises::shared::PromiseTransport` over `Arc<dyn foundation_connectrpc::Transport>`.
Existing `DurableTaskClient` and `DurableWorker` workflows, including `#[valtron::durable_task]` handlers, child steps, documents, and audit queries, run over the network without code changes.

Two hosts serve the crate:
- `PromiseNativeServer` mounts `ConnectRpcServe` (HTTP/1.1), `ConnectRpcServeH2` (HTTP/2), `ConnectRpcServeH3` (HTTP/3 over User Datagram Protocol (UDP) via `serve_h3` behind `h3`), and the plain HTTP/JSON router through `foundation_http::native::app::ServerApp`.
- `PromiseWorkerHost` runs on Cloudflare Workers and Durable Objects (DOs) behind the `worker` feature on `wasm32`.
A standalone deployable Cloudflare example lives at `backends/foundation_promise/examples/cf-promise/`.
The example deploys to Cloudflare Workers with `ewe_sandbox` and a `Sandboxfile` through the platform Cloudflare control plane, with a matching user guide at `backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-promise-workers-cloudflare.md`.

```mermaid
flowchart LR
    Client["DurableTaskClient / DurableWorker"] --> RPT["RemotePromiseTransport"]
    RPT --> Net["ConnectRPC / HTTP/1.1 / HTTP/2 / HTTP/3 / JSON"]
    Net --> Host["PromiseNativeServer or PromiseWorkerHost"]
    Host --> RPC["PromiseRpcService / HTTP JSON Router"]
    RPC --> Core["PromiseServer (S: PromiseStore)"]
    Core --> Store["MemoryPromiseStore / SqlPromiseStore / CfDoPromiseStore"]
```
*Caption: Clients and workers talk through `RemotePromiseTransport` to a native or Cloudflare host backed by `PromiseServer`.*

## Rust runtime

Valtron (`#[valtron_test]`) for native tests and `wasm32` Cloudflare Worker runtime for Worker hosts.

## Owner's outcome

As a platform developer, I want one `foundation_promise` server and remote transport crate so `DurableTaskClient` and `DurableWorker` run unchanged over ConnectRPC, plain HTTP/JSON, native HTTP/1.1, HTTP/2, and HTTP/3 servers, and Cloudflare Workers with Durable Objects.

## Start

`foundation_core` provides `PromiseStore`, `PromiseTransport`, `DurableTaskClient`, and `DurableWorker`.
`foundation_db` provides `SqlPromiseStore` and `CfDoPromiseStore`.
`foundation_connectrpc` and `foundation_http` provide the RPC router, transports, `ServerApp`, and Cloudflare `CfServe` bridge.

## Behaviours

- B1: `backends/foundation_promise/` joins the Cargo workspace and `ci/packages.toml` with isolated `runs`/`clippy-runs` and `wasm = "enforce"`; `examples/cf-promise/` joins `[workspace].exclude` and `[groups.examples]`.
- B2: `PromiseStore` and `PromiseTransport` expose `poll_pending_task`; `proto/ewe/promise/v1/promise.proto` compiles with `buffa-build` (`json` feature) and `foundation_connectrpc_codegen` using Proto3 `optional` fields and raw canonical JSON strings for bit-for-bit `SignedRequest<T>` verification.
- B3: `PromiseServer<S>` stays Wasm-safe with zero HTTP dependencies, verifies signed envelopes, enforces optional registered-action checks, manages worker capability TTLs, encodes lossless `PromiseErrorDetail` payloads, and streams terminal settlements for `WatchPromise`.
- B4: `PromiseRpcService<S>` exposes Connect, gRPC, and gRPC-Web via `promise_router`, and `src/http/` exposes Representational State Transfer (REST) JSON endpoints (`/v1/promises`, `/v1/promises/:id`, `/v1/promises/by-name/:unique_name`, `/v1/tasks`, `/v1/workers`, `/v1/audit`, `/healthz`) over the same `PromiseServer<S>`.
- B5: `RemotePromiseTransport` implements `PromiseTransport` over `Arc<dyn foundation_connectrpc::Transport>` (including `StubTransport` with `SendWrapper` on `wasm32`) so `DurableTaskClient` and `DurableWorker` run end-to-end over the network without changes.
- B6: `PromiseNativeServer` mounts HTTP/1.1, HTTP/2, HTTP/3 (via `serve_h3` on UDP alongside `HttpServer` TCP behind `h3`), and plain HTTP/JSON (`app.router.add_route_any`) using per-protocol `Router::into_handler()` on `ServerApp`.
- B7: `PromiseWorkerHost` and `examples/cf-promise/` run an authoritative `PromiseCoordinatorDo` (`foundation_db/do-sql` with `new_sqlite_classes` and `spawn_local` streaming `WatchPromise` in `CfServe`) with 2 to 4 named `PromiseWorkerDo` Durable Objects, deployed via `ewe_sandbox` and `Sandboxfile` with a guide at `backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-promise-workers-cloudflare.md`.
- B8: One spec-by-example Domain-Specific Language (DSL) suite in `tests/promise_server/` passes across in-process `ConnectRpcHandler`, live HTTP/1.1, live HTTP/2, live HTTP/3, live plain HTTP/JSON, and Cloudflare Worker/DO verification.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | 01-foundation-promise-server | after-feature | Acceptance DSL and multi-transport conformance suite pass on all native and HTTP/JSON drivers. |
| 02 | 02-story-verification | after-story | Full verification passes on macOS, Kiri Linux, `wasm32` Continuous Integration (CI) checks, and `examples/cf-promise` build/verification. |

## Authority and boundaries

This story owns `backends/foundation_promise/`, its Protobuf contract, build script, core server, ConnectRPC adapter, plain HTTP/JSON router, `RemotePromiseTransport`, native server host, Cloudflare Worker and Durable Object host, `backends/foundation_promise/examples/cf-promise/`, acceptance tests in `backends/foundation_promise/tests/promise_server/`, root `Cargo.toml` registration, and `ci/packages.toml` registration.
Multi-region consensus replication, external OAuth identity providers, and web dashboard user interfaces remain outside this story.
