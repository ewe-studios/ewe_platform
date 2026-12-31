# Plan for Cron holiday calendars, exclusion dates, and active windows

Feature: [01-cron-calendars-and-windows.md](../../../features/01-cron-calendars-and-windows.md).
Data model plan: [01-cron-calendars-and-windows.md](../../data-models/01-cron-calendars-and-windows.md).
Database plan: [01-cron-calendars-and-windows.md](../../db/01-cron-calendars-and-windows.md).

## Scope

This plan covers Story 12 (`12-cron-calendars-and-windows`), Feature 01 (`01-cron-calendars-and-windows`).

Affected crates:
- `backends/foundation_compact`: `src/cron/calendar.rs`, `src/cron/mod.rs` (aliasing `jiff::civil::Weekday as JiffWeekday`), and `tests/cron_calendar_tests.rs`.
- `backends/foundation_core`: re-exports, `PromiseConfig` calendar limits, `CreateScheduleRequest` / `Schedule` fields and signing, `MemoryPromiseStore` validation/ticking/misfire updates, and acceptance tests.
- `backends/foundation_db`: enable `foundation_compact/serde`, in-place `0001_setup_tables.sql` updates, pure helpers in `shared/helpers.rs`, separate SQLite and PostgreSQL store updates, and driver tests.
- `backends/foundation_durables`: enable `foundation_compact/cron`, `promise.proto` additions, `core/codec.rs`, `core/server.rs`, `http/mod.rs`, `client/mod.rs`, and server tests.

## Outcomes

- Pure-Rust `foundation_compact::cron` evaluates `HolidayCalendar`, `HolidayPolicy`, `ObservedRule`, `HolidayRule`, `DateRange`, and built-in `us_federal()` / `uk_bank()` presets deterministically on native and `wasm32-unknown-unknown`.
- `CronSchedule::next_fire_time_with_calendar`, `next_after_ms_with_calendar`, and `fire_times_between_with_calendar` enforce bounded `max_search_days` without per-second CPU spins.
- Memory, SQLite, PostgreSQL, ConnectRPC, and plain HTTP/JSON persist, validate, sign, and round-trip calendars and holiday policies identically.

## Models and database

- Data model plan: [01-cron-calendars-and-windows.md](../../data-models/01-cron-calendars-and-windows.md).
- Database plan: [01-cron-calendars-and-windows.md](../../db/01-cron-calendars-and-windows.md).

## Agreed technical direction and governing rules

| Outcome | Decision and governing rule | Responsibility and dependency | Prohibited choice and reason | Evidence |
| --- | --- | --- | --- | --- |
| Zero name collision | Alias `jiff::civil::Weekday as JiffWeekday` in `foundation_compact/src/cron/mod.rs`. | `foundation_compact` | Prevents collision with public `cron::Weekday`. | Story 12 settled design |
| No per-second CPU spin | On non-working `Skip` jump cursor to next day `00:00:00`; on `ShiftNextBusinessDay` return `Ok(None)` immediately when no working day exists in `(date+1)..=horizon`; on `ShiftPreviousBusinessDay` jump day when `d < start_date`. | `foundation_compact::cron` | Per-second scanning over empty active windows causes CPU exhaustion. | Story 12 settled design |
| Misfire `FireOnce` termination | Break out of `FireOnce` loop when `next_after_ms_with_calendar` returns `Ok(None)` and return `Ok(vec![latest])`. | `foundation_core` and `foundation_db` | Failing on window end would drop the final valid run. | Story 12 settled design |
| Strict Protobuf codec bounds | Validate `i16::try_from`, `i8::try_from`, reject `OBSERVED_RULE_UNSPECIFIED` and `WEEKDAY_UNSPECIFIED`; map `HOLIDAY_POLICY_UNSPECIFIED` -> `Skip`. | `foundation_durables/src/promises/core/codec.rs` | Silently truncating out-of-range integers corrupts dates. | Story 12 settled design |

## Design

### 1. Bounded calendar-aware evaluation (`foundation_compact::cron`)

```mermaid
flowchart TD
    Match["Next cron civil DateTime <= horizon_date"] --> Check{"calendar.is_working_day(date)?"}
    Check -->|"Yes"| Resolve["Resolve in tz (jiff DST)"]
    Check -->|"No + Skip"| JumpDay["Jump cursor to next day 00:00:00"]
    Check -->|"No + ShiftNextBusinessDay"| ShiftFwd{"Working day in (date+1)..=horizon?"}
    ShiftFwd -->|"No"| ReturnNone["Return Ok(None) immediately"]
    ShiftFwd -->|"Yes"| Resolve
    Check -->|"No + ShiftPreviousBusinessDay"| ShiftBack{"Working day d >= start_date?"}
    ShiftBack -->|"No or d < start_date"| JumpDay
    ShiftBack -->|"Yes"| Resolve
    Resolve --> After{"Resolved UTC ms > after_ms?"}
    After -->|"Yes"| Done["Return Ok(Some(ms))"]
    After -->|"No"| Advance["Advance cursor by 1 second"]
    JumpDay --> Match
    Advance --> Match
```

