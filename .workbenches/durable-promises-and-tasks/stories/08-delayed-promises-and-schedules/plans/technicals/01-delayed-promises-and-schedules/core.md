# Plan for Delayed promises and recurring cron schedules

Feature: [01-delayed-promises-and-schedules.md](../../../features/01-delayed-promises-and-schedules.md).
Data model plan: [01-delayed-promises-and-schedules.md](../../data-models/01-delayed-promises-and-schedules.md).
Database plan: [01-delayed-promises-and-schedules.md](../../db/01-delayed-promises-and-schedules.md).

## Scope

This plan covers Story 8 (`08-delayed-promises-and-schedules`), Feature 01 (`01-delayed-promises-and-schedules`).

Affected crates and hosts:
- `backends/foundation_compact`: pure-Rust deterministic cron parser and timezone evaluator behind feature `cron` (`jiff` + `jiff-tzdb`, zero `chrono-tz`).
- `backends/foundation_core`: `start_at` fields, builders, `NotReadyYet`, effective-start deadline validation, schedule types, `PromiseConfig` limits, `PromiseStore`, `PromiseTransport`, `MemoryPromiseStore`, and `DurableTaskClient`.
- `backends/foundation_db`: in-place `0001_setup_tables.sql` updates and separate `SqlitePromiseStore` and `PostgresPromiseStore` implementations.
- `backends/foundation_promise` (later consolidated into `foundation_durables`) and `examples/cf-promise`: `promise.proto`, `PromiseServer`, `PromiseRpcService`, plain Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON) routes, `RemotePromiseTransport`, native Valtron `PromiseSchedulerTask`, and Cloudflare Durable Object (DO) `PromiseServerDo::alarm()`.

## Outcomes

- Delayed promises enforce `effective_start = start_at.unwrap_or(now)` for deadline validation, include `start_at` in signing and idempotency checks, and gate `poll_pending_task` and `lock_task` (`NotReadyYet { start_at }`) until `now >= start_at`.
- Pure-Rust `foundation_compact::cron` evaluates 5-field, 6-field, and macro cron expressions in UTC, fixed offsets, and IANA timezones with deterministic Daylight Saving Time (DST) gap and overlap handling.
- Recurring schedules enforce owner authorization, soft delete, `OverlapPolicy`, `MisfirePolicy`, deterministic `sched-{unique_name}-{fire_ts}` task creation, and exact `next_wake_at` computation.
- Native Valtron `PromiseSchedulerTask` and Cloudflare Durable Object `alarm()` drive `tick_schedules` without polling loops or idle CPU usage.

## Models and database

- Data model plan: [01-delayed-promises-and-schedules.md](../../data-models/01-delayed-promises-and-schedules.md).
- Database plan: [01-delayed-promises-and-schedules.md](../../db/01-delayed-promises-and-schedules.md).

## Agreed technical direction and governing rules

| Outcome | Decision and governing rule | Responsibility and dependency | Prohibited choice and reason | Evidence |
| --- | --- | --- | --- | --- |
| Deterministic cron engine | Implement `foundation_compact::cron` using workspace `jiff` and `jiff-tzdb` behind feature `cron`. | `foundation_compact` consumed by `foundation_core` | Do not add `chrono-tz` or read `SystemTime::now()`; breaks WebAssembly (Wasm) and determinism. | Story 08 settled design |
| Effective-start deadlines | Anchor `max_deadline_duration_ms` and builder relative/default deadlines to `effective_start = start_at.unwrap_or(now)`. | `foundation_core` builders and stores | Measuring from `now` makes delayed tasks past 24 hours impossible. | Story 08 settled design |
| Zero-duplicate firing | Execute `tick_schedules` under one store write lock using internal create/cancel helpers with `sched-{unique_name}-{fire_ts}`. | `MemoryPromiseStore`, `SqlitePromiseStore`, `PostgresPromiseStore` | Never forge `SignedRequest` inside `tick_schedules`. | Story 08 settled design |
| Backend separation | Implement SQLite and PostgreSQL schedule SQL separately in `sqlite/store.rs` and `postgres/store.rs`. | `foundation_db` | Zero SQL strings in `shared/`. | Project rule |
| Host schedulers | Use `TaskIterator` (`TaskStatus::Delayed`) for native `PromiseSchedulerTask` and absolute `js_sys::Date` `ScheduledTime` for DO `alarm()`. | `foundation_promise` / `examples/cf-promise` | Never use `loop` + `std::thread::sleep` or relative `i64` alarm offsets. | Story 08 settled design |

## Design

### 1. Pure-Rust deterministic cron engine (`foundation_compact::cron`)

