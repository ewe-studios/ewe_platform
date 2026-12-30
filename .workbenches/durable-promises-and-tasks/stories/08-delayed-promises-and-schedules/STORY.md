# Delayed promises and recurring cron schedules

## Glossary

| Term | Definition |
| --- | --- |
| Application Programming Interface (API) | A set of Rust traits, structs, and methods that callers use to interact with a subsystem. |
| Continuous Integration (CI) | The automated build, lint, and test pipeline configured in `ci/packages.toml`. |
| Coordinated Universal Time (UTC) | The global time standard used for all millisecond timestamps in the store. |
| Create, Read, Update, and Delete (CRUD) | The standard lifecycle operations for managing durable schedule records. |
| Daylight Saving Time (DST) | Seasonal clock shifts in regional timezones that skip or repeat one local hour. |
| Domain-Specific Language (DSL) | The structured `given_*`, `when_*`, `then_*`, and `and_*` helpers used in acceptance tests. |
| Durable Object (DO) | A stateful Cloudflare Workers actor that runs one authoritative SQLite store and supports `alarm()` wakeups. |
| Effective start | The timestamp `start_at.unwrap_or(now)` from which a promise deadline window begins. |
| Hypertext Transfer Protocol (HTTP) | The network transport protocol for HTTP/1.1, HTTP/2, and HTTP/3 requests and responses. |
| Internet Assigned Numbers Authority (IANA) | The registry that defines regional timezone names such as `America/New_York` and `Europe/London`. |
| JavaScript Object Notation (JSON) | A text data format used by the plain HTTP routes, Connect JSON codec, and store metadata columns. |
| Misfire | One or more scheduled fire slots whose timestamps passed before the scheduler ticked. |
| Overlap | A condition where a schedule fires while the promise from its previous run is still `Pending`. |
| Protocol Buffers (Protobuf) | The schema language in `promise.proto` that generates wire message structs and service traits. |
| Remote Procedure Call (RPC) | A typed network request and response exchange over Connect, gRPC, or gRPC-Web. |
| Structured Query Language (SQL) | The relational database language used by `SqlitePromiseStore` and `PostgresPromiseStore`. |
| Version eight universally unique identifier (UUIDv8) | A deterministic 128-bit identifier derived from a BLAKE3 seed without global randomness. |
| WebAssembly (Wasm) | A portable compilation target verified in CI and executed by Cloudflare Workers. |

## Product goals

- `../../GOAL.md`

## Context

Stories 1 through 7 delivered durable promises, attached documents, `DurableTaskClient`, `DurableWorker`, child steps, the append-only audit log, and the `foundation_promise` multi-host server.
Every task currently becomes claimable as soon as the store creates it, and workflows have no built-in way to run on a recurring calendar schedule.
Applications need both one-shot delayed execution and deterministic recurring cron schedules across native servers and Cloudflare Workers.

Story 8 adds two coordinated capabilities across `foundation_compact`, `foundation_core`, `foundation_db`, and `foundation_promise`:
- **Part A: Delayed promises (`start_at: Option<u64>`)** gate when a task-backed promise becomes claimable. Deadlines measure from `effective_start = start_at.unwrap_or(now)` instead of creation time, so callers schedule work days or weeks ahead while keeping bounded execution timeouts.
- **Part B: Recurring cron schedules (`durable_schedules`)** store signed, idempotent cron definitions with timezone support, overlap policies, and misfire policies. Each due slot spawns a deterministic root task with `unique_name = format!("sched-{unique_name}-{fire_ts}")`, so racing ticks or Durable Object (DO) alarms never create duplicate runs.

Both parts share one wake-up calculation: `tick_schedules()` executes inside each `PromiseStore` under one write lock and returns `next_wake_at: Option<u64>`, which is the earliest upcoming active schedule fire time or future delayed task `start_at`.
On Cloudflare Workers, `PromiseServerDo` arms `state.storage().set_alarm(worker::ScheduledTime::new(js_sys::Date::new(...)))` with the absolute timestamp `next_wake_at` and sleeps at zero resource cost until the exact wake time.
On native servers, an optional Valtron `TaskIterator` (`PromiseSchedulerTask`) parks with `TaskStatus::Delayed` until `next_wake_at`, ticks schedules, and notifies registered workers.

