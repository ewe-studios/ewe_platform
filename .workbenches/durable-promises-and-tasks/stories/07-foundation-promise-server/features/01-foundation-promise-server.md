# Feature: Foundation promise server, remote transport, and multi-host adapters

## Glossary

| Term | Definition |
| --- | --- |
| Application Programming Interface (API) | A set of Rust traits, structs, and methods that callers use to interact with a subsystem. |
| Continuous Integration (CI) | The automated build, lint, and test pipeline defined in `ci/packages.toml`. |
| Coordinated Universal Time (UTC) | The global time standard used for millisecond timestamps from the injected `Clock`. |
| Domain-Specific Language (DSL) | The structured `given_*`, `when_*`, `then_*`, and `and_*` helpers used in `ewe_specs` acceptance tests. |
| Durable Object (DO) | A stateful Cloudflare Workers actor that runs one authoritative SQLite store or worker loop. |
| Hypertext Transfer Protocol (HTTP) | The wire protocol covering HTTP/1.1, HTTP/2, and HTTP/3 transport layers. |
| JavaScript Object Notation (JSON) | A text data format used by the plain HTTP routes and Connect JSON codec. |
| Protocol Buffers (Protobuf) | The schema language compiled by `buffa-build` and `foundation_connectrpc_codegen`. |
| Remote Procedure Call (RPC) | A typed request and response exchange over Connect, gRPC, or gRPC-Web. |
| Representational State Transfer (REST) | Resource-oriented HTTP endpoints that accept and return JSON payloads. |
| Structured Query Language (SQL) | The database language used by `SqlPromiseStore` and Cloudflare `DoSqlStore`. |
| Time To Live (TTL) | The millisecond validity window of a worker capability registration before expiry. |
| WebAssembly (Wasm) | A portable compilation target verified in CI and executed on Cloudflare Workers. |

## Context

### 1. Workspace and Continuous Integration (CI) registration

Create `backends/foundation_promise/` with a `Cargo.toml` that follows `backends/foundation_ai_agentrpc/Cargo.toml` conventions.
The root `[workspace].members` glob `"backends/foundation_*"` includes `backends/foundation_promise` automatically.

Update root `Cargo.toml`:
- Keep `foundation_promise` out of root `[workspace.dependencies]` until another workspace crate consumes it so Cargo reports zero unused workspace dependency warnings.
- Add `"backends/foundation_promise/examples/cf-promise"` under `[workspace].exclude` when the standalone example is created.

Update `ci/packages.toml`:
- Add `"backends/foundation_promise/examples/cf-promise/Cargo.toml"` under `[groups.examples].manifests` when the example is created.
- Add `[packages.foundation_promise]`:

```toml
[packages.foundation_promise]
fmt = "enforce"
runs = ["", "h3", "testing,h3"]
clippy-runs = ["", "h3", "testing,h3"]
clippy-deny-warnings = true
wasm = "enforce"
wasm-runs = [
  "--no-default-features --features wasm-client",
  "--no-default-features --features worker",
]
wasm-deny-warnings = true
```

Feature flags in `backends/foundation_promise/Cargo.toml`:
- `default = ["multi"]`
- `multi`: enables native server host (`src/native/`), `foundation_core/multi`, `foundation_http/multi`, and `foundation_connectrpc/rpc_multi`.
- `h3`: enables `multi`, `foundation_http/quic`, and `foundation_connectrpc/h3` for HTTP/3 (`ConnectRpcServeH3`, `serve_h3`, and `H3Transport`).
- `wasm-client`: enables `foundation_connectrpc/wasm-fetch` for browser and WebAssembly clients.
- `worker`: enables Cloudflare Workers and Durable Object (DO) host (`src/worker/`) on `wasm32`, `dep:worker`, `dep:wasm-bindgen`, `dep:wasm-bindgen-futures`, `dep:web-sys`, `dep:js-sys`, `foundation_http/wasm-bindgen-http`, `foundation_db/do-sql`, and `foundation_connectrpc/wasm-fetch`. Never enables `multi`.
- `testing`: enables `foundation_core/test-clock` and `foundation_connectrpc/testing` for test helpers and multi-transport conformance drivers.
- Depend on `buffa = { workspace = true, features = ["json"] }` explicitly so generated JSON codecs compile cleanly.

