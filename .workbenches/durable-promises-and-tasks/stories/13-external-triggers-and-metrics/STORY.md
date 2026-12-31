# External-trigger promises and operational failure metrics

## Glossary

| Term | Definition |
| --- | --- |
| Application Programming Interface (API) | A set of Rust traits, structs, and methods that callers use to interact with a subsystem. |
| Continuous Integration (CI) | The automated build, lint, and test pipeline configured in `ci/packages.toml`. |
| Coordinated Universal Time (UTC) | The global time standard used for all unix millisecond timestamps and calendar day boundaries. |
| Dead-Letter Queue (DLQ) | A queryable view of terminal failed, timed-out, or cancelled promises for operator inspection and replay. |
| Durable Object (DO) | A stateful single-threaded Cloudflare Workers runtime object backed by embedded SQLite storage. |
| Hypertext Transfer Protocol (HTTP) | The wire transport protocol for ConnectRPC and plain JSON routes. |
| International Organization for Standardization (ISO) | The standards body that defines the `YYYY-MM-DD` calendar date format (ISO-8601). |
| JavaScript Object Notation (JSON) | A text data format used by plain HTTP routes, Connect JSON messages, trigger streams, and store columns. |
| Protocol Buffers (Protobuf) | The schema language in `promise.proto` that generates wire message structs and service traits. |
| Remote Procedure Call (RPC) | A typed network request and response exchange over Connect, gRPC, or gRPC-Web. |
| Structured Query Language (SQL) | The relational database language used separately by `SqlitePromiseStore` and `PostgresPromiseStore`. |
| Trigger gate | A boolean flag (`awaiting_trigger`) on a pending promise that holds execution until an external trigger arrives or a fallback `start_at` elapses. |
| Trigger inbox | A durable stream (`DurableStreamVfs`) whose JSON messages deliver signed trigger requests to waiting promises. |
| Virtual File System (VFS) | The pluggable durable stream storage trait (`DurableStreamVfs`) implemented by `MemoryVfs`, `SqlVfs`, and `R2Vfs`. |
| WebAssembly (Wasm) | A portable compilation target (`wasm32-unknown-unknown`) verified in CI and run by browsers and Cloudflare Workers. |

## Product goals

- `../../GOAL.md`

## Context

Stories 1 through 12 built durable promises, tasks, retries, quarantines, ancestry groups, cron schedules, and holiday calendars.
Today, a task starts immediately or waits only for a fixed `start_at` wall-clock timestamp.
Workflows cannot park a task until an external webhook, human approval, or durable stream event arrives.
Operators also lack a single query to inspect Dead-Letter Queue (DLQ) failures or count promise states by action and time window.

Story 13 adds two capabilities across `foundation_core`, `foundation_db`, and `foundation_durables`.
First, Part A adds a native trigger gate (`awaiting_trigger`) on promises and tasks, a signed `trigger_promise` operation, and a durable trigger stream inbox reader.
Any other promise or workflow can await an externally-triggered promise as its root dependency, providing fan-out with zero extra graph state.
Second, Part B adds operational metrics (`get_operational_metrics`) and paginated dead-letter listing (`list_dead_letters`) with Coordinated Universal Time (UTC) date and range filters.

```mermaid
flowchart LR
    Webhook["External caller or webhook"] -->|"Signed TriggerPromiseRequest"| Server["PromiseServer (foundation_durables)"]
    Stream["DurableStreamVfs inbox"] -->|"TriggerStreamReader (Valtron TaskIterator)"| Server
    Server -->|"Flips awaiting_trigger & wakes worker"| Store["PromiseStore (Memory / SQLite / Postgres)"]
    Operator["Operator client or HTTP/JSON"] -->|"Metrics & Dead-Letter queries"| Server
    Server -->|"Bounded aggregation & cursor page"| Store
```
*Caption: External callers and the durable trigger stream reader unblock gated promises through `PromiseServer`, while operators query metrics and dead letters from the same store.*