Public methods on `CronSchedule`:
- `next_fire_time_with_calendar(&self, after_ms: u64, tz: &CronTimezone, calendar: &HolidayCalendar, policy: HolidayPolicy, max_search_days: u32) -> Result<Option<u64>, CronError>`
- `next_after_ms_with_calendar(&self, after_ms: u64, calendar: &HolidayCalendar, policy: HolidayPolicy, max_search_days: u32) -> Result<Option<u64>, CronError>`
- `fire_times_between_with_calendar(&self, from_exclusive_ms: u64, to_inclusive_ms: u64, calendar: &HolidayCalendar, policy: HolidayPolicy, max_search_days: u32, max_count: usize) -> Result<Vec<u64>, CronError>`

### 2. Validation and limits in `foundation_core` and `foundation_db`

In `validate_schedule_request`:
1. `cal.validate()` -> map `CronError` to `PromiseStoreError::InvalidSchedule { reason }`.
2. `cal.rules.len() > config.max_calendar_rules` -> `PromiseStoreError::LimitExceeded`.
3. `cal.active_windows.len() > config.max_calendar_active_windows` -> `PromiseStoreError::LimitExceeded`.
4. Compact JSON length `> config.max_calendar_json_bytes` -> `PromiseStoreError::LimitExceeded`.

### 3. Protocol Buffers (Protobuf), ConnectRPC, HTTP/JSON, and Client (`foundation_durables`)

In `proto/ewe/promise/v1/promise.proto`:
- Add enums `HolidayPolicy`, `ObservedRule`, `Weekday`.
- Add messages `CalendarDate`, `DateRange`, `FixedDateRule`, `NthWeekdayOfMonthRule`, `HolidayRule` (`oneof kind`), `HolidayCalendar`.
- Extend `Schedule` (`HolidayCalendar calendar = 23; HolidayPolicy holiday_policy = 24;`) and `CreateScheduleRequest` (`HolidayCalendar calendar = 15; HolidayPolicy holiday_policy = 16;`).
- `http/mod.rs`: `POST /v1/schedules` accepts optional `calendar` and `holiday_policy` (default `Skip`) and serializes both on responses.

## Code layout

- `backends/foundation_compact/src/cron/{mod.rs, calendar.rs}` and `backends/foundation_compact/tests/cron_calendar_tests.rs`
- `backends/foundation_core/src/durable/promises/shared/{mod.rs, types.rs, memory.rs}` and `backends/foundation_core/tests/promises/acceptance/cron_calendars.rs`
- `backends/foundation_db/{Cargo.toml, src/stores/durable_promises/shared/helpers.rs, src/stores/durable_promises/sqlite/..., src/stores/durable_promises/postgres/...}` and `backends/foundation_db/tests/sql_promise_store_tests.rs`
- `backends/foundation_durables/{Cargo.toml, proto/ewe/promise/v1/promise.proto, src/promises/core/codec.rs, src/promises/core/server.rs, src/promises/http/mod.rs, src/promises/client/mod.rs}` and `backends/foundation_durables/tests/promise_server/`

## Implementation steps

1. Implement `foundation_compact::cron::calendar`, `CronError::InvalidCalendar`, and calendar-aware `CronSchedule` methods; add tests in `tests/cron_calendar_tests.rs` (gating `serde_test` with `#[cfg(feature = "serde")]`) and verify Wasm builds (`cron` and `cron,serde`).
2. Add `PromiseConfig` limits, `calendar` / `holiday_policy` fields (`#[serde(default)]`), `CanonicalSigningPayload`, and `MemoryPromiseStore` updates in `foundation_core`; add `ewe_specs` acceptance tests in `tests/promises/acceptance/cron_calendars.rs`.
3. Enable `foundation_compact/serde` in `foundation_db`, update both `0001_setup_tables.sql` files, update `shared/helpers.rs`, `sqlite/store.rs`, `postgres/store.rs` (`$24::jsonb`), and `sql_promise_store_tests.rs`.
4. Enable `foundation_compact/cron` in `foundation_durables`, update `promise.proto`, regenerate bindings, update `codec.rs`, `server.rs`, `http/mod.rs`, `client/mod.rs`, and add `promise_server` acceptance tests.

## Executable specification

```text
acceptance-source: backends/foundation_core/tests/promises/acceptance/cron_calendars.rs
acceptance-package: foundation_core
acceptance-target: promises
```

## Tests and evidence

- `cargo test -p foundation_compact --features cron,serde`
- `cargo check -p foundation_compact --target wasm32-unknown-unknown --no-default-features --features cron`
- `cargo check -p foundation_compact --target wasm32-unknown-unknown --no-default-features --features cron,serde`
- `cargo test -p foundation_core --test promises`
- `cargo test -p foundation_db --test sql_promise_store_tests`
- `cargo test -p foundation_durables --test promise_server`

## Risks and rollback

- Risk: `ShiftPreviousBusinessDay` shifting before `after_ms` could re-fire an already-passed slot. Mitigation: enforce `resolved_ts > after_ms` strictly on every branch.
- Rollback: additive columns and optional Protobuf/JSON fields keep prior schedules unaffected.

## Owner approval

- Status: Approved (migrated from Story 12 approved specification).
