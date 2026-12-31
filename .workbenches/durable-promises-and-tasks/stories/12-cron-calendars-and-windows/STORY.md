# Cron holiday calendars, exclusion dates, and active windows

## Glossary

| Term | Definition |
| --- | --- |
| Active window | An inclusive date range (`DateRange`) inside which a schedule may fire. |
| Application Programming Interface (API) | A set of Rust traits, structs, and methods that callers use to interact with a subsystem. |
| Continuous Integration (CI) | The automated build, lint, and test pipeline configured in `ci/packages.toml`. |
| Coordinated Universal Time (UTC) | The global time standard used for all millisecond timestamps in cron evaluation and stores. |
| Daylight Saving Time (DST) | Seasonal clock shifts in regional timezones that skip or repeat one local hour. |
| Exclusion range | An inclusive date range (`DateRange`) during which a schedule must not fire. |
| Holiday calendar | A named set of holiday rules, optional active windows, and a weekend exclusion flag (`HolidayCalendar`). |
| Holiday policy | The rule (`HolidayPolicy`) that skips or shifts a cron match when its local date is not a working day. |
| Hypertext Transfer Protocol (HTTP) | The wire transport protocol for ConnectRPC and plain JSON routes. |
| International Organization for Standardization (ISO) | The standards body that defines the `YYYY-MM-DD` calendar date format (ISO-8601). |
| Internet Assigned Numbers Authority (IANA) | The registry that defines regional timezone names such as `America/New_York` and `Europe/London`. |
| JavaScript Object Notation (JSON) | A text data format used by plain HTTP routes, Connect JSON messages, and store columns. |
| Observed rule | A weekend shift rule (`ObservedRule`) that moves a fixed-date holiday to Friday or Monday. |
| Protocol Buffers (Protobuf) | The schema language in `promise.proto` that generates wire message structs and service traits. |
| Remote Procedure Call (RPC) | A typed network request and response exchange over Connect, gRPC, or gRPC-Web. |
| Structured Query Language (SQL) | The relational database language used separately by `SqlitePromiseStore` and `PostgresPromiseStore`. |
| WebAssembly (Wasm) | A portable compilation target (`wasm32-unknown-unknown`) verified in CI and run by browsers and Cloudflare Workers. |

## Product goals

- `../../GOAL.md`

## Context

Story 8 delivered the pure-Rust cron engine in `foundation_compact::cron` and recurring durable schedules across `foundation_core`, `foundation_db`, and `foundation_durables`.
Today, `CronSchedule` evaluates cron fields and Daylight Saving Time (DST) rules only.
Schedules cannot skip regional holidays, pause during company blackout windows, or restrict execution to active seasonal date windows.

Story 12 adds deterministic holiday calendars, exclusion dates, and active date windows directly into `foundation_compact::cron`.
Placing the calendar engine in `foundation_compact::cron` lets every crate use it with zero network input/output (I/O) and full `wasm32-unknown-unknown` compatibility.
The engine builds on `jiff`, which `foundation_compact` already bundles with its timezone database.

Story 12 then wires `HolidayCalendar` and `HolidayPolicy` through durable schedules in `foundation_core`, `foundation_db`, and `foundation_durables`.
Callers can attach a built-in preset calendar (such as `HolidayCalendar::us_federal()` or `HolidayCalendar::uk_bank()`) or a custom calendar loaded from any external feed.

```mermaid
flowchart LR
    Feed["Built-in preset or external calendar feed"] -->|"Pure data"| Cal["HolidayCalendar + HolidayPolicy (foundation_compact::cron)"]
    Cal -->|"Bounded evaluation"| Cron["CronSchedule::next_fire_time_with_calendar"]
    Cron --> Core["Schedule & MemoryPromiseStore (foundation_core)"]
    Core --> Db["SqlitePromiseStore & PostgresPromiseStore (foundation_db)"]
    Core --> Rpc["PromiseServer, promise.proto & HTTP/JSON (foundation_durables)"]
```
*Caption: `foundation_compact::cron` evaluates holiday calendars and date windows once, and durable schedules persist and expose them across all layers.*

## Rust runtime

Valtron (`#[valtron_test]`) runs native tests.
The `wasm32-unknown-unknown` target verifies pure-Rust WebAssembly (Wasm) compilation with zero global clock reads and zero network I/O.

## Owner's outcome

As an application developer, I want recurring cron schedules to obey holiday calendars, exclusion date ranges, and active date windows so business workflows run only on valid working days across every timezone and storage backend.

## Start

`foundation_compact::cron` provides `CronExpression`, `CronTimezone`, `CronSchedule`, and `CronError` backed by `jiff`.
`foundation_core` provides `Schedule`, `CreateScheduleRequest`, `OverlapPolicy`, `MisfirePolicy`, `PromiseConfig`, and `MemoryPromiseStore`.
`foundation_db` provides separate `SqlitePromiseStore` and `PostgresPromiseStore` backends with `0001_setup_tables.sql` schemas and zero Structured Query Language (SQL) in `shared/helpers.rs`.
`foundation_durables` provides `promise.proto`, `core/codec.rs`, `core/server.rs`, `http/mod.rs`, and `client/mod.rs`.

