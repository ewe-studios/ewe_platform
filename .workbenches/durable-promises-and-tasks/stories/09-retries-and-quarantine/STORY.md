# Automatic task retries and scope quarantine

## Glossary

| Term | Definition |
| --- | --- |
| Application Programming Interface (API) | A set of Rust traits, structs, and methods that callers use to interact with a subsystem. |
| Basis points (bps) | Hundredths of one percent (`10_000` equals `1.0x` or `100%`), used for deterministic integer math. |
| Continuous Integration (CI) | The automated build, lint, and test pipeline configured in `ci/packages.toml`. |
| Coordinated Universal Time (UTC) | The global time standard used for all millisecond timestamps read from the injected `Clock`. |
| Domain-Specific Language (DSL) | The structured `given_*`, `when_*`, `then_*`, and `and_*` helpers used in acceptance tests. |
| Durable Object (DO) | A stateful Cloudflare Workers actor that runs one authoritative SQLite store and supports `alarm()` wakeups. |
| Hypertext Transfer Protocol (HTTP) | The network transport protocol for plain JSON routes and ConnectRPC calls. |
| JavaScript Object Notation (JSON) | A text data format used by plain HTTP routes, Connect JSON messages, structured error traces, and store columns. |
| Protocol Buffers (Protobuf) | The schema language in `promise.proto` that generates wire message structs and service traits. |
| Quarantine | An adaptive circuit breaker that limits new requests for one failing `(action_name, version, root_scope)` key. |
| Remote Procedure Call (RPC) | A typed network request and response exchange over Connect, gRPC, or gRPC-Web. |
| Retryable error | A failure marked as safe to attempt again after a backoff delay. |
| Structured Query Language (SQL) | The relational database language used separately by `SqlitePromiseStore` and `PostgresPromiseStore`. |
| Terminal failure | A final promise settlement in `RejectedFailed` or `RejectedTimeout` after all retries finish or fail immediately. |
| WebAssembly (Wasm) | A portable compilation target verified in CI and executed by Cloudflare Workers. |

## Product goals

- `../../GOAL.md`

## Context

Stories 1 through 8 delivered durable promises, attached documents, `DurableTaskClient`, `DurableWorker`, child steps, the append-only audit log, the `foundation_promise` server, delayed promises (`start_at`), and recurring schedules.
Currently, any worker error settles a task immediately into `RejectedFailed`.
Transient failures such as upstream rate limits or brief network drops therefore fail entire workflows without automatic recovery.
At the same time, a permanently broken downstream dependency can flood the store with repeated failing requests in one tenant scope.

Story 9 adds three coordinated capabilities across `foundation_errstacks`, `foundation_macros`, `foundation_core`, `foundation_db`, and `foundation_promise`:
- **Part A: First-class retryable errors** add a `retryable: bool` flag (default `false`) to `foundation_errstacks::ErrorTrace<C>`, plus `RetryableError<E>` and `TaskFailure` in `foundation_core`. Unmarked errors stay permanent so the system wastes zero retries on programming bugs.
- **Part B: Task retry policies and deterministic backoff** reuse Story 8's `start_at` claim gating. A retryable failure unlocks the task, increments `attempt`, stores `last_error`, and sets `promise.start_at = Some(now + delay_ms)` using integer basis points (bps) and injected `Ctx` entropy.
- **Part C: Per-`(action_name, version, root_scope)` quarantine** acts as an adaptive circuit breaker with gradual recovery. Only terminal failures increment quarantine counters. One failing scope enters quarantine without affecting other scopes that run the same action.

```mermaid
flowchart LR
    Worker["DurableWorker / Task Handler"] -->|"SettleTaskRequest (retryable)"| Server["PromiseServer (S: PromiseStore)"]
    Server --> Store["Memory / SQLite / PostgreSQL Store"]
    Store -->|"Retryable & attempt < max_attempts"| Retry["Unlock task + set start_at = now + delay_ms"]
    Retry --> Wake["DO alarm() or PromiseSchedulerTask"]
    Store -->|"Terminal failure"| Quarantine["Update (action, version, root_scope) Quarantine"]
    Quarantine -->|"Threshold reached / Probe result"| Alert["QuarantineAlertSink"]
```
*Caption: Retryable failures reschedule tasks through `start_at`, while terminal failures drive per-scope quarantine and alert notifications.*

