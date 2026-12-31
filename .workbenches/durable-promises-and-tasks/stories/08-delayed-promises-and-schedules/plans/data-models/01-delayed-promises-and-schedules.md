# Data models for Delayed promises and recurring cron schedules

Feature: [01-delayed-promises-and-schedules.md](../../features/01-delayed-promises-and-schedules.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| `Promise` (extended with `start_at`) | Durable asynchronous operation with optional future claim gate | `PromiseStore` (`foundation_core`) | Effective start ceiling, claim gating, idempotency |
| `ScheduleId` | Deterministic version eight universally unique identifier (UUIDv8) seeded from `"durable_schedule:v1"` and lowercase `unique_name` | `foundation_compact::uuid::UuidV8` | Deterministic schedule identifier invariant |
| `Schedule` | Durable recurring cron definition and firing cursor | `PromiseStore` (`foundation_core`) | Schedule CRUD, overlap, misfire, zero-duplicate firing |
| `ScheduleStatus` | Lifecycle state (`Active`, `Paused`, `Deleted`) | `foundation_core` | Paused and deleted schedule invariant |
| `OverlapPolicy` | Behavior when `last_promise_id` is still `Pending` (`Skip`, `Allow`, `CancelPrevious`) | `foundation_core` | Overlap policy scenarios |
| `MisfirePolicy` | Behavior for missed fire slots (`FireOnce`, `SkipMissed`, `CatchUp { max_runs }`) | `foundation_core` | Misfire policy scenarios |
| `TickSchedulesReport` | Summary of fired, skipped, cancelled, ready delayed promises, and `next_wake_at` | `PromiseStore::tick_schedules` | Next wakeup calculation invariant |
| `CronExpression` / `CronSchedule` / `CronTimezone` | Pure-Rust deterministic cron parser and timezone evaluator | `foundation_compact::cron` | Cron syntax and Daylight Saving Time (DST) scenarios |
| `PromiseConfig` (extended) | Configurable `max_schedule_catch_up_runs` and `max_schedule_page_size` bounds | Host / caller configuration | Bounded configuration law |
| `PromiseStoreError` (extended) | Typed errors `NotReadyYet`, `InvalidSchedule`, `ScheduleNotFound`, `UnauthorizedScheduleAction` | `foundation_core` | Claim gating and owner authorization |

## Model definition for `Promise` (`start_at` extension)

Add `pub start_at: Option<u64>` (Coordinated Universal Time (UTC) unix milliseconds) to `CreatePromiseRequest`, `CreateTaskRequest`, `Promise`, `PromiseHandle`, `ExecutionBuilder`, `RemoteScheduleBuilder`, `ChildExecutionBuilder`, `ChildScheduleBuilder`, and `ChildTaskBuilder`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `start_at` | Optional UTC unix millisecond timestamp when task becomes claimable | `Option<u64>` | No | `None` | Included in `CanonicalSigningPayload` and idempotency check (`ParameterConflict` on mismatch) |

Effective-start deadline rules (where `effective_start = start_at.unwrap_or(now)`):
- `deadline <= effective_start.saturating_add(config.max_deadline_duration_ms)`; otherwise return `Err(PromiseStoreError::InvalidDeadline)`.
- For a task-backed delayed promise (`start_at.is_some()` and `start_at > Some(now)`), `deadline > effective_start`; otherwise return `Err(PromiseStoreError::InvalidDeadline)`.
- For an immediate task (`start_at` is `None` or `start_at <= Some(now)`), `deadline <= now` returns `Err(PromiseStoreError::PastDeadline)`.
- Non-detached child deadline expansion respects `COALESCE(start_at, created_at) + config.max_deadline_duration_ms` on each waiting ancestor.

Valid example: `start_at = Some(T0 + 48h)`, `deadline = T0 + 48h + 24h` with default 24-hour ceiling -> stored as `Pending` with `start_at = Some(T0 + 48h)`.
Rejected example: `start_at = Some(T0 + 48h)`, `deadline = T0 + 48h` -> returns `Err(PromiseStoreError::InvalidDeadline)` with no state mutation.

## Model definition for `Schedule`

Identity: `id: ScheduleId` (`UuidV8::from_blake3_seed` over domain tag `"durable_schedule:v1"` and normalized lowercase `unique_name` bytes) and unique lowercase `unique_name`.
Lifetime: created once by `create_schedule`, transitions between `Active` and `Paused`, soft-deleted into `Deleted` (retaining historical promises and audit rows).
Operations: `create_schedule`, `get_schedule_by_id`, `get_schedule_by_name`, `list_schedules`, `pause_schedule`, `resume_schedule`, `delete_schedule`, `tick_schedules`.

| Field | Meaning | Type and allowed values | Required | Default if absent | Validation or failure |
| --- | --- | --- | --- | --- | --- |
| `id` | Deterministic schedule identifier | `ScheduleId(UuidV8)` | Derived | Derived from `unique_name` | Matches lowercase `unique_name` |
| `unique_name` | Normalized lowercase schedule name | `String` (valid root `NameSegment`, not starting with `sched-` or `task`) | Yes | None | `format!("sched-{unique_name}-{}", u64::MAX).len() <= name_limits.max_segment_bytes`; else `InvalidSchedule` |
| `cron` | 5-field, 6-field, or macro cron expression | `String` | Yes | None | Must pass `CronSchedule::parse`; else `InvalidSchedule` |
| `timezone` | `"UTC"`, fixed offset `±HH:MM`, or IANA timezone name | `String` | No (builder default `"UTC"`) | `"UTC"` | Must pass `CronSchedule::parse`; else `InvalidSchedule` |
| `action_name` | Target action name for spawned tasks | `String` | Yes | None | Validated like task `action_name` |
| `version` | Target action version for spawned tasks | `String` | Yes | None | Validated like task `version` |
| `data` | Input payload copied to each spawned task | `PromisePayload` | Yes | None | Respects `max_data_bytes` |
| `data_hash` | Server-computed BLAKE3 digest of `data` | `[u8; 32]` | Derived | `BLAKE3(data)` | Compared on idempotent `create_schedule` |
| `metadata` | Structured key-value metadata copied to spawned tasks | `BTreeMap<String, String>` | No | Empty map | Respects `max_metadata_bytes` |
| `promise_timeout_ms` | Lifetime of each spawned promise from `fire_ts` | `u64` | Yes | None | Must satisfy `0 < promise_timeout_ms <= config.max_deadline_duration_ms`; else `InvalidSchedule` |
| `overlap_policy` | Action when `last_promise_id` is still `Pending` | `OverlapPolicy` (`Skip`, `Allow`, `CancelPrevious`) | No | `OverlapPolicy::Skip` | Serialized in `snake_case` |
| `misfire_policy` | Action for missed fire slots | `MisfirePolicy` (`FireOnce`, `SkipMissed`, `CatchUp { max_runs: u32 }`) | No | `MisfirePolicy::FireOnce` | Tagged `#[serde(tag = "kind", rename_all = "snake_case")]` |
| `status` | Lifecycle status | `ScheduleStatus` (`Active`, `Paused`, `Deleted`) | Derived | `ScheduleStatus::Active` | `Paused` and `Deleted` force `next_run_at == None` |
| `next_run_at` | Next UTC millisecond fire timestamp | `Option<u64>` | Derived | `Some(cron.next_after_ms(now)?)` | `None` when `Paused` or `Deleted` |
| `last_run_at` | Last fired UTC millisecond timestamp | `Option<u64>` | Derived | `None` | Updated on each fired slot |
| `last_promise_id` | Most recent promise spawned by this schedule | `Option<PromiseId>` | Derived | `None` | Checked by `OverlapPolicy` |
| `requester_identity` | Verified public key of schedule owner | `ActorPublicKey` | Yes | None | Required to match signer on pause, resume, delete (`UnauthorizedScheduleAction`) |
| `created_at` | Creation UTC unix milliseconds | `u64` | Derived | `now` | Immutable |
| `updated_at` | Last mutation UTC unix milliseconds | `u64` | Derived | `now` | Updated on pause, resume, delete, tick |

## Model definition for Schedule request, query, and report types

- `CreateScheduleRequest`: `unique_name`, `cron`, `timezone`, `action_name`, `version`, `data`, `metadata`, `promise_timeout_ms`, `overlap_policy`, `misfire_policy`. Canonical signing tag: `"create_schedule:v1"`.
- `CreateScheduleOutcome`: `Created(Schedule)` | `Existing(Schedule)`.
- `PauseScheduleRequest`: `{ pub schedule_id: ScheduleId }`. Canonical signing tag: `"pause_schedule:v1"`.
- `ResumeScheduleRequest`: `{ pub schedule_id: ScheduleId }`. Canonical signing tag: `"resume_schedule:v1"`.
- `DeleteScheduleRequest`: `{ pub schedule_id: ScheduleId }`. Canonical signing tag: `"delete_schedule:v1"`.
- `ScheduleListQuery`: `{ pub status: Option<ScheduleStatus>, pub after_name: Option<String>, pub limit: Option<usize> }`. Orders by `unique_name ASC`; `limit == Some(0)` returns an empty page.
- `SchedulePage`: `{ pub schedules: Vec<Schedule>, pub next_after_name: Option<String> }`.
- `TickSchedulesReport`: `{ pub fired_promise_ids: Vec<PromiseId>, pub skipped_schedule_ids: Vec<ScheduleId>, pub cancelled_promise_ids: Vec<PromiseId>, pub ready_delayed_promises: Vec<PromiseId>, pub next_wake_at: Option<u64> }`.

## Model definition for `PromiseConfig` additions and errors

| Field | Meaning | Type | Required | Default | Validation |
| --- | --- | --- | --- | --- | --- |
| `max_schedule_catch_up_runs` | Upper cap on catch-up runs per schedule per tick | `u32` | No | `10` | Bounds `MisfirePolicy::CatchUp { max_runs }` |
| `max_schedule_page_size` | Maximum schedules returned per `list_schedules` page | `usize` | No | `100` | Matches `max_audit_page_size` |

New `PromiseStoreError` variants:
- `NotReadyYet { start_at: u64 }` — returned when `lock_task` targets a task with `start_at > now`, writing zero audit rows.
- `InvalidSchedule { reason: String }` — returned on invalid cron, timezone, name, timeout, or pause/resume on a `Deleted` schedule.
- `ScheduleNotFound(ScheduleId)` — returned when a schedule ID does not exist.
- `UnauthorizedScheduleAction` — returned when a non-owner attempts pause, resume, or delete.

## Relationships and model diagram

```mermaid
erDiagram
    Schedule ||--o{ Promise : "spawns sched-{name}-{fire_ts}"
    Schedule }o--o| Promise : "tracks last_promise_id"
```

- Each `Schedule` spawns zero or more root `Promise` records with deterministic name `sched-{unique_name}-{fire_ts}`.
- `Schedule.last_promise_id` points to the latest spawned `Promise` for `OverlapPolicy` checks.
- Soft-deleting a `Schedule` leaves all spawned `Promise` records and audit events intact.

## State transitions

### Delayed task claim gate

```mermaid
stateDiagram-v2
    [*] --> ScheduledFuture: "create_task (start_at > now)"
    ScheduledFuture --> ScheduledFuture: "lock_task -> Err(NotReadyYet)"
    ScheduledFuture --> Claimable: "clock reaches start_at"
    Claimable --> Locked: "lock_task succeeds"
    Locked --> Settled: "settle_task"
```

### Schedule lifecycle

```mermaid
stateDiagram-v2
    [*] --> Active: "create_schedule (next_run_at = Some)"
    Active --> Paused: "pause_schedule (next_run_at = None)"
    Paused --> Paused: "pause_schedule (idempotent)"
    Paused --> Active: "resume_schedule (next_run_at = next_after_ms(now))"
    Active --> Deleted: "delete_schedule (next_run_at = None)"
    Paused --> Deleted: "delete_schedule (next_run_at = None)"
```

## Compatibility requirements

- Adding `start_at: Option<u64>` preserves existing immediate promise and task behavior when `start_at` is `None`.
- Later stories add optional `retry_policy`, `quarantine_policy`, `ancestry_group_id`, `calendar`, and `holiday_policy` fields to `Schedule` additively.

## Owner approval

- Status: Approved (migrated from Story 08 approved specification).
