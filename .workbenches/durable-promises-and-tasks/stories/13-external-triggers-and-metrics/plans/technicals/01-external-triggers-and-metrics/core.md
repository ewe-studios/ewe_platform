# Plan for External-trigger promises and operational failure metrics

Feature: [01-external-triggers-and-metrics.md](../../../features/01-external-triggers-and-metrics.md).
Data model plan: [01-external-triggers-and-metrics.md](../../data-models/01-external-triggers-and-metrics.md).
Database plan: [01-external-triggers-and-metrics.md](../../db/01-external-triggers-and-metrics.md).

## Scope

This plan covers Story 13 (`13-external-triggers-and-metrics`), Feature 01 (`01-external-triggers-and-metrics`).

Affected crates:
- `backends/foundation_compact`: `CalendarDate::utc_day_bounds_ms`.
- `backends/foundation_core`: trigger gate fields/errors/audit, `TriggerPromiseRequest`/`TriggerOutcome`, `MetricsTimeFilter`, `OperationalMetrics`, `DeadLetterQuery`/`DeadLetterPage`, `PromiseStore`/`PromiseTransport`/`DurableTaskClient`/`TaskContext` updates, and `MemoryPromiseStore`.
- `backends/foundation_db`: in-place `0001_setup_tables.sql` updates, `shared/helpers.rs`, separate `SqlitePromiseStore` and `PostgresPromiseStore` implementations.
- `backends/foundation_durables`: `promise.proto`, `core/codec.rs`, `core/server.rs`, `core/rpc.rs`, `core/trigger_inbox.rs`, `http/mod.rs`, `client/mod.rs`, `native/mod.rs`, and `worker/mod.rs`.

## Outcomes

- Gated tasks block polling and locking (`AwaitingTrigger`) until signed `trigger_promise` arrives or fallback `start_at` elapses.
- `TriggerStreamReader` consumes signed `TriggerStreamMessage` chunks from any `DurableStreamVfs` using Valtron `TaskIterator` + `ResumeSignal` + `share_readiness` with zero-race wakeup and zero busy-spinning.
- Operational metrics and cursor-paginated dead-letter listings operate identically across memory, SQLite, PostgreSQL, ConnectRPC, and HTTP/JSON.

## Models and database

- Data model plan: [01-external-triggers-and-metrics.md](../../data-models/01-external-triggers-and-metrics.md).
- Database plan: [01-external-triggers-and-metrics.md](../../db/01-external-triggers-and-metrics.md).

## Agreed technical direction and governing rules

| Outcome | Decision and governing rule | Responsibility and dependency | Prohibited choice and reason | Evidence |
| --- | --- | --- | --- | --- |
| No `jiff` in `foundation_core` | Place `CalendarDate::utc_day_bounds_ms` in `foundation_compact::cron::calendar`. | `foundation_compact` consumed by `foundation_core` | Avoid pulling `jiff` directly into `foundation_core`. | Story 13 settled design |
| Zero-race inbox parking | Register `notifier.register(move || signal.set(true))` BEFORE re-checking `stream.read` / `stream.head`, then return `TaskStatus::Depends(share_readiness(signal))`. | `foundation_durables::promises::core::trigger_inbox` | Checking before registering risks lost wakeups; `TaskStatus::Wait` loops spin. | Story 13 settled design |
| Path-target binding on HTTP | Verify `POST /v1/promises/:id/trigger` matches `ById(path_id)` and `by-name/:unique_name/trigger` matches `ByName(path_unique_name)` case-insensitively (`400` on mismatch). | `foundation_durables/src/promises/http/mod.rs` | Mismatched path vs signed body causes confusing routing bugs. | Story 13 settled design |
| Immediate execute guard | Reject `awaiting_trigger == true` on `.execute()` (`ClientError::InvalidConfig` / `WorkerError::InvalidConfig`); allow only `.schedule()`. | `foundation_core` builders | Immediate execution cannot wait on an external trigger. | Story 13 settled design |