## Rust runtime

Valtron (`#[valtron_test]`) for native tests and `wasm32` Cloudflare Worker runtime for Worker hosts.

## Owner's outcome

As an application developer, I want retryable errors to back off deterministically through `start_at` while permanent errors fail immediately, and I want failing `(action_name, version, root_scope)` keys to enter adaptive quarantine with gradual probe recovery and alerts.

## Start

`foundation_errstacks` provides `ErrorTrace<C>`, `PlainResultExt`, `ErrorTraceResultExt`, and `StructuredErrorTrace`.
`foundation_macros` provides `#[valtron::durable_task]` to bind `async fn` handlers to `DurableTask`.
`foundation_core` provides `PromiseStore`, `PromiseTransport`, `DurableTaskClient`, `DurableWorker`, and `MemoryPromiseStore` with Story 8 `start_at` claim gating.
`foundation_db` provides separate `SqlitePromiseStore` (`sqlite/store.rs`) and `PostgresPromiseStore` (`postgres/store.rs`) implementations with `0001_setup_tables.sql` schemas.
`foundation_promise` provides `PromiseServer`, `PromiseRpcService`, plain Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON) routes, `RemotePromiseTransport`, `PromiseNativeServer`, and `PromiseServerDo`.

## Behaviours

- B1: `foundation_errstacks::ErrorTrace<C>` stores `retryable: bool` (default `false`), carries it explicitly across `.change_context(...)`, exposes `mark_retryable`, `with_retryable`, and `is_retryable`, adds `mark_retryable` and `with_retryable` only on `ErrorTraceResultExt`, serializes `3` map entries (`serialize_map(Some(3))`), and defaults `StructuredErrorTrace::retryable` via `#[serde(default)]`.
- B2: `foundation_core` defines `RetryableError<E>`, `TaskFailure` (`Retryable(PromisePayload)` / `Permanent(PromisePayload)`) with `TaskFailure::from_error_trace` using a UTF-8 text payload, and `IntoTaskFailure`. `DurableTask` adds defaulted `run_task`, `default_retry_policy`, and `default_quarantine_policy` while keeping `run` for existing manual implementations. `DurableWorker::dispatch_inner` calls `run_task`, passes `retryable` in `SettleTaskRequest` (and its `CanonicalSigningPayload`), and returns `Ok(promise)` cleanly when a retry keeps `promise.status == PromiseStatus::Pending`.
- B3: `BackoffStrategy` (`Fixed` and integer basis-point `Exponential` computing `(delay * multiplier_bps) / 10_000` clamped to `max_delay_ms`) and `RetryPolicy` (`max_attempts`, `backoff`, `jitter_bps` bounded by `PromiseConfig::max_retry_attempts`) compute deterministic retry delays using `ctx.rng()` with zero floating-point drift and zero global randomness.
- B4: `Task` records `attempt`, `max_attempts`, `retry_policy`, and `last_error`, and `Promise` records `quarantine_policy`, in memory and in-place in `0001_setup_tables.sql` for SQLite and PostgreSQL. Lease expiry (`expire_lease`) does not increment `attempt`.
- B5: When `settle_task` receives `TaskStatus::Failed` with `retryable == true`, `attempt < max_attempts`, and `now + delay_ms < promise.deadline`, the store keeps the promise `Pending`, atomically unlocks the task (`fence += 1`, `attempt += 1`, `last_error = result`), sets `promise.start_at = Some(now + delay_ms)`, and emits `AuditEventType::RetryScheduled`. `PromiseServerDo::should_sync_alarm` includes `SettleTask` so Cloudflare Durable Object alarms wake for scheduled retries. Otherwise the store settles the promise permanently into `RejectedFailed`.
- B6: `QuarantinePolicy` (`failure_threshold >= 1`, `probe_every_n >= 1`, `recovery_successes >= 1`, `window_ms` non-zero when set) is configurable on `#[valtron::durable_task]` (`max_attempts`, `backoff_ms`, `quarantine_after`, `quarantine_probe_every`, `quarantine_recovery_successes`), `Create*` builders, `Promise::quarantine_policy`, and `PromiseConfig::default_quarantine_policy` (default `None`). All low-level terminal transition helpers (`settle_task`, `settle_promise`, `expire_deadline`, and `cancel` for probe release) invoke quarantine release hooks while intra-task retries leave quarantine counters unchanged.
- B7: Quarantined keys gate new `create_promise` and `create_task` calls with proportional probing (`effective_every = max(1, ceil(probe_every_n * quarantine_level / recovery_successes))`), return `Existing` for idempotent replays, reject non-probe requests with `PromiseStoreError::Quarantined`, decrement `quarantine_level` on probe `Resolved`, relapse to `recovery_successes` on probe terminal failure, and emit audit events plus `QuarantineAlertSink` alerts.
- B8: `get_quarantine`, `list_quarantines`, and signed `clear_quarantine` (emitting `QuarantineAlert::Cleared` only, with no promise-scoped audit row) run across `PromiseStore`, `PromiseTransport`, `DurableTaskClient`, `PromiseServer`, ConnectRPC (`promise.proto`), and HTTP/JSON (`/v1/quarantines`). `SqlitePromiseStore` and `PostgresPromiseStore` stay strictly separate with zero Structured Query Language (SQL) in `shared/`.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | 01-retries-and-quarantine | after-feature | Unit tests in `foundation_errstacks` and `foundation_macros`, strict spec-by-example acceptance tests in `foundation_core`, `define_driver_suite!` SQLite and PostgreSQL tests in `foundation_db`, and ConnectRPC/HTTP/JSON plus alert sink tests in `foundation_promise` pass. |
| 02 | 02-story-verification | after-story | Full verification passes on macOS, Kiri Linux, and WebAssembly (Wasm) Continuous Integration (CI) targets. |

