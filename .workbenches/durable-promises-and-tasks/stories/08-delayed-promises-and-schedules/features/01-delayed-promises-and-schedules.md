# Feature: Delayed promises and recurring cron schedules

## Glossary

| Term | Definition |
| --- | --- |
| Application Programming Interface (API) | A set of Rust traits, structs, and methods that callers use to interact with a subsystem. |
| Coordinated Universal Time (UTC) | The global time standard used for all millisecond timestamps read from the injected `Clock`. |
| Create, Read, Update, and Delete (CRUD) | The lifecycle operations that create, inspect, pause, resume, list, and soft-delete schedules. |
| Daylight Saving Time (DST) | Seasonal local clock transitions that skip one hour in spring and repeat one hour in autumn. |
| Domain-Specific Language (DSL) | The structured `given_*`, `when_*`, `then_*`, and `and_*` helpers used in acceptance tests. |
| Durable Object (DO) | A stateful Cloudflare Workers actor backed by SQLite storage with a native `alarm()` wakeup timer. |
| Effective start | The timestamp `start_at.unwrap_or(now)` that anchors deadline duration checks. |
| Hypertext Transfer Protocol (HTTP) | The wire protocol for ConnectRPC and plain JSON endpoints. |
| Internet Assigned Numbers Authority (IANA) | The registry that defines named regional timezones such as `America/New_York` and `Europe/London`. |
| JavaScript Object Notation (JSON) | A text data format used in HTTP routes, Connect JSON messages, and store metadata columns. |
| Misfire | One or more scheduled fire timestamps that are at or before `now` when `tick_schedules` runs. |
| Overlap | A state where a schedule reaches its next fire time while its `last_promise_id` is still `Pending`. |
| Protocol Buffers (Protobuf) | The schema language in `promise.proto` compiled by `buffa-build` and `foundation_connectrpc_codegen`. |
| Remote Procedure Call (RPC) | A typed network request and response exchange over Connect, gRPC, or gRPC-Web. |
| Structured Query Language (SQL) | The database language used separately by `SqlitePromiseStore` and `PostgresPromiseStore`. |
| Version eight universally unique identifier (UUIDv8) | A deterministic 128-bit identifier derived from a BLAKE3 seed without global randomness. |
| WebAssembly (Wasm) | A portable compilation target verified alongside native macOS and Linux builds. |

## Context

### 1. Part A: Delayed promises (`start_at: Option<u64>`)

#### 1.1 Data structures and builders

Add `pub start_at: Option<u64>` (Coordinated Universal Time (UTC) unix milliseconds) to these structs in `backends/foundation_core/src/durable/promises/shared/`:
- `CreatePromiseRequest`
- `CreateTaskRequest`
- `Promise`
- `PromiseHandle`
- `ExecutionBuilder`
- `RemoteScheduleBuilder`
- `ChildExecutionBuilder`
- `ChildScheduleBuilder`
- `ChildTaskBuilder`

Add two fluent methods to each builder (`ExecutionBuilder`, `RemoteScheduleBuilder`, `ChildExecutionBuilder`, `ChildScheduleBuilder`, and `ChildTaskBuilder`):
- `pub fn with_start_at(mut self, start_at_ms: u64) -> Self`: sets `start_at = Some(start_at_ms)`.
- `pub fn with_delay_ms(mut self, delay_ms: u64) -> Self`: stores a relative delay resolved against the injected `Clock` (`wall_now.checked_add(delay_ms)`) when the builder builds the request.

Builders resolve `RelativeMs` and `Default` deadlines from `effective_start = start_at.unwrap_or(wall_now)` so that `.with_delay_ms(7 days)` with a default 24-hour deadline produces a valid deadline of `effective_start + 24 hours`.

Include `start_at` in `CanonicalSigningPayload` for `CreatePromiseRequest` and `CreateTaskRequest` and in the idempotency parameter check for `create_promise` and `create_task`.
If an existing promise for the same `unique_name` has a different `start_at`, return `Err(PromiseStoreError::ParameterConflict)`.

#### 1.2 Effective-start deadline rule

Compute `effective_start` from the injected `Clock` timestamp `now`:

```text
effective_start = start_at.unwrap_or(now)
```

Enforce these deadline rules on creation:
- `deadline` MUST satisfy `deadline <= effective_start.saturating_add(config.max_deadline_duration_ms)`. The default ceiling (`max_deadline_duration_ms`, 24 hours) applies from `effective_start`, not from `now`. Exceeding the ceiling returns `Err(PromiseStoreError::InvalidDeadline)`.
- For a task-backed delayed promise (`start_at.is_some()` and `start_at > Some(now)`), `deadline` MUST be strictly greater than `effective_start` (`deadline > effective_start`). If `deadline <= effective_start`, return `Err(PromiseStoreError::InvalidDeadline)`.
- For an immediate task (`start_at` is `None` or `start_at <= Some(now)`), keep the existing rule: `deadline <= now` returns `Err(PromiseStoreError::PastDeadline)`.
- Non-detached child deadline expansion continues to expand waiting ancestors when a child deadline exceeds the parent deadline, subject to `COALESCE(start_at, created_at) + config.max_deadline_duration_ms` on each ancestor.