### 2. Protocol Buffers (Protobuf) wire contract

Define the wire contract in `backends/foundation_promise/proto/ewe/promise/v1/promise.proto` under `package ewe.promise.v1;`.
Compile messages in `build.rs` with `buffa_build::Config::new().generate_json(true).generate_views(false)` and generate service code with `foundation_connectrpc_codegen::generate_services`, matching `backends/foundation_ai_agentrpc/build.rs`.
Include the generated output in `src/proto.rs` under `pub mod v1` and `pub mod promise_service`, matching `backends/foundation_ai_agentrpc/src/proto.rs`.

`service PromiseService` exposes these Remote Procedure Call (RPC) methods:

| Category | RPC method | Streaming | Purpose |
| --- | --- | --- | --- |
| Promises | `CreatePromise` | Unary | Creates a taskless promise idempotently from a signed envelope. |
| Promises | `CreateTask` | Unary | Creates a promise and linked task idempotently from a signed envelope. |
| Promises | `GetById` | Unary (`NO_SIDE_EFFECTS`) | Reads one promise by deterministic `PromiseId`. |
| Promises | `GetByName` | Unary (`NO_SIDE_EFFECTS`) | Reads one promise by `unique_name`. |
| Tasks | `LockTask` | Unary | Claims a `Pending` or `Unlocked` task for the signed worker. |
| Tasks | `HeartbeatTask` | Unary | Renews the active lease (`renew_lease`) for the owning worker. |
| Tasks | `UnlockTask` | Unary | Voluntarily releases the active lock (`release_lock`). |
| Tasks | `ExpireLease` | Unary | Runs server-clock lease expiry for one promise identifier. |
| Settlement | `SettlePromise` | Unary | Settles a taskless promise into `Resolved` or `RejectedFailed`. |
| Settlement | `SettleTask` | Unary | Atomically settles a locked task and its linked promise. |
| Settlement | `CancelPromise` | Unary | Cancels a promise and cascades to pending descendants. |
| Settlement | `ExpireDeadline` | Unary | Runs server-clock deadline expiry for one promise identifier. |
| Documents | `UpdateDocument` | Unary | Updates or clears the attached document on a pending promise. |
| Audit | `ListAuditEvents` | Unary (`NO_SIDE_EFFECTS`) | Queries append-only audit events with cursor pagination. |
| Workers | `RegisterWorker` | Unary | Registers a signed worker public key, worker identifier, `(action_name, version)` pairs, and Time To Live (TTL) in milliseconds. |
| Workers | `ListWorkerCapabilities` | Unary (`NO_SIDE_EFFECTS`) | Lists active non-expired worker registrations and supported `(action_name, version)` capabilities. |
| Workers | `PollPendingTask` | Unary | Returns one claimable pending or unlocked task matching a requested `(action_name, version)` list. |
| Watch | `WatchPromise` | Server stream | Streams the terminal `Promise` state immediately if settled, or when settlement occurs. |

Signed envelope and wire fidelity rules:
- Every mutating RPC (`CreatePromise`, `CreateTask`, `LockTask`, `HeartbeatTask`, `UnlockTask`, `SettlePromise`, `SettleTask`, `CancelPromise`, `UpdateDocument`, `RegisterWorker`) carries a `SignedEnvelope` message containing `actor_public_key` (bytes) and `signature` (bytes) alongside the typed request fields.
- Optional scalar fields in Proto3 messages use explicit `optional` keywords (`optional uint64`, `optional string`, `optional bytes`) so presence is preserved bit-for-bit during `SignedRequest<T>` reconstruction and signature verification.
- `PromisePayload::Json` carries a raw canonical JSON string on the wire so canonical signing bytes match bit-for-bit across client and server.
- Structured `PromiseStoreError` variants map deterministically to Connect `Code` values plus a lossless `PromiseErrorDetail` protobuf detail carrying `error_kind`, `message`, optional `settled_promise` (for `AlreadySettled(Box<Promise>)`), and optional `expected_version` / `actual_version` (for `DocumentVersionConflict`).
- `PromiseStore` and `PromiseTransport` both expose `poll_pending_task(&self, capabilities: &[(String, String)]) -> PromiseFuture<'_, Option<Promise>>`; `MemoryPromiseStore` and `SqlPromiseStore` (using `idx_durable_tasks_poll`) return the oldest claimable task ordered by `(created_at, id)`.