## Design

```mermaid
sequenceDiagram
    participant Caller as External Caller / TriggerStreamReader
    participant Server as PromiseServer
    participant Store as PromiseStore
    participant Worker as DurableWorker

    Caller->>Server: trigger_promise(SignedRequest<TriggerPromiseRequest>)
    Server->>Store: trigger_promise(req)
    Store-->>Server: TriggerOutcome::Triggered(promise)
    Server->>Worker: WorkerNotifier::notify_task_ready (when claimable now)
    Worker->>Server: lock_task(promise_id)
    Server-->>Worker: Promise (with trigger_payload and triggered_at)
    Worker->>Worker: TaskContext::trigger_payload() -> Some(&payload)
```

### 1. Core Builders, Client, and Worker (`foundation_core`)

- Add `.await_external_trigger()` to `ExecutionBuilder`, `RemoteScheduleBuilder`, `ChildExecutionBuilder`, `ChildTaskBuilder`, and `ChildScheduleBuilder`.
- Add `trigger_promise`, `trigger_by_id`, `trigger_by_name`, `get_operational_metrics`, and `list_dead_letters` on `DurableTaskClient`.
- Add `with_trigger_info`, `trigger_payload()`, and `triggered_at()` on `TaskContext`, populated in `DurableWorker` from the locked `Promise`.

### 2. Durable Trigger Stream Inbox Reader (`foundation_durables/src/promises/core/trigger_inbox.rs`)

- `TriggerStreamReader<S: PromiseStore + 'static>` wraps `DurableStream`, `StreamName`, `ReadFrom`, `Arc<PromiseServer<S>>`, `TriggerInboxConfig`, and `Arc<AtomicBool>` stop flag + `stop()` handle waking the parked `ResumeSignal`.
- Implements Valtron `TaskIterator<Ready = TriggerInboxBatchReport, Pending = ()>` via `#[task] async fn` or pinned-future `from_future` (never `.await` inside synchronous `next_status`).
- Reads bounded pages (`ReadLimit::new(Some(max_batch_bytes), Some(max_batch_chunks))`), parses JSON `TriggerStreamMessage`, calls `server.trigger_promise(msg.request).await`, counts `triggered` / `already_triggered` / `rejected`, advances offset to `page.cursor.next`, returns `None` when closed, parks via `TaskStatus::Depends(share_readiness(signal))` when `NotifierRef` exists, or `TaskStatus::Delayed(fallback_poll_interval)` when no `NotifierRef` exists.

### 3. Protocol Buffers, ConnectRPC, HTTP/JSON, and Worker Host (`foundation_durables`)

`proto/ewe/promise/v1/promise.proto` (verified tag numbers):
- `AuditEventType`: `AUDIT_EVENT_TYPE_PROMISE_TRIGGERED = 15`.
- `PromiseErrorKind`: `AWAITING_TRIGGER = 43`, `INVALID_QUERY = 44`, `NOT_AWAITING_TRIGGER = 45`.
- `Promise`: `bool awaiting_trigger = 23`, `PromisePayload trigger_payload = 24`, `optional uint64 triggered_at = 25`.
- `PromiseHandle`: `bool awaiting_trigger = 15`.
- `CreatePromiseRequest`: `bool awaiting_trigger = 16`; `CreateTaskRequest`: `bool awaiting_trigger = 17`.
- Messages: `TriggerPromiseRequest`, `TriggerPromiseResponse`, `MetricsDateRange`, `MetricsTimeFilter`, `GetOperationalMetricsRequest`, `ActionFailureCount`, `OperationalMetrics`, `GetOperationalMetricsResponse`, `ListDeadLettersRequest`, `ListDeadLettersResponse`.
- RPCs: `TriggerPromise`, `GetOperationalMetrics` (`NO_SIDE_EFFECTS`), `ListDeadLetters` (`NO_SIDE_EFFECTS`).