#### 1.3 Claim gating and `NotReadyYet`

Add a new error variant to `PromiseStoreError` in `backends/foundation_core/src/durable/promises/shared/error.rs`:

```rust
/// Task cannot be locked before its scheduled `start_at` timestamp.
#[display("task is not ready until {start_at}")]
NotReadyYet {
    /// Scheduled UTC unix millisecond timestamp when the task becomes claimable.
    start_at: u64,
}
```

Apply claim gating consistently in `MemoryPromiseStore`, `SqlitePromiseStore`, `PostgresPromiseStore`, and `PromiseServer`:
- `poll_pending_task` skips any task whose parent promise has `start_at.is_some_and(|t| t > now)`.
- `lock_task` checks `start_at` before mutating task state. If `start_at.is_some_and(|t| t > now)`, `lock_task` returns `Err(PromiseStoreError::NotReadyYet { start_at })` and writes zero audit rows.
- `PromiseServer::create_task` skips immediate `WorkerNotifier` push when `start_at.is_some_and(|t| t > now)`.
- Once `now >= start_at`, both `poll_pending_task` and `lock_task` treat the task as claimable.

```mermaid
stateDiagram-v2
    [*] --> ScheduledFuture: "create_task (start_at > now)"
    ScheduledFuture --> ScheduledFuture: "lock_task -> Err(NotReadyYet)"
    ScheduledFuture --> Claimable: "clock reaches start_at"
    Claimable --> Locked: "lock_task succeeds"
    Locked --> Settled: "settle_task"
```
*Caption: A delayed task stays unclaimable until the injected clock reaches `start_at`, then enters normal locking and settlement.*

---

### 2. Part B: Recurring cron schedules (`durable_schedules`)

#### 2.1 Pure-Rust deterministic cron engine (`foundation_compact::cron`)

Add `backends/foundation_compact/src/cron/mod.rs` behind the `cron` feature of `foundation_compact` (backed by `jiff` and `jiff-tzdb`, already present in the workspace `Cargo.lock`, with zero `chrono-tz`).
`foundation_core` enables `foundation_compact/cron` and uses it for schedule validation and next-fire evaluation.
The engine is pure Rust, 100% deterministic, WebAssembly (Wasm)-safe, and makes zero global clock calls (`SystemTime::now()` is forbidden).

Supported syntax:
- **5-field standard cron**: `min hour dom month dow` (implicit second `0`).
- **6-field seconds cron**: `sec min hour dom month dow`.
- **Macros**:
  - `@hourly` -> `0 0 * * * *`
  - `@daily` -> `0 0 0 * * *`
  - `@weekly` -> `0 0 0 * * 0`
  - `@monthly` -> `0 0 0 1 * *`
- **Field expressions**: wildcards (`*`), single values, lists (`a,b,c`), inclusive ranges (`a-b`), and steps (`*/n`, `a-b/n`, `a/n`).
- **Named tokens**: month names (`JAN`..`DEC`) and day-of-week names (`SUN`..`SAT`).
- **Day-of-week**: `0` and `7` both represent Sunday; `1` through `6` represent Monday through Saturday.
- **Day-of-month and day-of-week combination**: when both `dom` and `dow` are restricted (neither is `*`), match when either matches (standard cron union rule); when one is `*`, match the restricted field.

Supported timezones (`CronTimezone`):
- `"UTC"` (default when omitted on builder defaults).
- Fixed offsets: `"+HH:MM"` or `"-HH:MM"` within `[-23:59, +23:59]`.
- Internet Assigned Numbers Authority (IANA) timezone names (for example `"America/New_York"`, `"Europe/London"`, `"Asia/Tokyo"`) resolved via `jiff::tz::TimeZone::get(...)` using the bundled `jiff-tzdb` database.

Explicit Daylight Saving Time (DST) rules for IANA timezones:
- **Spring-forward gap (non-existent local wall time)**: when a matching local wall time does not exist because clocks jump forward (for example `02:30` on US spring-forward day), skip the non-existent wall time and advance to the next valid matching local occurrence.
- **Fall-back overlap (ambiguous local wall time)**: when a local wall time occurs twice because clocks fall back (for example `01:30` on US fall-back day), select the earliest UTC instant. The schedule fires once for that local wall time and never duplicates during the repeated hour.

Public API in `foundation_compact::cron`:
- `CronError`: typed error covering invalid syntax, out-of-range values, invalid timezone, and overflow/no-match conditions.
- `CronExpression::parse(expr: &str) -> Result<Self, CronError>`
- `CronSchedule::parse(expr: &str, timezone: &str) -> Result<Self, CronError>`
- `CronSchedule::next_after_ms(&self, after_ms: u64) -> Result<u64, CronError>`: returns the strictly next UTC millisecond timestamp (`> after_ms`) aligned to whole seconds.
- `CronSchedule::fire_times_between(&self, from_exclusive_ms: u64, to_inclusive_ms: u64, max_count: usize) -> Result<Vec<u64>, CronError>`: collects matching UTC fire timestamps in `(from_exclusive_ms, to_inclusive_ms]` in strict ascending order, bounded by `max_count`.

