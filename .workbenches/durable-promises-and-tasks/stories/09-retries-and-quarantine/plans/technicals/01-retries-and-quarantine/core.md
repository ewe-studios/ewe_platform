# Plan for Automatic task retries and scope quarantine

Feature: [01-retries-and-quarantine.md](../../../features/01-retries-and-quarantine.md).
Data model plan: [01-retries-and-quarantine.md](../../data-models/01-retries-and-quarantine.md).
Database plan: [01-retries-and-quarantine.md](../../db/01-retries-and-quarantine.md).

## Scope

This plan covers Story 9 (`09-retries-and-quarantine`), Feature 01 (`01-retries-and-quarantine`).

Affected crates:
- `backends/foundation_errstacks`: `retryable` flag on `ErrorTrace<C>`, `ErrorTraceResultExt` helpers, `StructuredErrorTrace`, and `serde` output.
- `backends/foundation_macros`: retry and quarantine attributes on `#[valtron::durable_task]` plus `IntoTaskFailure` handler adaptation.
- `backends/foundation_core`: `RetryableError`, `TaskFailure`, `IntoTaskFailure`, `BackoffStrategy`, `RetryPolicy`, `QuarantinePolicy`, `QuarantineRecord`, `QuarantineAlert`, `QuarantineAlertSink`, `NoopQuarantineAlertSink`, `PromiseStore`, `PromiseTransport`, `MemoryPromiseStore`, `DurableTaskClient`, and `DurableWorker`.
- `backends/foundation_db`: in-place `0001_setup_tables.sql` updates and separate `SqlitePromiseStore` and `PostgresPromiseStore` implementations.
- `backends/foundation_promise` (consolidated into `foundation_durables`): `promise.proto`, `PromiseServer`, `PromiseRpcService`, plain Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON) `/v1/quarantines` routes, `RemotePromiseTransport`, and Durable Object alarm sync on `SettleTask`.

## Outcomes

- `ErrorTrace<C>` carries `retryable: bool` (default `false`) preserved across `change_context` and `to_structured`.
- Retryable task failures reschedule via `promise.start_at` using deterministic integer backoff and injected `Ctx` entropy; permanent failures, exhausted attempts, and deadline overflows settle permanently into `RejectedFailed`.
- Per-`(action_name, version, root_scope)` quarantine isolates failing scopes, enforces 1-in-N proportional probing, relapses on probe failure, recovers gradually on probe success, and clears `probe_in_flight` on cancellation.
- Macro attributes, ConnectRPC, HTTP/JSON, SQLite, and PostgreSQL enforce identical retry and quarantine behavior.

## Models and database

- Data model plan: [01-retries-and-quarantine.md](../../data-models/01-retries-and-quarantine.md).
- Database plan: [01-retries-and-quarantine.md](../../db/01-retries-and-quarantine.md).

## Agreed technical direction and governing rules

| Outcome | Decision and governing rule | Responsibility and dependency | Prohibited choice and reason | Evidence |
| --- | --- | --- | --- | --- |
| Retryable error flag | Add `retryable: bool` to `ErrorTrace<C>` and helpers only on `ErrorTraceResultExt<T, C>` (not `PlainResultExt`). | `foundation_errstacks` | Adding to `PlainResultExt` causes method ambiguity. | Story 09 settled design |
| Deterministic backoff | Use `u128` basis points (`10_000 = 1.0x`) and `ctx.rng()` for jitter. | `foundation_core` | No floating-point math or `thread_rng()`. | Project Rule 11 |
| Reuse `start_at` backoff | Schedule retries by setting `promise.start_at = Some(next_attempt_at)` and syncing DO alarms on `SettleTask`. | `foundation_core`, `foundation_db`, `foundation_promise` | Avoid parallel retry timer infrastructure. | Story 09 settled design |
| Proportional probe math | `effective_every = (probe_every_n * quarantine_level).div_ceil(recovery_successes.max(1)).max(1)`. | All `PromiseStore` backends | Avoid floating-point division in probe gating. | Story 09 settled design |
| Quarantine release hooks | Call quarantine update hooks in every low-level terminal transition (`settle_task`, `settle_promise`, `expire_deadline`, `cancel` including cascading descendants). | All `PromiseStore` backends | Missing cancel cascade stalls `probe_in_flight`. | Story 09 settled design |

## Design

### 1. `foundation_errstacks` updates

- `backends/foundation_errstacks/src/error_trace.rs`:
  - Add `retryable: bool` (default `false` in `ErrorTrace::new`), copied in `ErrorTrace::change_context`.
  - Add `mark_retryable(mut self) -> Self`, `with_retryable(mut self, retryable: bool) -> Self`, `is_retryable(&self) -> bool`.
  - Add `#[cfg_attr(feature = "serde", serde(default))] pub retryable: bool` to `StructuredErrorTrace` (`to_structured` feature), set it in `to_structured(&self)`, and update `ErrorTrace::serialize` (`serde` feature) to `serialize_map(Some(3))` with `"retryable"`.
- `backends/foundation_errstacks/src/result_ext.rs`:
  - Add `mark_retryable` and `with_retryable` ONLY on `ErrorTraceResultExt<T, C>`.

### 2. `foundation_core` and `foundation_macros` updates