Codec and HTTP/JSON (`codec.rs`, `http/mod.rs`, `native/mod.rs`, `worker/mod.rs`):
- Codec maps `AwaitingTrigger { start_at }` <-> `Code::FailedPrecondition` + `not_ready_start_at` (tag 6); `NotAwaitingTrigger` <-> `Code::FailedPrecondition`; `InvalidQuery` <-> `Code::InvalidArgument`.
- HTTP routes: `POST /v1/promises/:id/trigger`, `POST /v1/promises/by-name/:unique_name/trigger`, `GET /v1/metrics/operations`, `GET /v1/dead-letters`.
  - Query params: `date`, `start_ms`, `end_ms`, `action_name`, `root_scope`, `ancestry_group_id`, plus `include_failed` (`true`), `include_timeout` (`true`), `include_cancelled` (`false`), `limit`, `cursor` on `dead-letters`. Reject mixing `date` with `start_ms`/`end_ms` or supplying only one of `start_ms`/`end_ms` with `400 invalid_request`.
  - Error mapping: `AwaitingTrigger` -> `412` (`"awaiting_trigger"`, `{"start_at": ...}`), `NotAwaitingTrigger` -> `412` (`"not_awaiting_trigger"`, `null`), `InvalidQuery` -> `400` (`"invalid_query"`, `null`).
- Register new procedures in `PROMISE_PROCEDURES` and add `TRIGGER_PROMISE` + `/v1/promises/.../trigger` to `PromiseServerDo::should_sync_alarm`.

## Code layout

- `backends/foundation_compact/src/cron/calendar.rs` and `tests/`
- `backends/foundation_core/src/durable/promises/shared/{error.rs, types.rs, store.rs, client.rs, worker.rs, memory.rs}` and `tests/`
- `backends/foundation_db/src/stores/durable_promises/{shared/helpers.rs, sqlite/..., postgres/...}` and `tests/`
- `backends/foundation_durables/{proto/ewe/promise/v1/promise.proto, src/promises/core/{codec.rs, server.rs, rpc.rs, trigger_inbox.rs}, src/promises/http/mod.rs, src/promises/client/mod.rs, src/promises/native/mod.rs, src/promises/worker/mod.rs}` and `tests/`

## Implementation steps

1. Add `CalendarDate::utc_day_bounds_ms` in `foundation_compact` with unit tests.
2. Add trigger gate, operational metrics, and dead-letter types, traits, builders, `TaskContext` helpers, and `MemoryPromiseStore` in `foundation_core` with tests.
3. Update SQLite and PostgreSQL `0001_setup_tables.sql` files, `shared/helpers.rs`, `sqlite/store.rs`, and `postgres/store.rs` in `foundation_db` with driver tests.
4. Update `promise.proto`, regenerate bindings, update codec, server, RPC, HTTP/JSON, client, DO host, and implement `core/trigger_inbox.rs` in `foundation_durables` with end-to-end tests.
5. Run `cargo test`, `cargo clippy --all-targets -- -D warnings`, and `wasm32-unknown-unknown` builds across all four crates.

## Executable specification

```text
acceptance-source: backends/foundation_durables/tests/promise_server/main.rs
acceptance-package: foundation_durables
acceptance-target: promise_server
```

## Tests and evidence

- `cargo test -p foundation_compact --features cron`
- `cargo test -p foundation_core --test promises`
- `cargo test -p foundation_db --test sql_promise_store_tests`
- `cargo test -p foundation_durables --test promise_server`

## Risks and rollback

- Risk: Mixing `date` and `start_ms`/`end_ms` query parameters could silently ignore one filter. Mitigation: explicitly reject conflicting combinations with `400`.
- Rollback: additive columns, RPCs, and HTTP routes allow safe rollback.

## Owner approval

- Status: Approved (migrated from Story 13 approved specification).