### 3. Authoritative core (`src/core/`, zero Hypertext Transfer Protocol (HTTP), WebAssembly (Wasm)-safe)

`src/core/` imports zero HTTP, socket, or thread-pool dependencies so it compiles cleanly on native and `wasm32`.

`PromiseServerConfig` holds all operational limits (no hard-coded constants in code paths):
- `pub require_registered_action: bool` — default `false`. When `true`, `create_task` rejects any `(action_name, version)` with no active registered worker.
- `pub worker_capability_ttl_ms: u64` — default `60_000` (60 seconds). Bounds default and maximum registration TTL.
- `pub watch_poll_interval_ms: u64` — default `50` (50 milliseconds). Controls fallback poll cadence for backends without push wakeups.
- `pub max_workers: usize` — default `1_024`. Caps tracked worker registrations.
- `pub max_capabilities_per_worker: usize` — default `256`. Caps `(action_name, version)` pairs per worker.
- `pub max_json_body_bytes: usize` — default `1_048_576` (1 MiB, matching nginx default client body size). Caps plain HTTP/JSON request bodies.
- Fluent builder methods set every field.

`PromiseServer<S: PromiseStore>`:
- Wraps `Arc<S>`, `Ctx` (for the injected `Clock`), `Arc<dyn SignatureVerifier>`, `PromiseServerConfig`, and an in-memory worker capability registry keyed by `(worker_id, actor_public_key)`.
- Reads Coordinated Universal Time (UTC) milliseconds from the injected `Clock` in `Ctx`, never from `SystemTime::now()`.
- Prunes expired worker registrations lazily on `RegisterWorker`, `ListWorkerCapabilities`, `CreateTask` (when `require_registered_action` is `true`), and `PollPendingTask`.
- Exposes `poll_pending_task(&self, capabilities: &[(String, String)]) -> Result<Option<Promise>, PromiseServerError>` so remote worker pools discover claimable tasks before calling `lock_task`.
- Drives `WatchPromise` by awaiting `store.wait_settled(id)` and emitting one terminal `WatchPromiseEvent` before closing the stream cleanly.

ConnectRPC service adapter (`src/core/rpc.rs`):
- `PromiseRpcService<S>` implements the generated `v1::promise_service::PromiseService` trait.
- `promise_router<S: PromiseStore + 'static>(server: Arc<PromiseServer<S>>) -> Router` registers `PromiseRpcService<S>` and returns a `Router` ready for `.into_handler()` (`ConnectRpcHandler`).
- `ConnectRpcHandler` speaks Connect, gRPC, and gRPC-Web automatically.

### 4. Plain HTTP and JavaScript Object Notation (JSON) router (`src/http/`)

`src/http/` mounts Representational State Transfer (REST) JSON endpoints over the exact same `Arc<PromiseServer<S>>`:

| Method | Path | Core operation |
| --- | --- | --- |
| `GET` | `/healthz` | Returns `200 OK` with `{"status":"ok"}`. |
| `POST` | `/v1/promises` | `create_promise` |
| `GET` | `/v1/promises/:id` | `get_by_id` |
| `GET` | `/v1/promises/by-name/:unique_name` | `get_by_name` |
| `POST` | `/v1/promises/:id/settle` | `settle_promise` |
| `POST` | `/v1/promises/:id/cancel` | `cancel` |
| `POST` | `/v1/promises/:id/expire-deadline` | `expire_deadline` |
| `PUT` | `/v1/promises/:id/document` | `update_document` |
| `POST` | `/v1/tasks` | `create_task` |
| `POST` | `/v1/tasks/:id/lock` | `lock_task` |
| `POST` | `/v1/tasks/:id/heartbeat` | `renew_lease` |
| `POST` | `/v1/tasks/:id/unlock` | `release_lock` |
| `POST` | `/v1/tasks/:id/expire-lease` | `expire_lease` |
| `POST` | `/v1/tasks/:id/settle` | `settle_task` |
| `POST` | `/v1/tasks/poll` | `poll_pending_task` |
| `POST` | `/v1/workers/register` | `register_worker` |
| `GET` | `/v1/workers` | `list_worker_capabilities` |
| `GET` | `/v1/audit` | `list_audit_events` (`promise_id`, `root_scope`, `after_seq`, `limit` query params) |

HTTP/JSON handler rules:
- Check request body size against `PromiseServerConfig::max_json_body_bytes` before decoding; return `413 Payload Too Large` when exceeded.
- Return structured JSON error envelopes (`{"code": "...", "message": "...", "detail": ...}`) with exact HTTP status codes (`400`, `403`, `404`, `409`, `412`, `413`, `500`).
- Stream responses without buffering unbounded payloads.

### 5. Remote `PromiseTransport` (`src/client/`)

`RemotePromiseTransport` implements `foundation_core::durable::promises::shared::PromiseTransport`.

```mermaid
sequenceDiagram
    participant App as DurableTaskClient / DurableWorker
    participant RPT as RemotePromiseTransport
    participant Proto as PromiseServiceClient
    participant Tr as Transport (H1 / H2 / H3 / Stub)
    participant Srv as PromiseServer

    App->>RPT: create_task(SignedRequest)
    RPT->>Proto: Encode CreateTaskRequest + SignedEnvelope
    Proto->>Tr: Send ConnectRPC unary call
    Tr->>Srv: Dispatch PromiseService/CreateTask
    Srv-->>Tr: CreateTaskResponse (or typed error detail)
    Tr-->>Proto: Decode response
    Proto-->>RPT: Map back to CreateOutcome or PromiseStoreError
    RPT-->>App: Return PromiseFuture result
```
*Caption: `RemotePromiseTransport` translates `PromiseTransport` calls into generated ConnectRPC calls and recovers typed store errors.*

Client design rules:
- Holds a generated `PromiseServiceClient` backed by `Arc<dyn foundation_connectrpc::Transport>` and cached `NameLimits` (configurable via `RemotePromiseTransportConfig`, defaulting to `NameLimits::default()`).
- Supports every `foundation_connectrpc::Transport`: `H1Transport`, `H2Transport`, `H3Transport`, `WsTransport`, `wasm-fetch`, in-process `ConnectRpcHandler` test transport, and a Cloudflare `worker::Stub` transport adapter (`StubTransport` behind `worker`, implementing `uses_fixed_request_body() == true`, `streams_in_request() == true`, and `SendWrapper` for `!Send` JS handles on `wasm32`).
- Maps `wait_settled(id)` to the server-streaming `WatchPromise` RPC and returns the terminal `Promise`.
- Exposes helper methods `register_worker`, `list_worker_capabilities`, and `poll_pending_task` for remote worker pools.
- Plugs directly into `DurableTaskClient<RemotePromiseTransport>` and `DurableWorker<RemotePromiseTransport>` with zero changes to `#[valtron::durable_task]` handlers, child steps, attached documents, or audit queries.

### 6. Native server host (`src/native/`, gated on `multi` and `h3`)

`PromiseNativeServer` mounts both ConnectRPC and plain HTTP/JSON on `foundation_http::native::app::ServerApp`.