- `IntoTaskFailure` implemented for `PromisePayload` (wrapping as `Permanent`), `TaskFailure`, `RetryableError<PromisePayload>`, and `ErrorTrace<C>`.
- `DurableTask` adds defaulted `run_task`, `default_retry_policy() -> Option<RetryPolicy>`, and `default_quarantine_policy() -> Option<QuarantinePolicy>`.
- `DurableWorker::dispatch_inner` calls `task.run_task(ctx, payload).await`, sends `SettleTaskRequest { status: TaskStatus::Failed, retryable: failure.is_retryable(), result: Some(failure.into_payload()), .. }`, and handles `PromiseStatus::Pending` cleanly when a retry is scheduled.
- `#[valtron::durable_task]` (`backends/foundation_macros/src/durable_task.rs`):
  - Accepts `Result<PromisePayload, E>` where `E: IntoTaskFailure`.
  - Supports attributes `max_attempts`, `backoff_ms`, `quarantine_after`, `quarantine_probe_every`, and `quarantine_recovery_successes`.
- Configuration precedence for `QuarantinePolicy`: per-request `quarantine_policy` (or `DurableTask::default_quarantine_policy()`) overrides `PromiseConfig::default_quarantine_policy`.
- `QuarantineAlertSink` trait (`fn on_alert(&self, alert: QuarantineAlert)`) and `NoopQuarantineAlertSink`; stores and `PromiseServer` accept `.with_quarantine_alert_sink(Arc<dyn QuarantineAlertSink>)`.
- Add `get_quarantine`, `list_quarantines`, and `clear_quarantine` to `PromiseStore`, `PromiseTransport`, `LocalStoreTransport`, `RemotePromiseTransport`, `DurableTaskClient`, and `PromiseServer`.

### 3. Protocol Buffers (Protobuf), ConnectRPC, and HTTP/JSON

`proto/ewe/promise/v1/promise.proto`:
- Add `BackoffStrategy`, `RetryPolicy`, `QuarantinePolicy`, `QuarantineStatus`, and `QuarantineRecord` messages.
- Extend `Task` with `attempt`, `max_attempts`, `retry_policy`, `last_error`.
- Extend `CreatePromiseRequest` with `optional QuarantinePolicy quarantine_policy`.
- Extend `CreateTaskRequest`, `CreateScheduleRequest`, and `Schedule` with `optional RetryPolicy retry_policy` and `optional QuarantinePolicy quarantine_policy`.
- Extend `SettleTaskRequest` with `bool retryable`.
- Extend `PromiseErrorDetail` with optional quarantine fields (`action_name`, `version`, `scope_key`, `quarantine_level`, `requests_rejected`).
- Add unary RPCs: `GetQuarantine` (`NO_SIDE_EFFECTS`), `ListQuarantines` (`NO_SIDE_EFFECTS`), `ClearQuarantine`.

Plain HTTP/JSON routes (`backends/foundation_promise/src/http/mod.rs`):
- `GET /v1/quarantines` (`status`, `action_name`, `scope_key`, `limit`)
- `GET /v1/quarantines/:action_name/:version/:scope_key`
- `POST /v1/quarantines/clear`

## Code layout

- `backends/foundation_errstacks/src/{error_trace.rs, result_ext.rs}` and `backends/foundation_errstacks/tests/`
- `backends/foundation_macros/src/durable_task.rs` and `backends/foundation_macros/tests/`
- `backends/foundation_core/src/durable/promises/shared/{types.rs, error.rs, store.rs, client.rs, worker.rs, memory.rs}` and `backends/foundation_core/tests/promises/`
- `backends/foundation_db/src/stores/durable_promises/{sqlite/..., postgres/...}` and `backends/foundation_db/tests/sql_promise_store_tests.rs`
- `backends/foundation_promise/{proto/ewe/promise/v1/promise.proto, src/core/, src/http/mod.rs, src/worker/mod.rs, src/client/mod.rs}` and `backends/foundation_promise/tests/promise_server/`

## Implementation steps

1. Implement `retryable` flag and structured output in `foundation_errstacks` with unit tests.
2. Implement `RetryableError`, `TaskFailure`, `IntoTaskFailure`, `BackoffStrategy`, `RetryPolicy`, `QuarantinePolicy`, `QuarantineRecord`, `QuarantineAlertSink`, and `MemoryPromiseStore` logic in `foundation_core`.
3. Update `#[valtron::durable_task]` macro in `foundation_macros`.
4. Update SQLite and PostgreSQL schemas and stores separately in `foundation_db`.
5. Update `promise.proto`, ConnectRPC, HTTP/JSON, `RemotePromiseTransport`, and DO alarm sync in `foundation_promise`.
6. Run unit, acceptance, `define_driver_suite!`, and WebAssembly verification suites.

## Executable specification

```text
acceptance-source: backends/foundation_core/tests/promises/acceptance/retries_and_quarantine.rs
acceptance-package: foundation_core
acceptance-target: promises
```

## Tests and evidence

- `cargo test -p foundation_errstacks`
- `cargo test -p foundation_macros`
- `cargo test -p foundation_core --test promises`
- `cargo test -p foundation_db --test sql_promise_store_tests`
- `cargo test -p foundation_promise --test promise_server`

## Risks and rollback

- Risk: A cancelled probe leaving `probe_in_flight = true` would deadlock recovery. Mitigation: clear `probe_in_flight` on all terminal transitions including cascading cancels.
- Rollback: additive schema columns and default `max_attempts = 1` / `default_quarantine_policy = None` allow safe rollback.

## Owner approval

- Status: Approved (migrated from Story 09 approved specification).
