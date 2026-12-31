# Feature: Cron holiday calendars, exclusion dates, and active windows

## Glossary

| Term | Definition |
| --- | --- |
| Active window | An inclusive calendar date range that restricts when a recurring schedule is allowed to fire. |
| Coordinated Universal Time (UTC) | The global time standard used for all timestamps. |
| Daylight Saving Time (DST) | Seasonal clock shifts in regional timezones that skip or repeat one local hour. |
| Exclusion range | An inclusive calendar date range marking every date inside it as a non-working day. |
| Holiday calendar | A named collection of holiday rules, optional active windows, and a weekend exclusion setting. |
| Holiday policy | The rule controlling whether a schedule skips a non-working day or shifts to the next or previous working day. |
| International Organization for Standardization (ISO) | The standards body that defines the `YYYY-MM-DD` calendar date format (ISO-8601). |
| Observed rule | A rule that shifts a fixed-date weekend holiday to Friday or Monday instead of the weekend date. |

## Context

### Holiday calendars, rules, and active windows

A recurring schedule can attach an optional holiday calendar and a holiday policy so scheduled work respects business days, blackout windows, and active seasonal windows.
Each calendar date is a valid Gregorian date formatted in strict ISO-8601 `YYYY-MM-DD` with a four-digit year (`1..=9999`).
Each date range is an inclusive interval from a start date to an end date where start is at or before end.

A holiday calendar contains:
- A human-readable calendar name.
- Zero or more holiday or blackout rules of four kinds:
  - **Fixed date**: an annual month and day with an optional observed rule (`none`, `nearest_weekday` shifting Saturday to Friday and Sunday to Monday, or `following_monday` shifting both weekend days to Monday). An observed rule replaces the weekend date and handles year-boundary shifts (such as January 1 on Saturday observed on Friday December 31 of the previous year). In non-leap years, February 29 matches no date.
  - **Nth weekday of month**: the Nth occurrence of a weekday from the start of a month (`1..=5`) or from the end of a month (`-5..=-1`).
  - **Exact date**: one specific calendar date for a one-off holiday or custom off-day.
  - **Date range**: an inclusive blackout or maintenance window.
- Optional inclusive active windows: when at least one active window is configured, any date outside every active window is treated as a non-working day.
- An optional weekend exclusion toggle: when enabled, Saturday and Sunday are non-working days.

Built-in deterministic calendar presets are provided with zero external network lookups:
- **US Federal** (`us_federal`, weekends excluded): New Year's Day, Martin Luther King Jr. Day, Washington's Birthday, Memorial Day, Juneteenth, Independence Day, Labor Day, Columbus Day, Veterans Day, Thanksgiving Day, and Christmas Day.
- **UK Bank** (`uk_bank`, weekends excluded): New Year's Day, Early May Bank Holiday, Spring Bank Holiday, Summer Bank Holiday, Christmas Day, and Boxing Day (applying independent following-Monday shifts; callers needing a Tuesday substitute bank holiday or lunar holidays can add exact dates).

### Calendar-aware evaluation and bounded search

When a cron expression matches a local date in the schedule's timezone, the evaluator checks whether that local date is a working day under the calendar:
- If it is a working day, the evaluator resolves the local wall-clock time under the timezone's Daylight Saving Time (DST) rules.
- If it is a non-working day, the holiday policy applies:
  - **Skip** (default): skips the rest of the non-working day and advances to the next valid cron match.
  - **Shift next business day**: keeps the matched wall-clock time on the next working day within the search horizon. Only raw cron matches strictly after the reference timestamp shift.
  - **Shift previous business day**: keeps the matched wall-clock time on the previous working day if that shifted timestamp is strictly after the reference timestamp; otherwise skips the match.

Every calendar search is bounded by a configured maximum number of search days so an expired active window or all-blackout calendar never loops indefinitely.
When no working-day fire time exists within the search horizon:
- Creating or resuming a schedule fails as an invalid schedule.
- Ticking an already-active schedule whose final active window has ended fires its due slots and then clears its next run time cleanly without failing the tick.

The holiday calendar and holiday policy are part of the signed schedule creation request and idempotency check.
Replaying schedule creation with a different calendar or holiday policy fails as a parameter conflict.
Calendar rule counts, active window counts, serialized calendar size, and search-day horizons are all bounded by configuration.

## Scope

### Entities

- **Calendar date and date range**: validated Gregorian `YYYY-MM-DD` dates and inclusive intervals.
- **Holiday calendar**: a named set of holiday rules, active windows, and weekend exclusion flag, including built-in US Federal and UK Bank presets.
- **Holiday policy**: skip, shift-next-business-day, or shift-previous-business-day rule attached to a schedule.

### Verbs

- Validate dates, date ranges, holiday rules, and calendars deterministically without network access.
- Determine whether a local date is a working day under active windows, weekend exclusion, and holiday rules.
- Compute the next valid fire time or range of fire times under a holiday calendar, holiday policy, timezone DST rules, and bounded search horizon.
- Persist, sign, verify idempotency for, and tick calendar-aware recurring schedules.

## Laws

### Invariants

