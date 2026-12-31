# Data models for Cron holiday calendars, exclusion dates, and active windows

Feature: [01-cron-calendars-and-windows.md](../../features/01-cron-calendars-and-windows.md).

## Model inventory

| Model | Purpose | Owner and source of truth | Related law or scenario |
| --- | --- | --- | --- |
| `Weekday` | Day of week (`Monday`..`Sunday`, `snake_case`) | `foundation_compact::cron::calendar` | `NthWeekdayOfMonth` matching |
| `CalendarDate` | Validated Gregorian date (`year: i16`, `month: i8`, `day: i8`) | `foundation_compact::cron::calendar` | Strict ISO-8601 `YYYY-MM-DD` parsing |
| `DateRange` | Inclusive date range (`start <= end`) | `foundation_compact::cron::calendar` | Blackout ranges and active windows |
| `ObservedRule` | Weekend observation shift (`None`, `NearestWeekday`, `FollowingMonday`) | `foundation_compact::cron::calendar` | Observed weekend and year-boundary shifts |
| `HolidayRule` | `FixedDate`, `NthWeekdayOfMonth`, `ExactDate`, or `DateRange` | `foundation_compact::cron::calendar` | Calendar rule matching |
| `HolidayCalendar` | Named calendar with `rules`, `active_windows`, `exclude_weekends`, plus `us_federal()` and `uk_bank()` presets | `foundation_compact::cron::calendar` | Working-day gating |
| `HolidayPolicy` | `Skip`, `ShiftNextBusinessDay`, `ShiftPreviousBusinessDay` | `foundation_compact::cron::calendar` | Non-working day schedule policy |
| `Schedule` / `CreateScheduleRequest` (extended) | Adds `#[serde(default)] calendar: Option<HolidayCalendar>` and `#[serde(default)] holiday_policy: HolidayPolicy` | `foundation_core::durable::promises::shared` | Signing, idempotency, ticking |
| `PromiseConfig` (extended) | Adds `max_calendar_search_days`, `max_calendar_rules`, `max_calendar_active_windows`, `max_calendar_json_bytes` | Host / caller configuration | Configurable bounds |

## Model definitions (`foundation_compact::cron::calendar`)

All public calendar types stay `no_std` + `alloc` compatible, derive `Clone, Debug, PartialEq, Eq` and `#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]`.
Add `CronError::InvalidCalendar { reason: String }` to `CronError`.

- **`CalendarDate`**:
  - `year: i16` (`1..=9999`), `month: i8` (`1..=12`), `day: i8` (valid for `(year, month)` via `jiff::civil::Date::new`).
  - `parse(&str)` enforces exact 10 ASCII bytes `YYYY-MM-DD`. Implements `Display` and `FromStr`.
  - `validate(&self) -> Result<jiff::civil::Date, CronError>`, `weekday(&self) -> Result<Weekday, CronError>`, `is_weekend(&self) -> Result<bool, CronError>`.
- **`DateRange`**:
  - `start: CalendarDate`, `end: CalendarDate`; `new` / `validate` reject `start > end` with `CronError::InvalidCalendar`.
  - `contains(&self, date: CalendarDate) -> bool`.
- **`ObservedRule`**: `#[default] None`, `NearestWeekday`, `FollowingMonday` (`snake_case`).
- **`HolidayRule`** (`#[serde(tag = "kind", rename_all = "snake_case")]`):
  - `FixedDate { month: i8, day: i8, #[serde(default)] observed: ObservedRule }` — rejects `month` outside `1..=12` or `day` outside `1..=days_in_month(2000, month)`. Checks candidate years `D.year - 1`, `D.year`, `D.year + 1` clamped to `1..=9999`; observed shift replaces weekend date.
  - `NthWeekdayOfMonth { month: i8, weekday: Weekday, nth: i8 }` — rejects `month` outside `1..=12` or `nth == 0` or `|nth| > 5`.
  - `ExactDate(CalendarDate)`
  - `DateRange(DateRange)`
- **`HolidayCalendar`**: `name: String`, `rules: Vec<HolidayRule>`, `active_windows: Vec<DateRange>`, `exclude_weekends: bool`.
  - `is_working_day(&self, date: CalendarDate) -> Result<bool, CronError>`: checks `active_windows` (if non-empty), `exclude_weekends`, then `rules`.
  - Built-in presets: `HolidayCalendar::us_federal()` and `HolidayCalendar::uk_bank()` (independent `FollowingMonday` shifts, no two-day Boxing Day Tuesday cascade; callers may append `.with_rule(HolidayRule::ExactDate(...))`).
- **`HolidayPolicy`**: `#[default] Skip`, `ShiftNextBusinessDay`, `ShiftPreviousBusinessDay` (`as_str` / `from_str_name` using `"skip"`, `"shift_next_business_day"`, `"shift_previous_business_day"`).

## Model definitions (`foundation_core` config and signing)

`PromiseConfig` additions:
- `max_calendar_search_days: u32` (default `366`; builder `with_max_calendar_search_days`)
- `max_calendar_rules: usize` (default `512`; builder `with_max_calendar_rules`)
- `max_calendar_active_windows: usize` (default `64`; builder `with_max_calendar_active_windows`)
- `max_calendar_json_bytes: usize` (default `65_536` / 64 KiB, matching `max_metadata_bytes`; builder `with_max_calendar_json_bytes`)

`CanonicalSigningPayload` extension for `CreateScheduleRequest` (tag `"create_schedule:v1"`):
- Append `push_opt_holiday_calendar`: `0` for `None`; `1` + `push_str(&cal.name)` + `rules.len()` (`u64` BE) + each rule in `Vec` order + `active_windows.len()` (`u64` BE) + each `(start, end)` in `Vec` order + `u8::from(cal.exclude_weekends)`.
- Variant tag bytes:
  - `Weekday`: `Monday = 1`..`Sunday = 7`
  - `ObservedRule`: `None = 0`, `NearestWeekday = 1`, `FollowingMonday = 2`
  - `HolidayRule`: `FixedDate = 0`, `NthWeekdayOfMonth = 1`, `ExactDate = 2`, `DateRange = 3`
  - `HolidayPolicy`: `Skip = 0`, `ShiftNextBusinessDay = 1`, `ShiftPreviousBusinessDay = 2`
- Append `holiday_policy` tag byte after `push_opt_holiday_calendar`.

## Relationships and model diagram

```mermaid
erDiagram
    Schedule }o--o| HolidayCalendar : "optional calendar"
    HolidayCalendar ||--o{ HolidayRule : "contains rules"
    HolidayCalendar ||--o{ DateRange : "optional active_windows"
```

## State transitions

When `next_after_ms_with_calendar` returns `Ok(None)`:
- `create_schedule` / `resume_schedule`: returns `Err(PromiseStoreError::InvalidSchedule { reason: "no matching fire time within max_calendar_search_days" })`.
- `tick_schedules`: fires due slots, then sets `schedule.next_run_at = None` cleanly.

## Compatibility requirements

- Both `calendar` and `holiday_policy` use `#[serde(default)]` on `CreateScheduleRequest` and `Schedule` so existing JSON callers omitting them continue to work (`None`, `HolidayPolicy::Skip`).
- Protobuf `HOLIDAY_POLICY_UNSPECIFIED` maps to `HolidayPolicy::Skip` for backward compatibility.

## Owner approval

- Status: Approved (migrated from Story 12 approved specification).
