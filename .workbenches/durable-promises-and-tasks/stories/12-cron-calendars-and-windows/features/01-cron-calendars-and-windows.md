# Feature: Cron holiday calendars, exclusion dates, and active windows

## Glossary

| Term | Definition |
| --- | --- |
| Active window | An inclusive `DateRange` inside `HolidayCalendar::active_windows` that restricts when a schedule may fire. |
| Application Programming Interface (API) | A set of Rust traits, structs, and methods that callers use to interact with a subsystem. |
| Coordinated Universal Time (UTC) | The global time standard used for all unix millisecond timestamps. |
| Data Definition Language (DDL) | The table and index creation statements in `0001_setup_tables.sql`. |
| Daylight Saving Time (DST) | Seasonal clock shifts in regional timezones that skip or repeat one local hour. |
| Exclusion range | An inclusive `DateRange` rule (`HolidayRule::DateRange`) that marks every date inside it as a non-working day. |
| Holiday calendar | A named `HolidayCalendar` value containing holiday rules, optional active windows, and a weekend exclusion flag. |
| Holiday policy | The `HolidayPolicy` enum controlling how a schedule handles a cron match on a non-working day. |
| Hypertext Transfer Protocol (HTTP) | The wire protocol for ConnectRPC and plain JSON endpoints. |
| International Organization for Standardization (ISO) | The standards body that defines the `YYYY-MM-DD` calendar date format (ISO-8601). |
| Internet Assigned Numbers Authority (IANA) | The registry that defines regional timezone names such as `America/New_York` and `Europe/London`. |
| JavaScript Object Notation (JSON) | A text data format used by plain HTTP routes, Connect JSON messages, and database columns. |
| Observed rule | The `ObservedRule` enum that shifts a fixed-date weekend holiday to Friday or Monday. |
| Protocol Buffers (Protobuf) | The schema language in `promise.proto` compiled into wire types and service traits. |
| Remote Procedure Call (RPC) | A typed network request and response exchange over Connect, gRPC, or gRPC-Web. |
| Structured Query Language (SQL) | The database language used separately by `SqlitePromiseStore` and `PostgresPromiseStore`. |
| WebAssembly (Wasm) | A portable compilation target (`wasm32-unknown-unknown`) verified alongside native macOS and Linux builds. |

## Context

### 1. Pure-Rust calendar engine in `foundation_compact::cron`

Add `backends/foundation_compact/src/cron/calendar.rs` and re-export all public calendar types from `backends/foundation_compact/src/cron/mod.rs`.
Alias `jiff::civil::Weekday as JiffWeekday` inside `backends/foundation_compact/src/cron/mod.rs` so the public `cron::Weekday` type does not collide.
All types stay `no_std` + `alloc` compatible, use zero network input/output (I/O), never read a global clock, and compile on `wasm32-unknown-unknown`.
Every public calendar type derives `Clone, Debug, PartialEq, Eq` and `#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]`.

#### 1.1 `CronError`, `Weekday`, `CalendarDate`, and `DateRange`

Add one error variant to `CronError` in `backends/foundation_compact/src/cron/mod.rs`:

```rust
/// Calendar date, date range, holiday rule, or holiday calendar is invalid.
InvalidCalendar {
    /// Explanation of the calendar validation error.
    reason: String,
},
```

Define `Weekday`, `CalendarDate`, and `DateRange` in `backends/foundation_compact/src/cron/calendar.rs`:

```rust
/// Day of the week used by `HolidayRule::NthWeekdayOfMonth`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

/// Civil calendar date validated against `jiff::civil::Date`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CalendarDate {
    /// Four-digit Gregorian year (`1..=9999`, formatted as 4 digits).
    pub year: i16,
    /// Month of the year (`1..=12`).
    pub month: i8,
    /// Day of the month (`1..=31`, valid for `(year, month)`).
    pub day: i8,
}

/// Inclusive civil date range where `start <= end`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DateRange {
    /// Inclusive start date.
    pub start: CalendarDate,
    /// Inclusive end date.
    pub end: CalendarDate,
}
```

Required methods and rules:
- `CalendarDate::new(year: i16, month: i8, day: i8) -> Result<Self, CronError>` restricts `year` to `1..=9999` and validates via `jiff::civil::Date::new(year, month, day)`.
- `CalendarDate::parse(raw: &str) -> Result<Self, CronError>` parses strict International Organization for Standardization (ISO) 8601 `YYYY-MM-DD` (exact 10 American Standard Code for Information Interchange (ASCII) bytes with `-` separators) and validates `year` in `1..=9999` via `CalendarDate::new`.
- `CalendarDate` implements `Display` as `YYYY-MM-DD` and `FromStr` via `CalendarDate::parse`.
- `CalendarDate::validate(&self) -> Result<jiff::civil::Date, CronError>` rejects years outside `1..=9999` and invalid deserialized dates such as February 30.
- `CalendarDate::weekday(&self) -> Result<Weekday, CronError>` and `CalendarDate::is_weekend(&self) -> Result<bool, CronError>` derive weekday from `jiff::civil::Date`.
- `DateRange::new(start: CalendarDate, end: CalendarDate) -> Result<Self, CronError>` validates both dates and rejects `start > end` with `CronError::InvalidCalendar`.
- `DateRange::validate(&self) -> Result<(), CronError>` and `DateRange::contains(&self, date: CalendarDate) -> bool`.