#### 2.2 Policies and `PromiseConfig` limits

Add two policy enums to `backends/foundation_core/src/durable/promises/shared/types.rs`:

- `OverlapPolicy` (`Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize`, `#[serde(rename_all = "snake_case")]`):
  - `#[default] Skip`: if `last_promise_id` is still `Pending`, skip spawning a task for this fire slot, record the schedule ID in `skipped_schedule_ids`, and advance `next_run_at`.
  - `Allow`: spawn a new task even if `last_promise_id` is still `Pending`.
  - `CancelPrevious`: cancel the still-`Pending` `last_promise_id` (and cascade to its pending descendants, recording `Cancelled` audit events with `actor_identity: Some(schedule.requester_identity)` and `details` containing `schedule_id`, `fire_ts`, and `reason: "overlap_cancel_previous"`) before spawning the new task.
- `MisfirePolicy` (`Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize`, `#[serde(tag = "kind", rename_all = "snake_case")]`):
  - `FireOnce` (default via `Default` impl): fire once for the latest missed slot (`<= now`), then advance `next_run_at` to `cron.next_after_ms(now)`.
  - `SkipMissed`: spawn zero tasks for missed slots (`<= now`), and advance `next_run_at` to `cron.next_after_ms(now)`.
  - `CatchUp { max_runs: u32 }`: fire up to `min(max_runs as usize, config.max_schedule_catch_up_runs as usize)` missed slots in strict chronological order, then advance `next_run_at` to `cron.next_after_ms(now)`.

Add two configurable limits to `PromiseConfig` (no hard-coded constants in code paths):
- `pub max_schedule_catch_up_runs: u32` — defaults to `10` (bounds burst catch-up work per tick, matching conservative job scheduler caps). Builder: `pub const fn with_max_schedule_catch_up_runs(mut self, max_runs: u32) -> Self`.
- `pub max_schedule_page_size: usize` — defaults to `100` (matching `max_audit_page_size` and standard Representational State Transfer (REST) pagination bounds). Builder: `pub const fn with_max_schedule_page_size(mut self, max_page_size: usize) -> Self`.

#### 2.3 Schedule record and error types

Define these types in `backends/foundation_core/src/durable/promises/shared/types.rs`:

- `ScheduleId(UuidV8)`: deterministic Version eight universally unique identifier (UUIDv8) seeded via `UuidV8::from_blake3_seed` over domain tag `"durable_schedule:v1"` and the normalized lowercase `unique_name` bytes.
- `ScheduleStatus` enum (`Active`, `Paused`, `Deleted`), serialized in `snake_case`.
- `Schedule` struct:
  - `pub id: ScheduleId`
  - `pub unique_name: String` (normalized lowercase, validated as a root `NameSegment` whose byte length plus the `sched-` prefix and `-<max_u64_digits>` suffix fits inside `NameLimits::max_segment_bytes`)
  - `pub cron: String`
  - `pub timezone: String`
  - `pub action_name: String`
  - `pub version: String`
  - `pub data: PromisePayload`
  - `pub data_hash: [u8; 32]`
  - `pub metadata: BTreeMap<String, String>`
  - `pub promise_timeout_ms: u64` (`> 0` and `<= config.max_deadline_duration_ms`)
  - `pub overlap_policy: OverlapPolicy`
  - `pub misfire_policy: MisfirePolicy`
  - `pub status: ScheduleStatus`
  - `pub next_run_at: Option<u64>`
  - `pub last_run_at: Option<u64>`
  - `pub last_promise_id: Option<PromiseId>`
  - `pub requester_identity: ActorPublicKey`
  - `pub created_at: u64`
  - `pub updated_at: u64`
- Request and response types:
  - `CreateScheduleRequest`: `unique_name`, `cron`, `timezone`, `action_name`, `version`, `data`, `metadata`, `promise_timeout_ms`, `overlap_policy`, `misfire_policy`. Canonical signing tag: `"create_schedule:v1"`.
  - `CreateScheduleOutcome`: `Created(Schedule)` | `Existing(Schedule)`.
  - `PauseScheduleRequest`: `{ pub schedule_id: ScheduleId }`. Canonical signing tag: `"pause_schedule:v1"`.
  - `ResumeScheduleRequest`: `{ pub schedule_id: ScheduleId }`. Canonical signing tag: `"resume_schedule:v1"`.
  - `DeleteScheduleRequest`: `{ pub schedule_id: ScheduleId }`. Canonical signing tag: `"delete_schedule:v1"`.
  - `ScheduleListQuery`: `{ pub status: Option<ScheduleStatus>, pub after_name: Option<String>, pub limit: Option<usize> }`.
  - `SchedulePage`: `{ pub schedules: Vec<Schedule>, pub next_after_name: Option<String> }`.
  - `TickSchedulesReport`:
    - `pub fired_promise_ids: Vec<PromiseId>`
    - `pub skipped_schedule_ids: Vec<ScheduleId>`
    - `pub cancelled_promise_ids: Vec<PromiseId>`
    - `pub ready_delayed_promises: Vec<PromiseId>`
    - `pub next_wake_at: Option<u64>`