- Each protocol mode constructs its own `Router::into_handler()` (`ConnectRpcHandler`) instance and registers routes with `app.router.add_route_any(...)`.
- HTTP/1.1 app (`HttpApp<Arc<dyn Serve>>`): mounts ConnectRPC procedures with `ConnectRpcServe::from_arc(handler)` and mounts `/v1/*` and `/healthz` with the plain HTTP/JSON `Serve` adapter.
- HTTP/2 app (`HttpApp<Arc<dyn H2Serve>>`): mounts ConnectRPC procedures with `ConnectRpcServeH2::new(...)` and mounts plain HTTP/JSON routes on an `H2Serve` adapter.
- HTTP/3 listener (`serve_h3` over User Datagram Protocol (UDP), gated on `h3`): runs alongside `HttpServer` on Transmission Control Protocol (TCP) and mounts ConnectRPC procedures with `ConnectRpcServeH3::new(...)`.
- Accepts `ServeTimeouts` and `ServerConfig` for clean bind, port discovery (`0` for ephemeral test ports), and graceful shutdown.

### 7. Cloudflare Workers and Durable Objects host (`src/worker/`, gated on `worker` + `wasm32`)

`src/worker/` follows the `backends/foundation_ai_agentrpc/src/host/worker/` architecture (`CfServe`, `CfHttpApp`, `worker::Stub`).

```mermaid
flowchart LR
    Edge["Cloudflare Worker (PromiseWorkerHost)"] --> Coord["PromiseCoordinatorDo (CfDoPromiseStore / DoSqlStore)"]
    Edge --> Pool1["PromiseWorkerDo (worker-1)"]
    Edge --> Pool2["PromiseWorkerDo (worker-2)"]
    Edge --> PoolN["PromiseWorkerDo (worker-N, 2..4)"]
    Pool1 -->|"worker::Stub RPC"| Coord
    Pool2 -->|"worker::Stub RPC"| Coord
    PoolN -->|"worker::Stub RPC"| Coord
```
*Caption: The edge Worker routes client requests to the authoritative coordinator Durable Object and dispatches work across 2 to 4 worker Durable Objects.*

Host components:
- `PromiseWorkerHost`: implements `CfServe` on `CfHttpApp`, uses `wasm_bindgen_futures::spawn_local` to drive streaming `WatchPromise` responses inside `CfServe`, strips untrusted forwarded headers, forwards RPC and `/v1/*` requests to the authoritative `PromiseCoordinatorDo`, and forwards worker execution triggers to named `PromiseWorkerDo` instances.
- `PromiseCoordinatorDo`: wraps `CfDoPromiseStore` (`foundation_db/do-sql`, `new_cf_do_promise_store` over `DoSqlStore`) inside `PromiseServer<CfDoPromiseStore>`, runs migrations on startup, and serves ConnectRPC and plain HTTP/JSON over its `fetch` entry point.
- `PromiseWorkerDo`: runs a `DurableWorker<RemotePromiseTransport>` backed by `StubTransport` pointing at `PromiseCoordinatorDo`, registers its `(action_name, version)` capabilities on startup, polls claimable tasks, and executes durable tasks and child steps.
- Deployable example at `backends/foundation_promise/examples/cf-promise/`:
  - Standalone crate (`[workspace]` in its `Cargo.toml`, `crate-type = ["cdylib", "rlib"]`).
  - `wrangler.toml` declaring `PROMISE_COORDINATOR` (`PromiseCoordinatorDo`, `new_sqlite_classes = ["PromiseCoordinatorDo"]` in migration `v1`), `PROMISE_WORKERS` (`PromiseWorkerDo`, 2 to 4 named worker instances such as `worker-1`..`worker-4`), and build command `worker-build --release`.
  - `Sandboxfile` deploying the Worker and Durable Objects to Cloudflare Workers via `ewe_sandbox` through the platform Cloudflare control plane.
  - Matching user guide at `backends/foundation_sandbox/docs/guides/cloudflare/how-to-deploy-promise-workers-cloudflare.md`, linked from the demo README and the sandbox guide index.

### 8. Tests-first acceptance and transport-driver conformance plan

All tests live in `backends/foundation_promise/tests/` with zero inline `#[cfg(test)] mod tests` blocks.
Strict spec-by-example acceptance tests live in `backends/foundation_promise/tests/promise_server/` using `ewe_specs`, with zero `#[path]` attributes, and every `#[scenario]` executes `given_*`, `when_*`, and `then_*` Domain-Specific Language (DSL) steps.