#### 1.2 `ObservedRule`, `HolidayRule`, `HolidayCalendar`, and `HolidayPolicy`

```rust
/// Weekend observation rule applied to a fixed-date holiday.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum ObservedRule {
    /// Holiday applies only on its exact month and day.
    #[default]
    None,
    /// Saturday shifts to Friday; Sunday shifts to Monday.
    NearestWeekday,
    /// Saturday and Sunday both shift to the following Monday.
    FollowingMonday,
}

/// Rule matching one or more holiday or blackout dates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", rename_all = "snake_case"))]
pub enum HolidayRule {
    /// Recurring annual month and day with an optional weekend observation shift.
    FixedDate {
        month: i8,
        day: i8,
        #[cfg_attr(feature = "serde", serde(default))]
        observed: ObservedRule,
    },
    /// Nth occurrence of a weekday in a month (`1..=5` from start, `-5..=-1` from end).
    NthWeekdayOfMonth {
        month: i8,
        weekday: Weekday,
        nth: i8,
    },
    /// Single exact calendar date (one-off holiday or custom off-day).
    ExactDate(CalendarDate),
    /// Inclusive blackout, maintenance, or off date window.
    DateRange(DateRange),
}

/// Named holiday calendar with exclusion rules, optional active windows, and weekend toggle.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HolidayCalendar {
    /// Human-readable calendar identifier (for example `"us_federal"` or `"acme_ops"`).
    pub name: String,
    /// Holiday and blackout rules.
    pub rules: Vec<HolidayRule>,
    /// Optional inclusive active windows; when non-empty, dates outside every window are non-working.
    #[cfg_attr(feature = "serde", serde(default))]
    pub active_windows: Vec<DateRange>,
    /// When `true`, Saturday and Sunday are non-working days.
    #[cfg_attr(feature = "serde", serde(default))]
    pub exclude_weekends: bool,
}

/// Policy controlling how a schedule handles a cron match on a non-working date.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum HolidayPolicy {
    /// Skip non-working dates and advance to the next valid cron match.
    #[default]
    Skip,
    /// Keep the matched wall-clock time on the next working day.
    ///
    /// Only raw cron matches strictly after `after_ms` shift.
    ShiftNextBusinessDay,
    /// Keep the matched wall-clock time on the previous working day if strictly after `after_ms`.
    ///
    /// Skip the match when no working day exists in range or the shifted timestamp is not after `after_ms`.
    ShiftPreviousBusinessDay,
}
```

Validation and matching rules:
- `FixedDate`: reject `month` outside `1..=12` or `day` outside `1..=days_in_month(2000, month)`.
  In a non-leap year, February 29 matches no date.
  `ObservedRule` replaces the weekend date: an observed rule matches only the observed date, not the original Saturday or Sunday.
  When matching against date `D`, check candidate years `D.year - 1`, `D.year`, and `D.year + 1`, each clamped to `1..=9999`.
  - Example: January 1 on Saturday with `NearestWeekday` matches only Friday December 31 of the previous year.
  - Example: December 31 on Saturday or Sunday with `FollowingMonday` matches only January 2 or January 1 of the next year.
- `NthWeekdayOfMonth`: reject `month` outside `1..=12` or `nth == 0` or `nth < -5` or `nth > 5`.
  Positive `nth` selects the `nth` occurrence from day 1 (`1` = first, `3` = third).
  Negative `nth` selects from the end of the month (`-1` = last, `-2` = second-to-last).
  If a month has fewer than `|nth|` occurrences (such as a 5th Monday), the rule matches no date in that month.
- `HolidayCalendar::is_working_day(&self, date: CalendarDate) -> Result<bool, CronError>`:
  1. Validate `date`.
  2. If `!self.active_windows.is_empty()` and no range in `self.active_windows` contains `date`, return `Ok(false)`.
  3. If `self.exclude_weekends` and `date.is_weekend()?`, return `Ok(false)`.
  4. If any rule in `self.rules` matches `date`, return `Ok(false)`.
  5. Otherwise return `Ok(true)`.
- `HolidayPolicy::as_str(self) -> &'static str` returns `"skip"`, `"shift_next_business_day"`, or `"shift_previous_business_day"`.
- `HolidayPolicy::from_str_name(raw: &str) -> Result<Self, CronError>` parses those three canonical strings.

#### 1.3 Built-in pure-Rust calendar presets