Add these `PromiseStoreError` variants in `error.rs`:
- `NotReadyYet { start_at: u64 }`
- `InvalidSchedule { reason: String }`
- `ScheduleNotFound(ScheduleId)`
- `UnauthorizedScheduleAction`

#### 2.4 Deterministic zero-duplicate firing and `tick_schedules`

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
*Caption: `tick_schedules` runs under one store write lock, uses internal create and cancel helpers without forging signatures, spawns idempotent `sched-` tasks, and returns `next_wake_at`.*

Deterministic task creation rules:
- `tick_schedules()` executes inside each `PromiseStore` under one `write_lock` (or database write transaction) using internal create and cancel helpers. It never forges a `SignedRequest`.
- Each fire slot at `fire_ts` creates a root task with:
  - `unique_name = format!("sched-{unique_name}-{fire_ts}")` (hyphen-separated, all lowercase, passing `PromiseName::parse` as a valid root segment).
  - `start_at = None` (immediately claimable at `fire_ts <= now`).
  - `deadline = fire_ts.saturating_add(schedule.promise_timeout_ms)`.
  - `action_name`, `version`, `data`, `data_hash`, `metadata`, and `requester_identity` copied from the `Schedule`.
- The `Created` audit event for each fired task records `details` containing `schedule_id` and `fire_ts`.
- When `OverlapPolicy::CancelPrevious` cancels a pending previous promise, the `Cancelled` audit event records `details` containing `schedule_id`, `fire_ts`, and `reason: "overlap_cancel_previous"`.
- Because task creation is idempotent by `unique_name`, two racing `tick_schedules()` calls or duplicate Durable Object (DO) alarms produce one task and zero duplicate promises.
- When the internal create helper finds an existing record for `sched-{unique_name}-{fire_ts}`, the tick does not double-count or fail.
- `ready_delayed_promises` lists `Pending` task-backed promises whose `start_at.is_some_and(|t| t <= now)` so hosts can notify matching workers when delayed tasks become claimable.
- `next_wake_at` equals the minimum of:
  - the earliest `next_run_at` among all `Active` schedules where `next_run_at.is_some()`, and
  - the earliest `start_at` among all `Pending` task-backed promises where `start_at > Some(now)`.
  If neither exists, `next_wake_at` is `None`.

#### 2.5 Authorization and lifecycle rules for Schedule CRUD

- `create_schedule(SignedRequest<CreateScheduleRequest>)`:
  - Verifies signature, validates `unique_name` (valid `NameSegment`, does not start with `sched-` or `task`, and `format!("sched-{unique_name}-{}", u64::MAX).len() <= name_limits.max_segment_bytes`), parses `CronSchedule::parse(&req.cron, &req.timezone)`, and checks `0 < req.promise_timeout_ms <= config.max_deadline_duration_ms`. Any validation failure returns `Err(PromiseStoreError::InvalidSchedule { reason })`.
  - Computes `next_run_at = Some(cron.next_after_ms(now)?)`.
  - If a schedule with the same `unique_name` exists with identical parameters and `requester_identity` (and is not `Deleted`), returns `Ok(CreateScheduleOutcome::Existing(schedule))`.
  - If parameters or `requester_identity` differ (or the existing schedule is `Deleted`), returns `Err(PromiseStoreError::ParameterConflict)`.
- `pause_schedule(SignedRequest<PauseScheduleRequest>)`:
  - Verifies signature, looks up `schedule_id` (returning `Err(PromiseStoreError::ScheduleNotFound(id))` if absent), and checks `signer == schedule.requester_identity` (otherwise `Err(PromiseStoreError::UnauthorizedScheduleAction)`).
  - Rejects `Deleted` schedules with `Err(PromiseStoreError::InvalidSchedule { reason })`.
  - Sets `status = ScheduleStatus::Paused`, `next_run_at = None`, and `updated_at = now`. Pausing an already-paused schedule is idempotent and returns the schedule.
- `resume_schedule(SignedRequest<ResumeScheduleRequest>)`:
  - Verifies signature, looks up `schedule_id`, and checks `signer == schedule.requester_identity` (otherwise `Err(PromiseStoreError::UnauthorizedScheduleAction)`).
  - Rejects `Deleted` schedules with `Err(PromiseStoreError::InvalidSchedule { reason })`.
  - Recomputes `next_run_at = Some(cron.next_after_ms(now)?)` from the current injected `Clock` (never fires old paused slots), sets `status = ScheduleStatus::Active`, and sets `updated_at = now`.