## Rust runtime

Valtron (`#[valtron_test]`) runs native tests and drives `TriggerStreamReader` through `TaskIterator` with zero busy-spinning.
The `wasm32-unknown-unknown` target verifies pure-Rust WebAssembly (Wasm) compilation with zero global clock reads.

## Owner's outcome

As an application developer and platform operator, I want promises to wait for signed external triggers with optional fallback start times and durable stream delivery, and I want to query operational counts and dead-letter failures by date, range, action, scope, or ancestry group across every storage backend.

## Start

`foundation_core` provides `Promise`, `PromiseHandle`, `CreatePromiseRequest`, `CreateTaskRequest`, `PromiseConfig`, `PromiseStore`, `PromiseTransport`, `DurableTaskClient`, `TaskContext`, `MemoryPromiseStore`, and `DurableStreamVfs`.
`foundation_db` provides separate `SqlitePromiseStore` and `PostgresPromiseStore` backends with in-place `0001_setup_tables.sql` schemas and zero Structured Query Language (SQL) in `shared/helpers.rs`.
`foundation_durables` provides `promise.proto`, `core/codec.rs`, `core/server.rs`, `core/rpc.rs`, `http/mod.rs`, `client/mod.rs`, `native/mod.rs`, and `worker/mod.rs`.

## Behaviours

- B1: `Promise`, `PromiseHandle`, `CreatePromiseRequest`, and `CreateTaskRequest` add `#[serde(default)] pub awaiting_trigger: bool`.
  `Promise` also adds `pub trigger_payload: Option<PromisePayload>` and `pub triggered_at: Option<u64>`.
  `awaiting_trigger` enters `CanonicalSigningPayload` and idempotency conflict checks (`PromiseStoreError::ParameterConflict`).
- B2: `poll_pending_task` and `lock_task` enforce the trigger gate cleanly.
  A task with `awaiting_trigger = true` and `start_at = None` stays parked until `trigger_promise` runs or `deadline` expires.
  A task with `awaiting_trigger = true` and `start_at = Some(ts)` becomes claimable when triggered or once `now >= ts`.
  When `lock_task` claims a fallback-ready task (`start_at <= Some(now)`), it clears `awaiting_trigger = false` and leaves `triggered_at = None`.
- B3: Signed `trigger_promise` works across `PromiseStore`, `PromiseTransport`, `DurableTaskClient`, `PromiseServer`, ConnectRPC, and plain Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON) routes.
  It accepts `TriggerTarget::ById(PromiseId)` or `TriggerTarget::ByName(String)`, records `AuditEventType::PromiseTriggered`, and wakes matching workers via `WorkerNotifier` and Cloudflare Durable Object (DO) alarm sync.
  `trigger_promise` rejects promises whose linked task is `Locked` or `Blocked`, and returns `PromiseStoreError::NotAwaitingTrigger` when `!awaiting_trigger && triggered_at.is_none()`.
  Duplicate triggers with matching `trigger_payload` return `TriggerOutcome::AlreadyTriggered`; differing payloads return `PromiseStoreError::ParameterConflict`.
  `PromiseServer::trigger_promise` calls `WorkerNotifier::notify_task_ready` only when `task.status` is `Pending` or `Unlocked`.
  Plain HTTP trigger routes verify that `req.payload.target` matches the path parameter.
- B4: `TaskContext` exposes `trigger_payload(&self) -> Option<&PromisePayload>` and `triggered_at(&self) -> Option<u64>`.
  `ExecutionBuilder`, `RemoteScheduleBuilder`, `ChildExecutionBuilder`, `ChildTaskBuilder`, and `ChildScheduleBuilder` expose `.await_external_trigger()`.
  Calling immediate `.execute()` on `ExecutionBuilder`, `ChildExecutionBuilder`, or `ChildTaskBuilder` with `awaiting_trigger = true` returns a configuration error.