Provide deterministic, zero-I/O presets on `HolidayCalendar`:
- **`HolidayCalendar::us_federal()`** (`name = "us_federal"`, `exclude_weekends = true`):
  - New Year's Day (`FixedDate { month: 1, day: 1, observed: NearestWeekday }`)
  - Martin Luther King Jr. Day (`NthWeekdayOfMonth { month: 1, weekday: Monday, nth: 3 }`)
  - Washington's Birthday (`NthWeekdayOfMonth { month: 2, weekday: Monday, nth: 3 }`)
  - Memorial Day (`NthWeekdayOfMonth { month: 5, weekday: Monday, nth: -1 }`)
  - Juneteenth (`FixedDate { month: 6, day: 19, observed: NearestWeekday }`)
  - Independence Day (`FixedDate { month: 7, day: 4, observed: NearestWeekday }`)
  - Labor Day (`NthWeekdayOfMonth { month: 9, weekday: Monday, nth: 1 }`)
  - Columbus Day (`NthWeekdayOfMonth { month: 10, weekday: Monday, nth: 2 }`)
  - Veterans Day (`FixedDate { month: 11, day: 11, observed: NearestWeekday }`)
  - Thanksgiving Day (`NthWeekdayOfMonth { month: 11, weekday: Thursday, nth: 4 }`)
  - Christmas Day (`FixedDate { month: 12, day: 25, observed: NearestWeekday }`)
- **`HolidayCalendar::uk_bank()`** (`name = "uk_bank"`, `exclude_weekends = true`):
  - New Year's Day (`FixedDate { month: 1, day: 1, observed: FollowingMonday }`)
  - Early May Bank Holiday (`NthWeekdayOfMonth { month: 5, weekday: Monday, nth: 1 }`)
  - Spring Bank Holiday (`NthWeekdayOfMonth { month: 5, weekday: Monday, nth: -1 }`)
  - Summer Bank Holiday (`NthWeekdayOfMonth { month: 8, weekday: Monday, nth: -1 }`)
  - Christmas Day (`FixedDate { month: 12, day: 25, observed: FollowingMonday }`)
  - Boxing Day (`FixedDate { month: 12, day: 26, observed: FollowingMonday }`)
  - Explicit substitute rule (in spec and `uk_bank()` doc comments): `uk_bank()` applies independent `FollowingMonday` shifts with no two-day Boxing Day Tuesday cascade.
    When December 25 is Saturday and December 26 is Sunday, both rules shift independently to Monday December 27.
    Callers that need a Tuesday December 28 substitute bank holiday or lunar holidays (such as Good Friday and Easter Monday) can append `.with_rule(HolidayRule::ExactDate(...))`.

#### 1.4 Calendar-aware cron evaluation on `CronSchedule`

Add three methods on `CronSchedule` in `backends/foundation_compact/src/cron/mod.rs`:

```rust
/// Computes the earliest strictly future fire timestamp (`> after_ms`) in UTC unix milliseconds
/// that satisfies `calendar` under `policy`, bounded by `max_search_days`.
///
/// Returns `Ok(None)` when no valid working-day fire time exists within `max_search_days`.
///
/// # Errors
///
/// Returns [`CronError`] when `calendar`, `tz`, or `after_ms` is invalid.
pub fn next_fire_time_with_calendar(
    &self,
    after_ms: u64,
    tz: &CronTimezone,
    calendar: &HolidayCalendar,
    policy: HolidayPolicy,
    max_search_days: u32,
) -> Result<Option<u64>, CronError>;

/// Convenience wrapper using `self.timezone()`.
pub fn next_after_ms_with_calendar(
    &self,
    after_ms: u64,
    calendar: &HolidayCalendar,
    policy: HolidayPolicy,
    max_search_days: u32,
) -> Result<Option<u64>, CronError>;

/// Collects matching fire timestamps in `(from_exclusive_ms, to_inclusive_ms]`
/// under `calendar` and `policy`, bounded by `max_search_days` and `max_count`.
pub fn fire_times_between_with_calendar(
    &self,
    from_exclusive_ms: u64,
    to_inclusive_ms: u64,
    calendar: &HolidayCalendar,
    policy: HolidayPolicy,
    max_search_days: u32,
    max_count: usize,
) -> Result<Vec<u64>, CronError>;
```

Algorithm and bounded-search rules:
1. Validate `calendar.validate()?` and convert `after_ms` and `tz` to `jiff` values.
2. If `max_search_days == 0`, return `Ok(None)`.
3. Compute the local civil starting date `start_date` from `after_ms` + 1 second in `tz`.
4. Compute the inclusive civil date horizon `horizon_date = start_date + max_search_days` (clamped at `9999-12-31`).
5. Find the next civil `DateTime` matching `self.expression` at or after the civil cursor.
   Only raw cron matches strictly after `after_ms` are evaluated and shifted under `ShiftNextBusinessDay`.
   The engine never searches backward for an earlier non-working match whose shifted time falls after `after_ms`.
   This rule keeps evaluation deterministic, simple, and bounded, and matches existing cron semantics.
   If no match exists or `matched.date() > horizon_date`, return `Ok(None)`.