- Supported syntax:
  - 5-field standard cron (`min hour dom month dow`, implicit second `0`).
  - 6-field seconds cron (`sec min hour dom month dow`).
  - Macros: `@hourly` (`0 0 * * * *`), `@daily` (`0 0 0 * * *`), `@weekly` (`0 0 0 * * 0`), `@monthly` (`0 0 0 1 * *`).
  - Field expressions: `*`, single values, lists (`a,b,c`), inclusive ranges (`a-b`), steps (`*/n`, `a-b/n`, `a/n`), named months (`JAN`..`DEC`), named weekdays (`SUN`..`SAT`), Sunday as `0` or `7`, and standard union rule when both `dom` and `dow` are restricted.
- Timezones (`CronTimezone`): `"UTC"`, fixed offsets `±HH:MM` within `[-23:59, +23:59]`, and IANA names via `jiff::tz::TimeZone::get`.
- DST rules: skip non-existent spring-forward wall times to the next valid matching occurrence; select the earliest UTC instant for ambiguous fall-back wall times so schedules never fire twice.
- Public Application Programming Interface (API):
  - `CronError`
  - `CronExpression::parse(expr: &str) -> Result<Self, CronError>`
  - `CronSchedule::parse(expr: &str, timezone: &str) -> Result<Self, CronError>`
  - `CronSchedule::next_after_ms(&self, after_ms: u64) -> Result<u64, CronError>`
  - `CronSchedule::fire_times_between(&self, from_exclusive_ms: u64, to_inclusive_ms: u64, max_count: usize) -> Result<Vec<u64>, CronError>`

### 2. Core builders and `tick_schedules` flow

Add `with_start_at(mut self, start_at_ms: u64) -> Self` and `with_delay_ms(mut self, delay_ms: u64) -> Self` to `ExecutionBuilder`, `RemoteScheduleBuilder`, `ChildExecutionBuilder`, `ChildScheduleBuilder`, and `ChildTaskBuilder`.
Builders resolve `RelativeMs` and `Default` deadlines from `effective_start = start_at.unwrap_or(wall_now)`.

```mermaid
sequenceDiagram
    participant Trigger as Caller / DO alarm / TaskIterator
    participant Store as PromiseStore (under one write_lock)
    participant Cron as foundation_compact::cron
    participant Tasks as durable_promises + durable_tasks

    Trigger->>Store: tick_schedules()
    Store->>Store: Acquire write_lock and read now from injected Clock
    Store->>Store: Query Active schedules with next_run_at <= now
    loop Each due schedule
        Store->>Cron: Compute missed slots and next future slot
        Store->>Store: Apply MisfirePolicy (FireOnce / SkipMissed / CatchUp)
        loop Selected fire_ts in chronological order
            Store->>Tasks: Check last_promise_id + apply OverlapPolicy (internal cancel helper)
            Store->>Tasks: Internal idempotent create ("sched-{name}-{fire_ts}")
        end
        Store->>Store: Update next_run_at, last_run_at, last_promise_id, updated_at
    end
    Store->>Tasks: Collect ready_delayed_promises (start_at <= now, Pending)
    Store->>Store: Compute next_wake_at = min(active next_run_at, pending future start_at)
    Store-->>Trigger: Return TickSchedulesReport
```

Audit details recorded by `tick_schedules`:
- `Created` audit event includes `schedule_id` and `fire_ts`.
- `OverlapPolicy::CancelPrevious` records `Cancelled` audit event with `actor_identity: Some(schedule.requester_identity)` and details containing `schedule_id`, `fire_ts`, and `reason: "overlap_cancel_previous"`.

### 3. Protocol Buffers (Protobuf), ConnectRPC, HTTP/JSON, and Client layers

Add 8 methods to `PromiseStore`, `PromiseTransport` (`LocalStoreTransport`, `RemotePromiseTransport`), and `DurableTaskClient`:
- `create_schedule`, `get_schedule_by_id`, `get_schedule_by_name`, `pause_schedule`, `resume_schedule`, `delete_schedule`, `list_schedules`, `tick_schedules`.

`proto/ewe/promise/v1/promise.proto`:
- Extend `CreatePromiseRequest`, `CreateTaskRequest`, and `Promise` with `optional uint64 start_at`.
- Extend `PromiseErrorDetail` with `optional uint64 start_at` for lossless `NotReadyYet { start_at }` round-tripping.
- Add unary Remote Procedure Call (RPC) methods: `CreateSchedule`, `GetScheduleById` (`NO_SIDE_EFFECTS`), `GetScheduleByName` (`NO_SIDE_EFFECTS`), `PauseSchedule`, `ResumeSchedule`, `DeleteSchedule`, `ListSchedules` (`NO_SIDE_EFFECTS`), `TickSchedules`.