- `delete_schedule(SignedRequest<DeleteScheduleRequest>)`:
  - Verifies signature, looks up `schedule_id`, and checks `signer == schedule.requester_identity` (otherwise `Err(PromiseStoreError::UnauthorizedScheduleAction)`).
  - Performs a soft delete: sets `status = ScheduleStatus::Deleted`, `next_run_at = None`, and `updated_at = now`. Existing spawned promises and audit events stay intact.
- `list_schedules(ScheduleListQuery)`:
  - Filters by optional `status` and optional `after_name` (`unique_name > after_name`, lowercase normalized).
  - Orders by `unique_name ASC`.
  - Clamps `limit` to `config.max_schedule_page_size`; `limit == Some(0)` returns an empty `SchedulePage { schedules: Vec::new(), next_after_name: None }`.

---

### 3. Structured Query Language (SQL) schema and backend separation

Update both `0001_setup_tables.sql` files in place. Do not add a `0002` migration file.
Keep `SqlitePromiseStore` (`backends/foundation_db/src/stores/durable_promises/sqlite/store.rs`) and `PostgresPromiseStore` (`backends/foundation_db/src/stores/durable_promises/postgres/store.rs`) strictly separate with zero SQL strings in `backends/foundation_db/src/stores/durable_promises/shared/`.

#### 3.1 SQLite (`sqlite/migrations/durable_promises_sqlite/0001_setup_tables.sql`)

Add `start_at BIGINT` to `durable_promises` and add:

```sql
CREATE INDEX IF NOT EXISTS idx_durable_promises_start_at
    ON durable_promises(status, start_at);

CREATE TABLE IF NOT EXISTS durable_schedules (
    id                 TEXT PRIMARY KEY,
    unique_name        TEXT NOT NULL UNIQUE,
    cron               TEXT NOT NULL,
    timezone           TEXT NOT NULL,
    action_name        TEXT NOT NULL,
    version            TEXT NOT NULL,
    data               TEXT NOT NULL,
    data_blob          BLOB,
    data_hash          TEXT NOT NULL,
    metadata           TEXT NOT NULL,
    promise_timeout_ms BIGINT NOT NULL,
    overlap_policy     TEXT NOT NULL,
    misfire_policy     TEXT NOT NULL,
    status             TEXT NOT NULL,
    next_run_at        BIGINT,
    last_run_at        BIGINT,
    last_promise_id    TEXT,
    requester_identity TEXT NOT NULL,
    created_at         BIGINT NOT NULL,
    updated_at         BIGINT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_durable_schedules_due
    ON durable_schedules(status, next_run_at);
```

#### 3.2 PostgreSQL (`postgres/migrations/durable_promises_postgres/0001_setup_tables.sql`)

Add `start_at BIGINT` to `durable_promises` and add:

```sql
CREATE INDEX IF NOT EXISTS idx_durable_promises_start_at
    ON durable_promises(status, start_at);

CREATE TABLE IF NOT EXISTS durable_schedules (
    id                 TEXT PRIMARY KEY,
    unique_name        TEXT NOT NULL UNIQUE,
    cron               TEXT NOT NULL,
    timezone           TEXT NOT NULL,
    action_name        TEXT NOT NULL,
    version            TEXT NOT NULL,
    data               JSONB NOT NULL,
    data_blob          BYTEA,
    data_hash          TEXT NOT NULL,
    metadata           JSONB NOT NULL,
    promise_timeout_ms BIGINT NOT NULL,
    overlap_policy     TEXT NOT NULL,
    misfire_policy     JSONB NOT NULL,
    status             TEXT NOT NULL,
    next_run_at        BIGINT,
    last_run_at        BIGINT,
    last_promise_id    TEXT,
    requester_identity TEXT NOT NULL,
    created_at         BIGINT NOT NULL,
    updated_at         BIGINT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_durable_schedules_due
    ON durable_schedules(status, next_run_at);
```

---

### 4. Protocol Buffers (Protobuf), ConnectRPC, HTTP/JSON, and Client layers

#### 4.1 `PromiseStore`, `PromiseTransport`, and `DurableTaskClient`

Add these 8 methods to `PromiseStore`, `PromiseTransport` (with forwarding in `LocalStoreTransport` and `RemotePromiseTransport`), and `DurableTaskClient`:
- `create_schedule`
- `get_schedule_by_id`
- `get_schedule_by_name`
- `pause_schedule`
- `resume_schedule`
- `delete_schedule`
- `list_schedules`
- `tick_schedules`

#### 4.2 `proto/ewe/promise/v1/promise.proto` and `PromiseRpcService`

Extend `CreatePromiseRequest`, `CreateTaskRequest`, and `Promise` messages with `optional uint64 start_at`.
Extend `PromiseErrorDetail` with `optional uint64 start_at` for lossless `NotReadyYet { start_at }` round-tripping.
Add these unary Remote Procedure Call (RPC) methods to `service PromiseService`:
- `CreateSchedule`
- `GetScheduleById` (`NO_SIDE_EFFECTS`)
- `GetScheduleByName` (`NO_SIDE_EFFECTS`)
- `PauseSchedule`
- `ResumeSchedule`
- `DeleteSchedule`
- `ListSchedules` (`NO_SIDE_EFFECTS`)
- `TickSchedules`