6. Evaluate `calendar.is_working_day(matched.date())`:
   - If `true`: resolve `matched` in `tz` with existing `jiff` Daylight Saving Time (DST) rules (skip spring-forward gaps; select earliest Coordinated Universal Time (UTC) instant for fall-back folds).
     If resolved UTC timestamp `ts > after_ms`, return `Ok(Some(ts))`.
   - If `false`:
     - **`HolidayPolicy::Skip`**: advance the civil cursor to `00:00:00` on `matched.date() + 1 day` (skipping the rest of the non-working day in one jump) and continue while `cursor.date() <= horizon_date`.
     - **`HolidayPolicy::ShiftNextBusinessDay`**: scan forward day by day in `[matched.date() + 1 ..= horizon_date]` for the first `d` where `calendar.is_working_day(d)` is `true`.
       If no working day exists in `[matched.date() + 1 ..= horizon_date]`, return `Ok(None)` immediately (no per-second CPU spin).
       If found, resolve `DateTime::from_parts(d, matched.time())` in `tz` with DST rules.
       If resolved `ts > after_ms`, return `Ok(Some(ts))`.
       Otherwise advance the civil cursor by 1 second past `matched` and continue.
     - **`HolidayPolicy::ShiftPreviousBusinessDay`**: scan backward day by day from `matched.date() - 1 day` down to `max(start_date - max_search_days, 0001-01-01)` (at most `max_search_days` steps) for the latest `d` where `calendar.is_working_day(d)` is `true`.
       If no working day exists or `d < start_date` (strictly before `start_date`), jump the civil cursor to `(matched.date() + 1 day) 00:00:00` and continue while `cursor.date() <= horizon_date`.
       Otherwise resolve `DateTime::from_parts(d, matched.time())` in `tz` with DST rules.
       If resolved `ts > after_ms`, return `Ok(Some(ts))`.
       Otherwise advance the civil cursor by 1 second past `matched` and continue.
7. Never run an unbounded loop or per-second spin on unshiftable non-working days.
   Every branch advances the civil cursor past the day or match, or returns `Ok(None)` when the horizon expires.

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
*Caption: `next_fire_time_with_calendar` avoids per-second CPU spins, bounds scanning by `max_search_days`, and preserves `jiff` DST resolution.*

---

### 2. Durable schedules in `foundation_core`

#### 2.1 Re-exports and `PromiseConfig` limits

Re-export `CalendarDate`, `DateRange`, `HolidayCalendar`, `HolidayPolicy`, `HolidayRule`, `ObservedRule`, and `Weekday` from `backends/foundation_core/src/durable/promises/shared/mod.rs`.

Add four configurable limits to `PromiseConfig` in `backends/foundation_core/src/durable/promises/shared/types.rs` (zero hard-coded constants in code paths):
- `pub max_calendar_search_days: u32`: default `366` (one full leap year); builder `with_max_calendar_search_days(days: u32)`.
- `pub max_calendar_rules: usize`: default `512`; builder `with_max_calendar_rules(limit: usize)`.
- `pub max_calendar_active_windows: usize`: default `64`; builder `with_max_calendar_active_windows(limit: usize)`.
- `pub max_calendar_json_bytes: usize`: default `65_536` (64 KiB, matching `max_metadata_bytes`); builder `with_max_calendar_json_bytes(bytes: usize)`.

#### 2.2 `CreateScheduleRequest`, `Schedule`, and `CanonicalSigningPayload`

Add two fields with `#[serde(default)]` to both `CreateScheduleRequest` and `Schedule` so HTTP JSON callers can omit them:
- `#[serde(default)] pub calendar: Option<HolidayCalendar>`
- `#[serde(default)] pub holiday_policy: HolidayPolicy` (defaults to `HolidayPolicy::Skip`)

Extend `CanonicalSigningPayload` for `CreateScheduleRequest` (keeping tag `"create_schedule:v1"`):
- Append `push_opt_holiday_calendar(&mut out, self.calendar.as_ref())`:
  - `None` -> byte `0`.
  - `Some(cal)` -> byte `1`, `push_str(&cal.name)`, `cal.rules.len()` as `u64` big-endian + each rule in `Vec` order, `cal.active_windows.len()` as `u64` big-endian + each `(start, end)` in `Vec` order, and `u8::from(cal.exclude_weekends)`.
  - `rules` and `active_windows` preserve their `Vec` order in the signed payload.
- Explicit variant tag bytes:
  - `Weekday`: `Monday = 1`, `Tuesday = 2`, `Wednesday = 3`, `Thursday = 4`, `Friday = 5`, `Saturday = 6`, `Sunday = 7`.
  - `ObservedRule`: `None = 0`, `NearestWeekday = 1`, `FollowingMonday = 2`.
  - `HolidayRule`:
    - `FixedDate { month, day, observed }`: tag `0`, `month as u8`, `day as u8`, `observed` tag byte.
    - `NthWeekdayOfMonth { month, weekday, nth }`: tag `1`, `month as u8`, `weekday` tag byte, `nth as u8`.
    - `ExactDate(date)`: tag `2`, `date.year.to_be_bytes()`, `date.month as u8`, `date.day as u8`.
    - `DateRange(range)`: tag `3`, `range.start` (`year` big-endian, `month as u8`, `day as u8`), `range.end` (`year` big-endian, `month as u8`, `day as u8`).
  - `HolidayPolicy`: `Skip = 0`, `ShiftNextBusinessDay = 1`, `ShiftPreviousBusinessDay = 2`.