## Authority and boundaries

This story owns:
- Retryability flag, methods, `ErrorTraceResultExt` helpers, and structured output updates in `backends/foundation_errstacks/src/`
- Macro attributes (`max_attempts`, `backoff_ms`, `quarantine_after`, `quarantine_probe_every`, `quarantine_recovery_successes`) plus `IntoTaskFailure` return adaptation in `backends/foundation_macros/src/durable_task.rs`
- `RetryableError`, `TaskFailure`, `BackoffStrategy`, `RetryPolicy`, `QuarantinePolicy`, `QuarantineRecord`, `QuarantineAlert`, `QuarantineAlertSink`, `PromiseStoreError::Quarantined`, `AuditEventType` retry/quarantine variants, `Task` fields, `SettleTaskRequest::retryable`, `PromiseStore`, `PromiseTransport`, `MemoryPromiseStore`, `DurableTaskClient`, and `DurableWorker` updates in `backends/foundation_core/src/durable/promises/shared/`
- In-place `0001_setup_tables.sql` updates (`durable_tasks` retry columns and `durable_quarantines` table) and separate `SqlitePromiseStore` (`sqlite/store.rs`) and `PostgresPromiseStore` (`postgres/store.rs`) implementations in `backends/foundation_db/src/stores/durable_promises/`
- Protocol Buffers (Protobuf) additions in `backends/foundation_promise/proto/ewe/promise/v1/promise.proto`, `PromiseServer`, `PromiseRpcService`, plain HTTP/JSON `/v1/quarantines` routes, `RemotePromiseTransport`, and `QuarantineAlertSink` wiring in `backends/foundation_promise/`
- Acceptance and driver tests across `foundation_errstacks`, `foundation_macros`, `foundation_core`, `foundation_db`, and `foundation_promise`

Dead-letter queue dashboards, external pager webhook clients, and cross-cluster quarantine replication remain outside this story.