#### 4.3 Plain Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON) routes

Add these routes in `backends/foundation_promise/src/http/mod.rs`:
- `POST /v1/schedules` -> `create_schedule`
- `GET /v1/schedules` -> `list_schedules` (query params `status`, `after_name`, `limit`)
- `GET /v1/schedules/by-name/:unique_name` -> `get_schedule_by_name`
- `GET /v1/schedules/:id` -> `get_schedule_by_id`
- `POST /v1/schedules/:id/pause` -> `pause_schedule`
- `POST /v1/schedules/:id/resume` -> `resume_schedule`
- `POST /v1/schedules/:id/delete` -> `delete_schedule`
- `POST /v1/schedules/tick` -> `tick_schedules`

---

### 5. Host schedulers: Durable Object `alarm()` and Native Valtron `TaskIterator`

#### 5.1 Cloudflare `PromiseServerDo` (`backends/foundation_promise/src/worker/mod.rs` and `examples/cf-promise/src/durable.rs`)

- After `create_task` (when `start_at.is_some_and(|t| t > now)`), `create_schedule`, or `resume_schedule` succeeds, arm the Durable Object alarm using the absolute UTC millisecond timestamp via `worker::ScheduledTime::new(js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ts as f64)))` (never pass a relative `i64` millisecond offset).
- Implement `alarm(&self)` on `PromiseServerDo` in both `backends/foundation_promise/src/worker/mod.rs` and `examples/cf-promise/src/durable.rs`:
  1. Call `server.tick_schedules().await` to fire due cron schedules, collect newly ready delayed tasks, and compute `next_wake_at`.
  2. Notify registered workers through `StubWorkerNotifier` for `report.fired_promise_ids` and `report.ready_delayed_promises`.
  3. If `report.next_wake_at` is `Some(ts)`, arm `state.storage().set_alarm(worker::ScheduledTime::new(js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ts as f64))))` so the Durable Object (DO) sleeps with zero idle CPU or memory usage until the exact next wake time.

#### 5.2 Native `PromiseNativeServer` (`backends/foundation_promise/src/native/mod.rs`)

- Provide an optional Valtron `TaskIterator` named `PromiseSchedulerTask<S: PromiseStore>` with zero `loop` constructs and zero `std::thread::sleep` calls.
- Each `next()` step checks the injected `Clock`, runs `tick_schedules()` when due, notifies registered workers for `fired_promise_ids` and `ready_delayed_promises`, and returns `TaskStatus::Delayed(delay)` derived from `next_wake_at.saturating_sub(now)` (or a configurable idle interval `PromiseServerConfig::scheduler_idle_poll_ms`, default `1_000` milliseconds, when `next_wake_at` is `None`).
- When a `ShutdownSignal` fires, `PromiseSchedulerTask` returns `None` cleanly.

## Scenarios