- Append `holiday_policy` tag byte after `push_opt_holiday_calendar`.

#### 2.3 Validation, idempotency, and schedule ticking

In `validate_schedule_request` (both `foundation_core` `MemoryPromiseStore` and `foundation_db` `shared/helpers.rs`):
1. If `let Some(ref cal) = req.calendar`:
   - Call `cal.validate()`, mapping `CronError` to `PromiseStoreError::InvalidSchedule { reason }`.
   - Reject `cal.rules.len() > config.max_calendar_rules` with `PromiseStoreError::LimitExceeded`.
   - Reject `cal.active_windows.len() > config.max_calendar_active_windows` with `PromiseStoreError::LimitExceeded`.
   - Serialize `cal` to compact JavaScript Object Notation (JSON) and reject `json.len() > config.max_calendar_json_bytes` with `PromiseStoreError::LimitExceeded`.
2. In idempotency checks (`create_schedule`): require `existing.calendar == req.calendar && existing.holiday_policy == req.holiday_policy`; otherwise return `Err(PromiseStoreError::ParameterConflict)`.
3. Helper for computing next fire time:
   - When `calendar` is `None`: call `cron.next_after_ms(after_ms)` -> `Result<Option<u64>, PromiseStoreError>` (returns `Ok(Some(ts))`).
   - When `calendar` is `Some(cal)`: call `cron.next_after_ms_with_calendar(after_ms, cal, holiday_policy, config.max_calendar_search_days)`.
4. Lifecycle behavior when `Ok(None)` returns:
   - On `create_schedule` and `resume_schedule`: return `Err(PromiseStoreError::InvalidSchedule { reason: "no matching fire time within max_calendar_search_days" })`.
   - On `tick_schedules`: after firing due slots, set `sched.next_run_at = None` so a schedule whose active window has ended completes cleanly without failing the tick.
5. Update `select_misfire_slots` in both `foundation_core` and `foundation_db` to accept `calendar: Option<&HolidayCalendar>`, `holiday_policy: HolidayPolicy`, and `max_calendar_search_days: u32`, using `next_after_ms_with_calendar` and `fire_times_between_with_calendar` when `calendar` is `Some`.
   In the `MisfirePolicy::FireOnce` loop, break out of the loop when `next_after_ms_with_calendar` returns `Ok(None)` and return `Ok(vec![latest])` without error.

---

### 3. Structured Query Language (SQL) schema and backends in `foundation_db`

Enable `"serde"` explicitly on the `foundation_compact` dependency in `backends/foundation_db/Cargo.toml`.
Update both `0001_setup_tables.sql` files in place. Do not add a `0002` migration file.
Keep `SqlitePromiseStore` (`sqlite/store.rs`) and `PostgresPromiseStore` (`postgres/store.rs`) strictly separate with zero SQL in `shared/helpers.rs`.

#### 3.1 SQLite (`sqlite/migrations/durable_promises_sqlite/0001_setup_tables.sql`)

Add two columns to `durable_schedules`:

```sql
    calendar_json      TEXT,
    holiday_policy     TEXT NOT NULL DEFAULT 'skip'
```

#### 3.2 PostgreSQL (`postgres/migrations/durable_promises_postgres/0001_setup_tables.sql`)

Add two columns to `durable_schedules`:

```sql
    calendar_json      JSONB,
    holiday_policy     TEXT NOT NULL DEFAULT 'skip'
```

#### 3.3 Shared pure helpers (`shared/helpers.rs`)

Add pure encoders and decoders (no SQL):
- `opt_calendar_param(calendar: Option<&HolidayCalendar>) -> Result<DataValue, PromiseStoreError>`
- `decode_opt_calendar(raw: Option<&str>) -> Result<Option<HolidayCalendar>, PromiseStoreError>`
- `decode_holiday_policy(raw: &str) -> Result<HolidayPolicy, PromiseStoreError>`
- Update `validate_schedule_request`, `matches_idempotent_schedule`, `select_misfire_slots`, and `decode_schedule_row`.

Update all schedule SQL queries in `sqlite/store.rs` and `postgres/store.rs` (`create_schedule`, `get_schedule_by_id`, `get_schedule_by_name`, `list_schedules`, `resume_schedule`, `tick_schedules`) to persist, decode, and evaluate `calendar_json` and `holiday_policy`.
In PostgreSQL `INSERT INTO durable_schedules`, cast `$24::jsonb` for `calendar_json` and pass `$25` for `holiday_policy`.

---

### 4. Protocol Buffers (Protobuf), ConnectRPC, HTTP/JSON, and Client in `foundation_durables`