```mermaid
flowchart LR
    Caller["Caller / DurableTaskClient"] -->|"Create delayed task or schedule"| Server["PromiseServer (S: PromiseStore)"]
    Server --> Store["Memory / SQLite / PostgreSQL Store"]
    Store -->|"next_wake_at"| Wake["DO alarm() or PromiseSchedulerTask"]
    Wake -->|"tick_schedules()"| Server
    Server -->|"Deterministic sched- task"| Store
    Server -->|"Wakeup notification"| Workers["StubWorkerNotifier / Registered Workers"]
```
*Caption: Delayed tasks and recurring schedules compute one `next_wake_at` timestamp that drives Durable Object alarms and native Valtron scheduler wakeups.*

## Rust runtime

Valtron (`#[valtron_test]`) for native tests and `wasm32` Cloudflare Worker runtime for Worker hosts.

## Owner's outcome

As an application developer, I want delayed promises with `start_at` and recurring timezone-aware cron schedules with explicit overlap and misfire policies so workflows run at exact future times without duplicate executions or idle polling.

## Start

`foundation_compact` provides cross-platform time, entropy, crypto, and deterministic identifier utilities.
`foundation_core` provides `PromiseStore`, `PromiseTransport`, `DurableTaskClient`, `DurableWorker`, and `MemoryPromiseStore`.
`foundation_db` provides separate `SqlitePromiseStore` (`sqlite/store.rs`) and `PostgresPromiseStore` (`postgres/store.rs`) implementations with `0001_setup_tables.sql` schemas.
`foundation_promise` provides `PromiseServer`, `PromiseRpcService`, the plain Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON) router, `RemotePromiseTransport`, `PromiseNativeServer`, and `PromiseServerDo`.

## Behaviours