```gherkin
Feature: Delayed promises and recurring cron schedules

  Rule: Delayed promises measure deadlines from effective_start and gate claiming until start_at

    Scenario: Delayed task allows a 24-hour deadline measured from start_at 48 hours in the future
      Given a PromiseStore with default max_deadline_duration_ms of 24 hours and a simulated Clock at T0
      When a requester creates task "delayed-ok" with start_at at T0 + 48 hours and deadline at T0 + 48 hours + 24 hours
      Then the store returns Created with start_at equal to T0 + 48 hours
      When a requester creates task "delayed-too-long" with start_at at T0 + 48 hours and deadline at T0 + 48 hours + 24 hours + 1 ms
      Then the store returns Err(InvalidDeadline)
      When a requester creates task "delayed-bad-window" with start_at at T0 + 48 hours and deadline at T0 + 48 hours
      Then the store returns Err(InvalidDeadline)

    Scenario: poll_pending_task skips future tasks and lock_task returns NotReadyYet until start_at
      Given a created delayed task "delayed-gate" with start_at at T0 + 60 seconds and deadline at T0 + 120 seconds
      When a worker calls poll_pending_task at T0
      Then poll_pending_task returns None
      When the worker calls lock_task for "delayed-gate" at T0
      Then lock_task returns Err(NotReadyYet { start_at: T0 + 60 seconds }) and writes zero audit rows
      When the simulated Clock advances to T0 + 60 seconds
      Then poll_pending_task returns "delayed-gate" and lock_task succeeds

    Scenario: Idempotency checks start_at and rejects mismatched start_at with ParameterConflict
      Given a created delayed task "delayed-idem" with start_at at T0 + 60 seconds
      When a requester replays "delayed-idem" with the same start_at
      Then the store returns Existing
      When a requester replays "delayed-idem" with a different start_at
      Then the store returns Err(ParameterConflict)

    Scenario: Builders support with_start_at and with_delay_ms across root and child tasks
      Given a DurableTaskClient backed by a PromiseStore with an injected simulated Clock at T0
      When the client schedules a task using with_delay_ms(30_000) and a child task using with_start_at(T0 + 45_000)
      Then the stored root promise has start_at equal to T0 + 30_000 and the child promise has start_at equal to T0 + 45_000

  Rule: The pure-Rust cron engine in foundation_compact evaluates 5-field, 6-field, macro, offset, and IANA timezone expressions deterministically

    Scenario: 5-field, 6-field, and macro cron expressions compute exact next UTC fire timestamps
      Given the CronSchedule parser with zero global clock access
      When parsing "*/15 * * * *" in "UTC", "30 */5 * * * *" in "+02:00", and "@daily" in "UTC"
      Then next_after_ms returns the exact matching UTC unix millisecond timestamps for every expression

    Scenario: IANA timezone handles Daylight Saving Time spring-forward gap and fall-back overlap deterministically
      Given CronSchedule "30 2 * * *" in "America/New_York" across spring-forward and "30 1 * * *" in "America/New_York" across fall-back
      When next_after_ms evaluates immediately before the spring-forward gap
      Then the engine skips the non-existent 02:30 local wall time and returns the next valid 02:30 local day
      When next_after_ms evaluates immediately before the fall-back overlap
      Then the engine returns the earliest UTC instant for 01:30 EDT and advances past the repeated 01:30 EST hour without firing twice

  Rule: OverlapPolicy controls behavior when the previous scheduled promise is still Pending

    Scenario: OverlapPolicy Skip skips firing while the previous promise stays Pending
      Given an Active schedule "ov-skip" with OverlapPolicy::Skip whose first fired promise is still Pending
      When the simulated Clock advances to the second slot and tick_schedules runs
      Then tick_schedules spawns zero new tasks, includes the schedule ID in skipped_schedule_ids, and advances next_run_at

    Scenario: OverlapPolicy Allow spawns a concurrent task while the previous promise stays Pending
      Given an Active schedule "ov-allow" with OverlapPolicy::Allow whose first fired promise is still Pending
      When the simulated Clock advances to the second slot and tick_schedules runs
      Then tick_schedules spawns a second task while the first promise remains Pending

    Scenario: OverlapPolicy CancelPrevious cancels the pending previous promise before spawning the new run
      Given an Active schedule "ov-cancel" with OverlapPolicy::CancelPrevious whose first fired promise is still Pending
      When the simulated Clock advances to the second slot and tick_schedules runs
      Then the first promise transitions to RejectedCancelled with audit detail reason "overlap_cancel_previous" and tick_schedules spawns the second task

  Rule: MisfirePolicy controls how missed slots fire when the clock jumps across multiple intervals

    Scenario: MisfirePolicy FireOnce fires only the latest missed slot and advances to the next future slot
      Given an Active every-minute schedule "mf-once" created at T0 with MisfirePolicy::FireOnce
      When the simulated Clock jumps forward by 5 minutes and tick_schedules runs
      Then tick_schedules spawns exactly 1 task for the T0 + 5m slot and sets next_run_at to T0 + 6m

    Scenario: MisfirePolicy SkipMissed spawns zero tasks and advances to the next future slot
      Given an Active every-minute schedule "mf-skip" created at T0 with MisfirePolicy::SkipMissed
      When the simulated Clock jumps forward by 5 minutes and tick_schedules runs
      Then tick_schedules spawns 0 tasks and sets next_run_at to T0 + 6m

    Scenario: MisfirePolicy CatchUp fires missed slots in chronological order bounded by max_schedule_catch_up_runs
      Given a store with max_schedule_catch_up_runs equal to 3 and an Active every-minute schedule "mf-catchup" with MisfirePolicy::CatchUp { max_runs: 10 }
      When the simulated Clock jumps forward by 5 minutes and tick_schedules runs
      Then tick_schedules spawns exactly 3 tasks in strict chronological order and sets next_run_at to T0 + 6m

  Rule: Schedule CRUD enforces owner authorization, soft delete, idempotency, and zero-duplicate racing ticks

    Scenario: Only the schedule requester can pause, resume, or soft-delete a schedule
      Given a schedule "auth-sched" created by Requester 1
      When Requester 2 attempts pause_schedule, resume_schedule, or delete_schedule
      Then the store returns Err(UnauthorizedScheduleAction)
      When Requester 1 pauses and later resumes "auth-sched" after 3 minutes pass
      Then pause clears next_run_at and resume recomputes next_run_at strictly after the current clock without firing paused slots
      When Requester 1 deletes "auth-sched"
      Then status becomes Deleted, next_run_at becomes None, and further pause or resume calls return Err(InvalidSchedule)

    Scenario: Racing tick_schedules calls never create duplicate promises for the same fire slot
      Given an Active schedule "race-sched" due at fire_ts
      When two concurrent or back-to-back tick_schedules calls evaluate the same fire_ts
      Then the store contains exactly one promise named "sched-race-sched-{fire_ts}"

    Scenario: next_wake_at returns the minimum of active schedule next_run_at and pending delayed task start_at
      Given an Active schedule due at T0 + 120s and a pending delayed task with start_at at T0 + 45s
      When tick_schedules runs at T0
      Then report.next_wake_at equals Some(T0 + 45s)
      When the clock advances to T0 + 45s and tick_schedules runs
      Then report.ready_delayed_promises contains the delayed task and report.next_wake_at equals Some(T0 + 120s)

  Rule: ConnectRPC, HTTP/JSON, and SQL drivers enforce identical delayed promise and schedule semantics

    Scenario: ConnectRPC and plain HTTP/JSON round-trip delayed tasks and schedule CRUD end-to-end
      Given a PromiseServer exposed over ConnectRPC and plain HTTP/JSON
      When a client creates a delayed task, creates a schedule, looks up by name and ID, lists, pauses, resumes, ticks, and deletes it over both transports
      Then all fields, NotReadyYet error details, fired promise IDs, ready delayed promises, and next_wake_at values round-trip losslessly

    Scenario: SQLite and PostgreSQL backends pass the shared define_driver_suite! verification
      Given SqlitePromiseStore and PostgresPromiseStore wired into define_driver_suite!
      When the delayed promise and recurring schedule driver suite runs against both SQL backends
      Then every delayed start_at, NotReadyYet, schedule CRUD, overlap, misfire, and next_wake_at assertion passes identically
```