Enable the `"cron"` feature on `foundation_compact` in `backends/foundation_durables/Cargo.toml`.

#### 4.1 `proto/ewe/promise/v1/promise.proto`

Add calendar enums and messages:

```protobuf
enum HolidayPolicy {
  HOLIDAY_POLICY_UNSPECIFIED = 0;
  HOLIDAY_POLICY_SKIP = 1;
  HOLIDAY_POLICY_SHIFT_NEXT_BUSINESS_DAY = 2;
  HOLIDAY_POLICY_SHIFT_PREVIOUS_BUSINESS_DAY = 3;
}

enum ObservedRule {
  OBSERVED_RULE_UNSPECIFIED = 0;
  OBSERVED_RULE_NONE = 1;
  OBSERVED_RULE_NEAREST_WEEKDAY = 2;
  OBSERVED_RULE_FOLLOWING_MONDAY = 3;
}

enum Weekday {
  WEEKDAY_UNSPECIFIED = 0;
  WEEKDAY_MONDAY = 1;
  WEEKDAY_TUESDAY = 2;
  WEEKDAY_WEDNESDAY = 3;
  WEEKDAY_THURSDAY = 4;
  WEEKDAY_FRIDAY = 5;
  WEEKDAY_SATURDAY = 6;
  WEEKDAY_SUNDAY = 7;
}

message CalendarDate {
  int32 year = 1;
  int32 month = 2;
  int32 day = 3;
}

message DateRange {
  CalendarDate start = 1;
  CalendarDate end = 2;
}

message FixedDateRule {
  int32 month = 1;
  int32 day = 2;
  ObservedRule observed = 3;
}

message NthWeekdayOfMonthRule {
  int32 month = 1;
  Weekday weekday = 2;
  int32 nth = 3;
}

message HolidayRule {
  oneof kind {
    FixedDateRule fixed_date = 1;
    NthWeekdayOfMonthRule nth_weekday_of_month = 2;
    CalendarDate exact_date = 3;
    DateRange date_range = 4;
  }
}

message HolidayCalendar {
  string name = 1;
  repeated HolidayRule rules = 2;
  repeated DateRange active_windows = 3;
  bool exclude_weekends = 4;
}
```

Extend existing messages with additive fields:
- `Schedule`:
  - `HolidayCalendar calendar = 23;`
  - `HolidayPolicy holiday_policy = 24;`
- `CreateScheduleRequest`:
  - `HolidayCalendar calendar = 15;`
  - `HolidayPolicy holiday_policy = 16;`

#### 4.2 Codec, server, HTTP/JSON, and remote client

- **`core/codec.rs`**: encode and decode `HolidayCalendar`, `HolidayRule`, `CalendarDate`, `DateRange`, `ObservedRule`, `Weekday`, and `HolidayPolicy` losslessly.
  Validate `i16::try_from` and `i8::try_from` bounds for `CalendarDate`, `FixedDateRule`, and `NthWeekdayOfMonthRule`.
  Reject `OBSERVED_RULE_UNSPECIFIED` (and `WEEKDAY_UNSPECIFIED`) with an invalid-argument error.
  Map `HOLIDAY_POLICY_UNSPECIFIED` to `HolidayPolicy::Skip` for backward compatibility with older clients.
- **`core/server.rs`**: pass `CreateScheduleRequest` and `Schedule` unchanged through `PromiseServer`.
- **`http/mod.rs`**:
  - `POST /v1/schedules`: accept optional `calendar` (`HolidayCalendar`) and optional `holiday_policy` (defaulting to `HolidayPolicy::Skip`).
  - Serialize `calendar` and `holiday_policy` in schedule JSON responses.
- **`client/mod.rs`**: `RemotePromiseTransport` sends and receives `calendar` and `holiday_policy` via `core/codec.rs`.

---

## Scenarios