- B5: `TriggerStreamReader` in `foundation_durables::promises` consumes `TriggerStreamMessage` entries in bounded batches from any `DurableStreamVfs` (`MemoryVfs`, `SqlVfs`, `R2Vfs`).
  It drives async `read` and `trigger_promise` through a Valtron `#[task] async fn` or pinned-future `TaskIterator`, and never calls `.await` inside sync `next_status`.
  It uses `ResumeSignal::new(false)`, `signal.set(true)`, and `share_readiness(signal)` so both `multi` and single-threaded WebAssembly (Wasm) compile cleanly.
  It registers the `Notifier` callback before checking `stream.read` or `stream.head` before returning `TaskStatus::Depends` to eliminate lost wakeups.
  It exposes a `stop()` handle that sets `stop_flag` and calls `signal.set(true)` to wake a parked reader.
- B6: `get_operational_metrics` and `list_dead_letters` work across `PromiseStore`, `PromiseTransport`, `DurableTaskClient`, `PromiseServer`, ConnectRPC, and plain HTTP/JSON routes.
  `CalendarDate::utc_day_bounds_ms` in `foundation_compact` resolves single-day Coordinated Universal Time (UTC) bounds without adding `jiff` to `foundation_core`.
  Both operations support `MetricsTimeFilter::{All, Date(CalendarDate), DateRange { start_ms, end_ms }}` plus optional `action_name`, `root_scope`, and `ancestry_group_id` filters.
  Plain HTTP query parsing validates `date`, `start_ms`, `end_ms`, `action_name`, `root_scope`, `ancestry_group_id`, `include_failed`, `include_timeout`, `include_cancelled`, `limit`, and `cursor`, and rejects conflicting `date` plus `start_ms`/`end_ms` with HTTP 400.
  `list_dead_letters` filters `settled_at IS NOT NULL`, uses Uniform Resource Locator (URL) safe cursor `"{settled_at}_{promise_id}"`, and returns deterministic `(settled_at DESC, id DESC)` pages (with `NULLS LAST` in PostgreSQL) bounded by `PromiseConfig::max_list_limit`.
- B7: SQLite and PostgreSQL `0001_setup_tables.sql` schemas add the trigger columns and operational indexes in place.
  `sqlite/store.rs` and `postgres/store.rs` remain separate with zero SQL in `shared/helpers.rs`.
- B8: Strict integration and acceptance tests live under `tests/` across `foundation_core`, `foundation_db`, and `foundation_durables` with zero inline `#[cfg(test)]` modules.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | 01-external-triggers-and-metrics | after-feature | Unit, driver, and strict acceptance tests pass across `foundation_core`, `foundation_db`, and `foundation_durables`. |
| 02 | 02-story-verification | after-story | Full verification passes on macOS, Kiri Linux, and WebAssembly (Wasm) Continuous Integration (CI) targets. |

## Authority and boundaries

This story owns:
- `CalendarDate::utc_day_bounds_ms` in `backends/foundation_compact/src/cron/calendar.rs`
- Trigger gate fields, trigger request/outcome types, operational metrics types, dead-letter query/page types, builders, `TaskContext` accessors, and `MemoryPromiseStore` behavior in `backends/foundation_core/src/durable/promises/shared/`
- In-place `0001_setup_tables.sql` schema updates, pure helpers in `shared/helpers.rs`, and separate SQLite and PostgreSQL store logic in `backends/foundation_db/src/stores/durable_promises/`
- Protocol Buffers (Protobuf) schema, codec, `PromiseServer`, `TriggerStreamReader`, ConnectRPC service, HTTP/JSON routes, `RemotePromiseTransport`, and Cloudflare Durable Object (DO) alarm sync in `backends/foundation_durables/`
- Integration and acceptance tests in `tests/` across `foundation_core`, `foundation_db`, and `foundation_durables`

External webhook signature adapters (such as GitHub or Stripe HMAC verification) and automated DLQ replay schedulers remain outside this story.