## Scope

This feature owns:
- Pure-Rust deterministic cron parser and timezone evaluator in `backends/foundation_compact/src/cron/mod.rs` (backed by `jiff` + `jiff-tzdb`, feature `cron`)
- `start_at` fields, builders, `NotReadyYet`, and effective-start deadline validation in `backends/foundation_core/src/durable/promises/shared/`
- Schedule types, `PromiseConfig::max_schedule_catch_up_runs`, `PromiseConfig::max_schedule_page_size`, `PromiseStore`, `PromiseTransport`, `MemoryPromiseStore`, and `DurableTaskClient` methods in `backends/foundation_core/src/durable/promises/shared/`
- In-place `0001_setup_tables.sql` updates and separate `SqlitePromiseStore` (`sqlite/store.rs`) and `PostgresPromiseStore` (`postgres/store.rs`) implementations in `backends/foundation_db/src/stores/durable_promises/`
- `promise.proto`, `PromiseServer`, `PromiseRpcService`, plain HTTP/JSON routes, `RemotePromiseTransport`, `PromiseSchedulerTask`, and `PromiseServerDo::alarm()` in `backends/foundation_promise/` and `examples/cf-promise/src/durable.rs`
- Unit tests in `backends/foundation_compact/tests/cron_tests.rs`, strict spec-by-example acceptance tests in `backends/foundation_core/tests/promises/acceptance/schedules.rs`, SQL driver tests in `backends/foundation_db/tests/sql_promise_store_tests.rs`, and server transport/scheduler tests in `backends/foundation_promise/tests/promise_server/`

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Effective Start Ceiling | Every promise deadline satisfies `deadline <= start_at.unwrap_or(now) + config.max_deadline_duration_ms`, and delayed tasks require `deadline > start_at`. |
| L2 | Claim Gating | Neither `poll_pending_task` nor `lock_task` claims a task while `start_at > now`; early `lock_task` returns `NotReadyYet { start_at }` with zero audit rows. |
| L3 | Zero Global Time | The cron engine, schedule evaluator, and host schedulers read time exclusively from the injected `Clock`, never from `SystemTime::now()`. |
| L4 | Zero-Duplicate Firing | Every scheduled run uses deterministic root name `sched-{unique_name}-{fire_ts}`, so racing ticks or duplicate alarms never spawn duplicate tasks. |
| L5 | Backend Separation | `SqlitePromiseStore` and `PostgresPromiseStore` own their own SQL queries separately; `backends/foundation_db/src/stores/durable_promises/shared/` contains zero SQL. |
| L6 | Bounded Configuration | Catch-up bursts, page sizes, deadlines, and scheduler idle intervals come from `PromiseConfig` and `PromiseServerConfig`, never hard-coded constants. |
| L7 | Owner Authorization | Only the recorded `requester_identity` can pause, resume, or soft-delete a schedule; soft delete preserves all historical promises and audit events. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | `ScheduleId` is a deterministic `UuidV8` derived from lowercase `unique_name` via BLAKE3 with no global randomness. |
| I2 | `Paused` and `Deleted` schedules always have `next_run_at == None` and never fire during `tick_schedules`. |
| I3 | `tick_schedules().next_wake_at` is always the exact minimum of upcoming active schedule `next_run_at` values and pending future task `start_at` values. |
| I4 | `PromiseSchedulerTask` implements Valtron `TaskIterator` using `TaskStatus::Delayed` with zero `loop` constructs and zero `std::thread::sleep` calls. |
| I5 | Every acceptance test lives under `tests/` with zero inline `#[cfg(test)]` modules in source files. |