```gherkin
Feature: Cron holiday calendars, exclusion dates, and active windows

  Rule: Calendar dates, ranges, rules, and built-in presets validate strictly and evaluate deterministically

    Scenario: CalendarDate parses ISO-8601 strings and rejects impossible dates
      Given valid date string "2026-07-04" and invalid strings "2026-02-30" and "2026-7-4"
      When CalendarDate::parse evaluates each string
      Then "2026-07-04" succeeds and formats back to "2026-07-04"
      And the invalid strings return Err(CronError::InvalidCalendar)

    Scenario: Observed fixed-date holidays shift across weekends and year boundaries
      Given a FixedDate rule for January 1 with ObservedRule::NearestWeekday
      When evaluated for 2022 where January 1 is Saturday
      Then Friday 2021-12-31 is marked as a holiday
      And a FixedDate rule for July 4 with ObservedRule::FollowingMonday shifts Sunday 2021-07-04 to Monday 2021-07-05

    Scenario: NthWeekdayOfMonth matches positive and negative weekday indices
      Given HolidayCalendar::us_federal()
      When evaluated for 2026
      Then Martin Luther King Jr. Day matches 2026-01-19 (3rd Monday of January)
      And Memorial Day matches 2026-05-25 (last Monday of May)
      And Thanksgiving matches 2026-11-26 (4th Thursday of November)

    Scenario: Blackout ranges and active windows gate working days
      Given a HolidayCalendar with active_windows [2026-11-01..=2026-12-31] and a DateRange rule [2026-12-24..=2026-12-26]
      When is_working_day checks 2026-10-31, 2026-11-02, 2026-12-25, and 2027-01-04
      Then only 2026-11-02 is a working day

  Rule: CronSchedule::next_fire_time_with_calendar applies HolidayPolicy with bounded search and DST rules

    Scenario: HolidayPolicy::Skip skips holidays and weekends to the next valid cron match
      Given a daily 09:00 America/New_York cron schedule with HolidayCalendar::us_federal() and HolidayPolicy::Skip
      When next_fire_time_with_calendar runs after Friday 2026-07-02 14:00 UTC (10:00 EDT)
      Then Friday 2026-07-03 (observed Independence Day), Saturday, and Sunday are skipped
      And the next fire time is Monday 2026-07-06 09:00 EDT

    Scenario: HolidayPolicy::ShiftNextBusinessDay moves a holiday match to the next working day at the same wall time
      Given a monthly 1st-of-month 09:00 UTC cron schedule with HolidayCalendar::us_federal() and HolidayPolicy::ShiftNextBusinessDay
      When next_fire_time_with_calendar runs after 2025-12-15 00:00 UTC
      Then Thursday 2026-01-01 shifts to Friday 2026-01-02 09:00 UTC

    Scenario: HolidayPolicy::ShiftPreviousBusinessDay shifts backward when strictly after after_ms and skips otherwise
      Given a monthly 1st-of-month 09:00 UTC cron schedule with HolidayCalendar::us_federal() and HolidayPolicy::ShiftPreviousBusinessDay
      When next_fire_time_with_calendar runs after 2025-12-30 09:00 UTC
      Then Thursday 2026-01-01 shifts backward to Wednesday 2025-12-31 09:00 UTC
      And calling next_fire_time_with_calendar again after 2025-12-31 09:00 UTC shifts Sunday 2026-02-01 09:00 UTC to Friday 2026-01-30 09:00 UTC

    Scenario: Bounded search returns Ok(None) when no working day exists within max_search_days
      Given a HolidayCalendar with active_windows [2025-01-01..=2025-12-31]
      When next_fire_time_with_calendar runs after 2026-01-01 00:00 UTC with max_search_days 366
      Then it returns Ok(None) without looping indefinitely

  Rule: Durable schedules persist, sign, validate, and fire calendars identically across all stores and transports

    Scenario: Idempotent create_schedule rejects a mismatched calendar or holiday_policy
      Given an existing schedule "payroll-run" with HolidayCalendar::us_federal() and HolidayPolicy::ShiftNextBusinessDay
      When a requester replays create_schedule for "payroll-run" with HolidayPolicy::Skip or a different calendar
      Then the store returns Err(PromiseStoreError::ParameterConflict)

    Scenario: Active window completion clears next_run_at cleanly during tick_schedules
      Given an active daily schedule with active_windows [2026-06-01..=2026-06-02]
      When tick_schedules runs on 2026-06-01 and again on 2026-06-02
      Then both scheduled tasks fire on time
      And after the 2026-06-02 run, schedule.next_run_at becomes None

    Scenario: SQLite, PostgreSQL, ConnectRPC, and HTTP/JSON round-trip HolidayCalendar and HolidayPolicy losslessly
      Given SqlitePromiseStore, PostgresPromiseStore, and PromiseServer over ConnectRPC and HTTP/JSON
      When a client creates a schedule with custom rules, active_windows, and HolidayPolicy::ShiftNextBusinessDay
      Then get_schedule_by_id, list_schedules, and tick_schedules return identical calendar data and fire times across every backend
```

## Task breakdown

1. **Calendar engine (`foundation_compact`)**:
   - Add `CronError::InvalidCalendar { reason }` and alias `jiff::civil::Weekday as JiffWeekday` in `backends/foundation_compact/src/cron/mod.rs`.
   - Implement `Weekday`, `CalendarDate` (`1..=9999` year validation), `DateRange`, `ObservedRule`, `HolidayRule`, `HolidayCalendar` (including `us_federal()` and `uk_bank()`), and `HolidayPolicy` in `backends/foundation_compact/src/cron/calendar.rs`.
   - Implement `CronSchedule::next_fire_time_with_calendar`, `next_after_ms_with_calendar`, and `fire_times_between_with_calendar` in `backends/foundation_compact/src/cron/mod.rs`.
   - Add comprehensive tests in `backends/foundation_compact/tests/cron_calendar_tests.rs`, gating `serde_test` cases with `#[cfg(feature = "serde")]`.
   - Verify `wasm32-unknown-unknown` builds with both `--no-default-features --features cron` and `--no-default-features --features cron,serde`.