Plain HTTP/JSON routes (`backends/foundation_promise/src/http/mod.rs`):
- `POST /v1/schedules` -> `create_schedule`
- `GET /v1/schedules` -> `list_schedules` (`status`, `after_name`, `limit`)
- `GET /v1/schedules/by-name/:unique_name` -> `get_schedule_by_name`
- `GET /v1/schedules/:id` -> `get_schedule_by_id`
- `POST /v1/schedules/:id/pause` -> `pause_schedule`
- `POST /v1/schedules/:id/resume` -> `resume_schedule`
- `POST /v1/schedules/:id/delete` -> `delete_schedule`
- `POST /v1/schedules/tick` -> `tick_schedules`

### 4. Host schedulers

- **Cloudflare `PromiseServerDo`** (`backends/foundation_promise/src/worker/mod.rs` and `examples/cf-promise/src/durable.rs`):
  - Arm DO alarm after `create_task` (when `start_at > now`), `create_schedule`, or `resume_schedule` using `worker::ScheduledTime::new(js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ts as f64)))`.
  - `alarm(&self)` calls `server.tick_schedules().await`, notifies workers via `StubWorkerNotifier` for `fired_promise_ids` and `ready_delayed_promises`, and re-arms the alarm when `next_wake_at` is `Some(ts)`.
- **Native `PromiseNativeServer`** (`backends/foundation_promise/src/native/mod.rs`):
  - `PromiseSchedulerTask<S: PromiseStore>` implements Valtron `TaskIterator` with zero `loop` and zero `std::thread::sleep`.
  - Returns `TaskStatus::Delayed(delay)` from `next_wake_at.saturating_sub(now)` or `PromiseServerConfig::scheduler_idle_poll_ms` (default `1_000` ms) when `next_wake_at` is `None`.
  - Returns `None` cleanly on `ShutdownSignal`.

## Code layout

- `backends/foundation_compact/src/cron/mod.rs` and `backends/foundation_compact/tests/cron_tests.rs`
- `backends/foundation_core/src/durable/promises/shared/{types.rs, error.rs, store.rs, client.rs, worker.rs, memory.rs}`
- `backends/foundation_core/tests/promises/acceptance/schedules.rs`
- `backends/foundation_db/src/stores/durable_promises/sqlite/{migrations/durable_promises_sqlite/0001_setup_tables.sql, store.rs}`
- `backends/foundation_db/src/stores/durable_promises/postgres/{migrations/durable_promises_postgres/0001_setup_tables.sql, store.rs}`
- `backends/foundation_db/tests/sql_promise_store_tests.rs`
- `backends/foundation_promise/{proto/ewe/promise/v1/promise.proto, src/core/, src/http/mod.rs, src/native/mod.rs, src/worker/mod.rs, src/client/mod.rs}`
- `examples/cf-promise/src/durable.rs`
- `backends/foundation_promise/tests/promise_server/`

## Implementation steps

1. Implement `foundation_compact::cron` behind feature `cron` and verify unit tests in `tests/cron_tests.rs`.
2. Add `start_at`, `NotReadyYet`, schedule types, `PromiseConfig` limits, builder methods, and `MemoryPromiseStore` implementation in `foundation_core`.
3. Update both `0001_setup_tables.sql` files and implement `SqlitePromiseStore` and `PostgresPromiseStore` separately in `foundation_db`.
4. Extend `promise.proto`, `PromiseServer`, ConnectRPC, HTTP/JSON, `RemotePromiseTransport`, `PromiseSchedulerTask`, and `PromiseServerDo::alarm()`.
5. Run acceptance, SQL driver (`define_driver_suite!`), ConnectRPC, HTTP/JSON, and WebAssembly verification suites.

## Executable specification

```text
acceptance-source: backends/foundation_core/tests/promises/acceptance/schedules.rs
acceptance-package: foundation_core
acceptance-target: promises
```

## Tests and evidence

- `cargo test -p foundation_compact --features cron`
- `cargo test -p foundation_core --test promises`
- `cargo test -p foundation_db --test sql_promise_store_tests`
- `cargo test -p foundation_promise --test promise_server`
- `cargo check -p foundation_compact --target wasm32-unknown-unknown --no-default-features --features cron`

## Risks and rollback

- Risk: DST transitions or duplicate alarms could double-fire schedules. Mitigation: earliest-UTC fold rule and deterministic `sched-{unique_name}-{fire_ts}` idempotency.
- Rollback: additive schema and fields allow rolling back application binaries without corrupting existing promises.

## Owner approval

- Status: Approved (migrated from Story 08 approved specification).