One shared conformance suite exercises the full lifecycle across six transport drivers:
1. In-process `ConnectRpcHandler`
2. Live HTTP/1.1 (`H1Transport` + `ConnectRpcServe`)
3. Live HTTP/2 (`H2Transport` + `ConnectRpcServeH2`)
4. Live HTTP/3 (`H3Transport` + `ConnectRpcServeH3`, gated on `h3`)
5. Live plain HTTP/JSON routes (`/v1/*` and `/healthz`)
6. Cloudflare Worker and Durable Object local or live deployment verification (`examples/cf-promise`)

## Scenarios

```gherkin
Feature: Foundation promise server, remote transport, and multi-host adapters

  Rule: RemotePromiseTransport drives full durable workflows unchanged over every ConnectRPC transport

    Scenario: Client and worker execute a root task, child step, document update, settlement, and audit query over ConnectRPC
      Given a PromiseServer backed by SqlPromiseStore and mounted on a transport driver
      And a DurableTaskClient and DurableWorker connected through RemotePromiseTransport
      When the worker registers its action capability and the client schedules a root task that spawns a child step and updates its document
      Then the worker claims and executes both tasks and settles the root promise as Resolved
      And WatchPromise delivers the terminal Resolved promise to the waiting client
      And list_audit_events returns the complete ordered workflow history

    Scenario: Wire error round-trips preserve exact PromiseStoreError variants
      Given a PromiseServer with a locked task owned by Worker 1 at fence 1
      When Worker 2 attempts settle_task with a stale fence and an invalid signature is submitted on cancel
      Then RemotePromiseTransport returns Err(PromiseStoreError::FenceMismatch) for the stale fence
      And RemotePromiseTransport returns Err(PromiseStoreError::InvalidSignature) for the invalid signature

  Rule: Worker capability registration enforces TTL expiry, polling, and optional action gating

    Scenario: RegisterWorker, ListWorkerCapabilities, and PollPendingTask manage worker discovery with TTL expiry
      Given a PromiseServer configured with worker_capability_ttl_ms equal to 5000 and an injected Clock
      When Worker 1 registers capability ("charge", "1.0") with signed credentials and a client creates a pending task for ("charge", "1.0")
      Then ListWorkerCapabilities includes Worker 1 and PollPendingTask returns the pending task
      When the simulated Clock advances by 5000 milliseconds
      Then ListWorkerCapabilities no longer includes Worker 1

    Scenario: require_registered_action rejects unserved tasks when enabled and allows them when disabled
      Given a PromiseServer configured with require_registered_action set to true
      When a client calls create_task for ("unknown-action", "1.0") with no registered worker
      Then the server rejects the request with a typed precondition error and stores no promise
      When Worker 1 registers ("unknown-action", "1.0") and the client retries create_task
      Then the server creates the task and returns Created

  Rule: Plain HTTP and JSON routes serve the same authoritative PromiseServer with bounded bodies

    Scenario: REST JSON endpoints create, inspect, lock, settle, and audit a task promise
      Given a PromiseNativeServer exposing the plain HTTP and JSON router
      When a client calls GET /healthz, POST /v1/tasks, GET /v1/promises/{id}, POST /v1/tasks/{id}/lock, POST /v1/tasks/{id}/settle, and GET /v1/audit
      Then GET /healthz returns 200 OK
      And each JSON endpoint performs the authoritative state transition and returns structured JSON responses
      And a request body larger than max_json_body_bytes returns 413 Payload Too Large

  Rule: Native server host supports HTTP/1.1, HTTP/2, and HTTP/3 transports

    Scenario: Shared conformance suite passes on in-process, HTTP/1.1, HTTP/2, and HTTP/3 drivers
      Given the shared promise server conformance scenario suite
      When the suite runs against in-process ConnectRpcHandler, live H1Transport, live H2Transport, and live H3Transport
      Then every driver passes lifecycle, capability, WatchPromise, document, and audit assertions identically

  Rule: Cloudflare Worker and Durable Object host coordinates an authoritative store and worker pool

    Scenario: PromiseCoordinatorDo and PromiseWorkerDo pool execute a durable task end to end
      Given examples/cf-promise configured with PromiseCoordinatorDo and 2 to 4 named PromiseWorkerDo instances
      When a client submits a task request to the Worker edge endpoint and triggers worker execution
      Then PromiseCoordinatorDo persists state in CfDoPromiseStore
      And a PromiseWorkerDo claims and settles the task over StubTransport
      And the client observes the Resolved promise and its audit events
```