2. **Core schedule types and memory store (`foundation_core`)**:
   - Re-export calendar types in `durable/promises/shared/mod.rs`.
   - Add `PromiseConfig` limits (`max_calendar_search_days`, `max_calendar_rules`, `max_calendar_active_windows`, `max_calendar_json_bytes`), `calendar` and `holiday_policy` fields (both `#[serde(default)]`) on `CreateScheduleRequest` and `Schedule`, and `CanonicalSigningPayload` encoding in `types.rs`.
   - Update `MemoryPromiseStore` (`validate_schedule_request`, `create_schedule_inner`, `resume_schedule_inner`, `tick_schedules_inner`, `select_misfire_slots`) in `memory.rs`.
   - Add strict `ewe_specs` acceptance tests in `backends/foundation_core/tests/promises/acceptance/cron_calendars.rs` and register in `acceptance/mod.rs`.
3. **SQLite and PostgreSQL persistence (`foundation_db`)**:
   - Enable `"serde"` on `foundation_compact` in `backends/foundation_db/Cargo.toml`.
   - Update `0001_setup_tables.sql` in place for SQLite and PostgreSQL with `calendar_json` and `holiday_policy`.
   - Add pure JSON/string helpers and update `validate_schedule_request`, `matches_idempotent_schedule`, and `select_misfire_slots` in `shared/helpers.rs` (zero SQL).
   - Wire `calendar_json` and `holiday_policy` separately in `sqlite/store.rs` and `postgres/store.rs` (casting `$24::jsonb` in PostgreSQL `INSERT INTO durable_schedules`).
   - Add driver tests in `backends/foundation_db/tests/sql_promise_store_tests.rs`.
4. **Protobuf, ConnectRPC, HTTP/JSON, and client (`foundation_durables`)**:
   - Enable `cron` feature on `foundation_compact` in `backends/foundation_durables/Cargo.toml`.
   - Update `backends/foundation_durables/proto/ewe/promise/v1/promise.proto` and regenerate Protobuf bindings.
   - Update `core/codec.rs` (including `i16::try_from`, `i8::try_from`, and `OBSERVED_RULE_UNSPECIFIED` validation), `core/server.rs`, `http/mod.rs`, and `client/mod.rs`.
   - Add strict `ewe_specs` acceptance tests in `backends/foundation_durables/tests/promise_server/`.

## Scope

This feature owns:
- `backends/foundation_compact/src/cron/{mod.rs, calendar.rs}` and `backends/foundation_compact/tests/cron_calendar_tests.rs`
- `backends/foundation_core/src/durable/promises/shared/{mod.rs, types.rs, memory.rs}` and `backends/foundation_core/tests/promises/acceptance/`
- `backends/foundation_db/{Cargo.toml, src/stores/durable_promises/shared/helpers.rs, src/stores/durable_promises/sqlite/store.rs, src/stores/durable_promises/postgres/store.rs, src/stores/durable_promises/sqlite/migrations/durable_promises_sqlite/0001_setup_tables.sql, src/stores/durable_promises/postgres/migrations/durable_promises_postgres/0001_setup_tables.sql}` and `backends/foundation_db/tests/sql_promise_store_tests.rs`
- `backends/foundation_durables/{Cargo.toml, proto/ewe/promise/v1/promise.proto, src/promises/core/codec.rs, src/promises/core/server.rs, src/promises/http/mod.rs, src/promises/client/mod.rs}` and `backends/foundation_durables/tests/promise_server/`

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Pure Determinism | `foundation_compact::cron` performs zero network I/O, reads no global clock, and produces identical results on native and `wasm32-unknown-unknown`. |
| L2 | Bounded Search | Calendar evaluation scans at most `max_search_days` from the starting local date and returns `Ok(None)` when no match exists. |
| L3 | Configurable Bounds | All schedule calendar limits live on `PromiseConfig` (`max_calendar_search_days`, `max_calendar_rules`, `max_calendar_active_windows`, `max_calendar_json_bytes`). |
| L4 | Signing Integrity | `CreateScheduleRequest::signing_bytes` commits to `calendar` and `holiday_policy` deterministically. |
| L5 | Idempotency Safety | Replaying `create_schedule` with a different `calendar` or `holiday_policy` returns `ParameterConflict`. |
| L6 | Backend Separation | `SqlitePromiseStore` and `PostgresPromiseStore` own their native SQL separately; `shared/helpers.rs` contains zero SQL. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | Every stored `HolidayCalendar` passes `HolidayCalendar::validate()` and respects all `PromiseConfig` size caps. |
| I2 | Every timestamp returned by `next_fire_time_with_calendar` is strictly greater than `after_ms` and falls on a local working day. |
| I3 | A schedule with non-empty `active_windows` never fires on a local date outside every range in `active_windows`. |
| I4 | `tick_schedules` sets `next_run_at = None` instead of failing when an active schedule's final active window ends. |
| I5 | Every test lives under `tests/` with zero inline `#[cfg(test)]` modules in source files. |