## Behaviours

- B1: `foundation_compact::cron` provides `CalendarDate`, `DateRange`, `Weekday`, `ObservedRule`, `HolidayRule`, `HolidayCalendar`, and `HolidayPolicy`.
  `CalendarDate` validates International Organization for Standardization (ISO) 8601 `YYYY-MM-DD` dates in `1..=9999` against `jiff::civil::Date`.
  Calendar types derive `serde` under the `serde` feature.
- B2: `HolidayCalendar` supports `FixedDate` (with `ObservedRule::{None, NearestWeekday, FollowingMonday}`), `NthWeekdayOfMonth`, `ExactDate`, and `DateRange` exclusion windows.
  `HolidayCalendar` also supports `active_windows: Vec<DateRange>`, `exclude_weekends: bool`, and pure-Rust presets (`us_federal()` and `uk_bank()`).
  `uk_bank()` applies independent `FollowingMonday` shifts with no two-day Boxing Day Tuesday cascade.
- B3: `CronSchedule::next_fire_time_with_calendar` evaluates `HolidayPolicy::{Skip, ShiftNextBusinessDay, ShiftPreviousBusinessDay}` deterministically within `max_search_days`.
  Only raw cron matches strictly after `after_ms` shift under `ShiftNextBusinessDay`.
  The engine preserves `jiff` DST rules, avoids per-second loops, and returns `Ok(None)` when no working day exists.
- B4: `CreateScheduleRequest` and `Schedule` in `foundation_core` add `calendar: Option<HolidayCalendar>` and `holiday_policy: HolidayPolicy`.
  Both fields use `#[serde(default)]` (default `Skip`), enter `CanonicalSigningPayload` with explicit variant tag bytes, and enter idempotency checks.
  `PromiseConfig` configures all calendar limits.
- B5: `MemoryPromiseStore`, `SqlitePromiseStore`, and `PostgresPromiseStore` persist and evaluate `calendar` and `holiday_policy` identically across schedule operations.
  In `select_misfire_slots`, `MisfirePolicy::FireOnce` breaks on `Ok(None)` and returns `Ok(vec![latest])` without error.
  `tick_schedules` sets `next_run_at` to `None` when an active window ends.
- B6: SQLite and PostgreSQL `0001_setup_tables.sql` files add `calendar_json` and `holiday_policy` in place on `durable_schedules`.
  `sqlite/store.rs` and `postgres/store.rs` stay separate with zero SQL in `shared/helpers.rs`.
  `backends/foundation_db/Cargo.toml` enables `"serde"` on `foundation_compact`, and PostgreSQL `INSERT INTO durable_schedules` casts `$24::jsonb`.
- B7: `foundation_durables` wires `HolidayCalendar` and `HolidayPolicy` through `promise.proto`, `core/codec.rs`, `core/server.rs`, `http/mod.rs`, and `client/mod.rs`.
  `core/codec.rs` validates `i16::try_from`, `i8::try_from`, and `OBSERVED_RULE_UNSPECIFIED` while preserving lossless round-trips.
- B8: Strict tests live under `tests/` in all four crates with zero inline `#[cfg(test)]` modules.
  `foundation_compact/tests/cron_calendar_tests.rs` gates `serde_test` tests on `#[cfg(feature = "serde")]`.
  WebAssembly (Wasm) checks pass on `wasm32-unknown-unknown` with `--no-default-features --features cron` and `--no-default-features --features cron,serde`.

## Checks

| Order | Check | Trigger | Purpose |
| --- | --- | --- | --- |
| 01 | 01-cron-calendars-and-windows | after-feature | Unit, driver, and strict `ewe_specs` acceptance tests pass across `foundation_compact`, `foundation_core`, `foundation_db`, and `foundation_durables`. |
| 02 | 02-story-verification | after-story | Full verification passes on macOS, Kiri Linux, and WebAssembly (Wasm) Continuous Integration (CI) targets. |

## Authority and boundaries

This story owns:
- Calendar types, rules, presets, and calendar-aware evaluation in `backends/foundation_compact/src/cron/`
- Schedule calendar fields, signing, config bounds, and `MemoryPromiseStore` evaluation in `backends/foundation_core/src/durable/promises/shared/`
- In-place `0001_setup_tables.sql` schema updates, pure helpers in `shared/helpers.rs`, and separate SQLite and PostgreSQL store logic in `backends/foundation_db/src/stores/durable_promises/`
- Protocol Buffers (Protobuf) schema, codec, server, Hypertext Transfer Protocol (HTTP) JavaScript Object Notation (JSON) routes, and remote client wiring in `backends/foundation_durables/`
- Integration and acceptance tests in `tests/` across all four crates

Live HTTP holiday feed fetchers, lunar calendar engines (such as Easter calculation), and schedule calendar mutation Application Programming Interfaces (APIs) remain outside this story.