## Scope

This feature owns:
- `backends/foundation_promise/Cargo.toml` and `backends/foundation_promise/build.rs`
- `backends/foundation_promise/proto/ewe/promise/v1/promise.proto` and `backends/foundation_promise/src/proto.rs`
- `backends/foundation_promise/src/core/` (`PromiseServer`, `PromiseServerConfig`, worker capability registry, `PromiseRpcService`, `promise_router`, error mapping)
- `backends/foundation_promise/src/http/` (plain HTTP/JSON router and bounded body handlers)
- `backends/foundation_promise/src/client/` (`RemotePromiseTransport`, `RemotePromiseTransportConfig`, `StubTransport` for `worker`)
- `backends/foundation_promise/src/native/` (`PromiseNativeServer` on `ServerApp` for HTTP/1.1, HTTP/2, and HTTP/3)
- `backends/foundation_promise/src/worker/` (`PromiseWorkerHost`, `PromiseCoordinatorDo`, `PromiseWorkerDo`)
- `backends/foundation_promise/examples/cf-promise/` (standalone deployable Cloudflare Workers and DO example with `wrangler.toml`)
- `backends/foundation_promise/tests/promise_server/` (strict `ewe_specs` DSL acceptance suite and multi-transport conformance drivers)
- Root `Cargo.toml` (`[workspace.dependencies]` and `[workspace].exclude`) and `ci/packages.toml` (`[packages.foundation_promise]` and `[groups.examples]`)

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Generated Wire Types | All RPC request, response, and error detail structs come from `promise.proto` via `buffa-build` and `foundation_connectrpc_codegen`. |
| L2 | Single Authoritative Core | ConnectRPC and plain HTTP/JSON endpoints delegate every state transition to one `PromiseServer<S>` with zero duplicated business rules. |
| L3 | Wasm-Safe Core | `src/core/` compiles for `wasm32-unknown-unknown` with zero HTTP, socket, or thread-pool dependencies. |
| L4 | Injected Side Effects | Server timestamps, TTL expiry, and watch timers read from the injected `Ctx` clock, never from `SystemTime::now()`. |
| L5 | Configurable Limits | All TTLs, poll intervals, worker caps, and body byte limits live on `PromiseServerConfig` with builder methods and documented defaults. |
| L6 | Bounded Streaming I/O | Request and response bodies stream or enforce explicit byte caps; no handler buffers an unbounded stream into memory. |
| L7 | Lossless Error Mapping | `RemotePromiseTransport` maps server wire errors back to exact `PromiseStoreError` variants. |
| L8 | No Inline Tests | Every test lives under `backends/foundation_promise/tests/` with zero `#[cfg(test)] mod tests` blocks in `src/`. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | `PromiseServer` verifies every signed request envelope before mutating store or worker registry state. |
| I2 | `DurableTaskClient<RemotePromiseTransport>` and `DurableWorker<RemotePromiseTransport>` require zero changes to `foundation_core` task authoring APIs. |
| I3 | `examples/cf-promise` excludes itself from the root Cargo workspace and builds cleanly for `wasm32-unknown-unknown` with `worker-build`. |
| I4 | `ci/packages.toml` enforces `wasm = "enforce"` and `wasm-deny-warnings = true` on `foundation_promise`. |
| I5 | Every Story 7 acceptance test in `tests/promise_server/` uses `ewe_specs` with zero `#[path]` attributes and strict `given_*`/`when_*`/`then_*` DSL steps. |