- Every stored holiday calendar is valid and respects all configured size and count limits.
- Every fire timestamp returned by calendar-aware evaluation is strictly after the reference timestamp and falls on a local working day.
- A schedule with non-empty active windows never fires on a local date outside every configured active window.
- When an active schedule's final active window ends during a tick, the schedule clears its next run time cleanly instead of failing the tick.

### Must have

- Maximum calendar search days, maximum holiday rules, maximum active windows, and maximum serialized calendar size must come from configuration rather than hard-coded constants.
- Schedule creation signatures must commit deterministically to the holiday calendar and holiday policy.

### Must do

- Evaluate holiday calendars deterministically with zero network I/O and zero global clock calls.
- Bound every calendar search by the configured maximum search days and return no match when none exists within the horizon.
- Reject an idempotent schedule replay as a parameter conflict when its calendar or holiday policy differs from the stored schedule.

### Must not

- Spin indefinitely or scan per second when no working day exists within the search horizon.
- Search backward for earlier non-working cron matches when applying shift-next-business-day.

## Scenarios

```gherkin
Feature: Cron holiday calendars, exclusion dates, and active windows

  Rule: Calendar dates, ranges, rules, and built-in presets validate strictly and evaluate deterministically

    Scenario: Calendar date parsing accepts valid ISO-8601 dates and rejects impossible dates
      Given valid date string "2026-07-04" and invalid strings "2026-02-30" and "2026-7-4"
      When the calendar date parser evaluates each string
      Then "2026-07-04" succeeds and formats back to "2026-07-04"
      And the invalid strings are rejected as invalid calendar dates

    Scenario: Observed fixed-date holidays shift across weekends and year boundaries
      Given a fixed-date rule for January 1 with nearest-weekday observation
      When evaluated for 2022 where January 1 is Saturday
      Then Friday 2021-12-31 is marked as a holiday
      And a fixed-date rule for July 4 with following-Monday observation shifts Sunday 2021-07-04 to Monday 2021-07-05

    Scenario: Nth-weekday rules match positive and negative weekday indices in the US Federal preset
      Given the US Federal holiday calendar preset
      When evaluated for 2026
      Then Martin Luther King Jr. Day matches 2026-01-19 (3rd Monday of January)
      And Memorial Day matches 2026-05-25 (last Monday of May)
      And Thanksgiving matches 2026-11-26 (4th Thursday of November)

    Scenario: Blackout ranges and active windows gate working days
      Given a holiday calendar with active window 2026-11-01 through 2026-12-31 and a blackout range 2026-12-24 through 2026-12-26
      When checking whether 2026-10-31, 2026-11-02, 2026-12-25, and 2027-01-04 are working days
      Then only 2026-11-02 is a working day

  Rule: Calendar-aware cron evaluation applies holiday policy with bounded search and DST rules

    Scenario: Skip policy skips holidays and weekends to the next valid cron match
      Given a daily 09:00 America/New_York cron schedule with the US Federal calendar and skip policy
      When evaluating the next fire time after Friday 2026-07-02 14:00 UTC (10:00 EDT)
      Then Friday 2026-07-03 (observed Independence Day), Saturday, and Sunday are skipped
      And the next fire time is Monday 2026-07-06 09:00 EDT

    Scenario: Shift-next-business-day moves a holiday match to the next working day at the same wall time
      Given a monthly 1st-of-month 09:00 UTC cron schedule with the US Federal calendar and shift-next-business-day policy
      When evaluating the next fire time after 2025-12-15 00:00 UTC
      Then Thursday 2026-01-01 shifts to Friday 2026-01-02 09:00 UTC

    Scenario: Shift-previous-business-day shifts backward when strictly after the reference time and skips otherwise
      Given a monthly 1st-of-month 09:00 UTC cron schedule with the US Federal calendar and shift-previous-business-day policy
      When evaluating the next fire time after 2025-12-30 09:00 UTC
      Then Thursday 2026-01-01 shifts backward to Wednesday 2025-12-31 09:00 UTC
      And evaluating again after 2025-12-31 09:00 UTC shifts Sunday 2026-02-01 09:00 UTC to Friday 2026-01-30 09:00 UTC

    Scenario: Bounded search returns no match when no working day exists within the search horizon
      Given a holiday calendar with active window 2025-01-01 through 2025-12-31
      When evaluating the next fire time after 2026-01-01 00:00 UTC with a 366-day search horizon
      Then evaluation returns no match without looping indefinitely

  Rule: Durable schedules persist, sign, validate, and fire calendars consistently

    Scenario: Replaying schedule creation rejects a mismatched calendar or holiday policy as a parameter conflict
      Given an existing schedule "payroll-run" with the US Federal calendar and shift-next-business-day policy
      When a requester replays creation of "payroll-run" with skip policy or a different calendar
      Then the store rejects the replay as a parameter conflict

    Scenario: Active window completion clears next run time cleanly during schedule ticks
      Given an active daily schedule with active window 2026-06-01 through 2026-06-02
      When schedule ticks run on 2026-06-01 and again on 2026-06-02
      Then both scheduled tasks fire on time
      And after the 2026-06-02 run, the schedule's next run time becomes none
```