- B1: `CreatePromiseRequest`, `CreateTaskRequest`, `Promise`, `PromiseHandle`, `ExecutionBuilder`, `RemoteScheduleBuilder`, `ChildExecutionBuilder`, `ChildScheduleBuilder`, and `ChildTaskBuilder` carry `start_at: Option<u64>` with `.with_start_at(u64)` and `.with_delay_ms(u64)`. Builders resolve `RelativeMs` and `Default` deadlines from `effective_start = start_at.unwrap_or(wall_now)`.
- B2: Deadline validation uses `effective_start = start_at.unwrap_or(now)`: `deadline <= effective_start + config.max_deadline_duration_ms`, and task-backed delayed promises reject `deadline <= effective_start` with `PromiseStoreError::InvalidDeadline`. Ancestor expansion checks `COALESCE(start_at, created_at) + max_deadline_duration_ms`. `start_at` is included in `CanonicalSigningPayload` and idempotency matching.
- B3: `poll_pending_task` skips tasks with `start_at > now`, `lock_task` rejects early claims with `PromiseStoreError::NotReadyYet { start_at }`, and `PromiseServer::create_task` skips immediate `WorkerNotifier` push when `start_at > now`.
- B4: `foundation_compact::cron` (backed by `jiff` and `jiff-tzdb`, with zero `chrono-tz`) evaluates 5-field cron, 6-field seconds cron, macros (`@hourly`, `@daily`, `@weekly`, `@monthly`), `"UTC"`, fixed offsets (`+HH:MM`/`-HH:MM`), and Internet Assigned Numbers Authority (IANA) timezones with deterministic Daylight Saving Time (DST) rules and zero global clock calls.
- B5: Signed schedule Create, Read, Update, and Delete (CRUD) operations (`create_schedule`, `get_schedule_by_id`, `get_schedule_by_name`, `pause_schedule`, `resume_schedule`, `delete_schedule`, `list_schedules`) with canonical signing tags (`"create_schedule:v1"`, `"pause_schedule:v1"`, `"resume_schedule:v1"`, `"delete_schedule:v1"`) and `tick_schedules` run across `PromiseStore`, `PromiseTransport`, `DurableTaskClient`, `PromiseServer`, ConnectRPC (`promise.proto`), and HTTP/JSON (`/v1/schedules`, `/v1/schedules/by-name/:unique_name`, `/v1/schedules/:id`, `/v1/schedules/:id/{pause,resume,delete}`, `/v1/schedules/tick`).
- B6: `tick_schedules` executes inside each `PromiseStore` under one write lock using internal create/cancel helpers (never forging `SignedRequest`), enforces `OverlapPolicy::{Skip, Allow, CancelPrevious}` and `MisfirePolicy::{FireOnce, SkipMissed, CatchUp { max_runs }}` (bounded by `PromiseConfig::max_schedule_catch_up_runs`), spawns deterministic `sched-{unique_name}-{fire_ts}` root tasks with zero duplicates under racing ticks, records structured audit `details` (`schedule_id`, `fire_ts`, `reason: "overlap_cancel_previous"`), and returns `fired_promise_ids`, `skipped_schedule_ids`, `cancelled_promise_ids`, `ready_delayed_promises`, and `next_wake_at: Option<u64>`.
- B7: `durable_promises` gains `start_at BIGINT` plus `idx_durable_promises_start_at`, and `durable_schedules` joins `0001_setup_tables.sql` in place for both SQLite and PostgreSQL, with `SqlitePromiseStore` and `PostgresPromiseStore` kept strictly separate and zero Structured Query Language (SQL) in `shared/`.
- B8: `PromiseServerDo` (in both `backends/foundation_promise/src/worker/mod.rs` and `examples/cf-promise/src/durable.rs`) arms Durable Object `alarm()` using `worker::ScheduledTime::new(js_sys::Date::new(...))` from `next_wake_at` and wakes workers through `StubWorkerNotifier` on `alarm()`, while `PromiseNativeServer` provides an optional Valtron `TaskIterator` (`PromiseSchedulerTask`) using `TaskStatus::Delayed` with zero `loop` constructs.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | 01-delayed-promises-and-schedules | after-feature | Strict spec-by-example acceptance tests in `foundation_core`, `define_driver_suite!` SQLite and PostgreSQL tests in `foundation_db`, and ConnectRPC/HTTP/JSON plus scheduler tests in `foundation_promise` pass. |
| 02 | 02-story-verification | after-story | Full verification passes on macOS, Kiri Linux, and WebAssembly (Wasm) Continuous Integration (CI) targets. |

## Authority and boundaries

This story owns:
- Pure-Rust deterministic cron parser and timezone evaluator in `backends/foundation_compact/src/cron/mod.rs` (backed by `jiff` + `jiff-tzdb`, behind the `cron` feature)
- `start_at` types, builders, errors, validation, and claim gating in `backends/foundation_core/src/durable/promises/shared/`
- Schedule types, `PromiseConfig` schedule limits, `PromiseStore` and `PromiseTransport` methods, `MemoryPromiseStore`, and `DurableTaskClient` methods in `backends/foundation_core/src/durable/promises/shared/`
- In-place `0001_setup_tables.sql` updates and separate `SqlitePromiseStore` (`sqlite/store.rs`) and `PostgresPromiseStore` (`postgres/store.rs`) implementations in `backends/foundation_db/src/stores/durable_promises/`
- Protocol Buffers (Protobuf) contract additions in `backends/foundation_promise/proto/ewe/promise/v1/promise.proto`, `PromiseServer`, `PromiseRpcService`, plain HTTP/JSON routes, `RemotePromiseTransport`, `PromiseSchedulerTask` in `PromiseNativeServer`, and `PromiseServerDo::alarm()` integration in `backends/foundation_promise/src/worker/mod.rs` and `examples/cf-promise/src/durable.rs`
- Acceptance and driver tests across `foundation_compact`, `foundation_core`, `foundation_db`, and `foundation_promise`

External calendar holiday feeds, schedule backfill user interfaces, and multi-region schedule leader election remain outside this story.
