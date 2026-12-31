//! Pure-Rust deterministic cron expression parser and timezone evaluator.
//!
//! All evaluation functions accept caller-supplied Coordinated Universal Time (UTC)
//! unix millisecond timestamps and never read a global clock.

extern crate alloc;

mod calendar;

pub use calendar::{
    CalendarDate, DateRange, HolidayCalendar, HolidayPolicy, HolidayRule, ObservedRule, Weekday,
};

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;
use jiff::civil::{Date, DateTime, Time, Weekday as JiffWeekday};
use jiff::tz::{AmbiguousOffset, Offset, TimeZone};
use jiff::{Span, Timestamp};

/// Maximum number of calendar years to scan forward before concluding no match exists.
///
/// Covers full 400-year Gregorian leap-year cycles (28 years suffices for leap-day +
/// weekday combinations, and 400 years covers century non-leap years such as 2100).
const MAX_SEARCH_YEARS: i16 = 400;

/// Typed errors returned by cron expression parsing and evaluation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CronError {
    /// Cron expression syntax is empty or has the wrong number of fields.
    InvalidExpression {
        /// Explanation of the syntax error.
        reason: String,
    },
    /// One field in the cron expression has invalid syntax or out-of-range values.
    InvalidField {
        /// Field name (`second`, `minute`, `hour`, `day_of_month`, `month`, or `day_of_week`).
        field: &'static str,
        /// Explanation of the field error.
        reason: String,
    },
    /// Timezone string is not `"UTC"`, a valid `±HH:MM` offset, or a known IANA name.
    InvalidTimezone {
        /// Raw timezone string provided by the caller.
        timezone: String,
    },
    /// Input timestamp is outside the representable range or overflowed.
    TimestampOutOfRange {
        /// Explanation of the range failure.
        reason: String,
    },
    /// No future date matches the cron expression within the search horizon.
    NoMatchingTime,
    /// Calendar date, date range, holiday rule, or holiday calendar is invalid.
    InvalidCalendar {
        /// Explanation of the calendar validation error.
        reason: String,
    },
}

impl fmt::Display for CronError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidExpression { reason } => write!(f, "invalid cron expression: {reason}"),
            Self::InvalidField { field, reason } => {
                write!(f, "invalid cron field `{field}`: {reason}")
            }
            Self::InvalidTimezone { timezone } => write!(f, "invalid cron timezone: {timezone}"),
            Self::TimestampOutOfRange { reason } => {
                write!(f, "cron timestamp out of range: {reason}")
            }
            Self::NoMatchingTime => write!(f, "cron expression has no matching future time"),
            Self::InvalidCalendar { reason } => write!(f, "invalid holiday calendar: {reason}"),
        }
    }
}

#[cfg(feature = "std")]
impl ::std::error::Error for CronError {}

/// Timezone representation supported by [`CronSchedule`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CronTimezone {
    /// Coordinated Universal Time (`"UTC"`).
    Utc,
    /// Fixed offset from UTC in seconds (for example `+02:00` or `-05:30`).
    FixedOffset {
        /// Signed offset from UTC in seconds.
        offset_seconds: i32,
    },
    /// Named Internet Assigned Numbers Authority (IANA) timezone (for example `"America/New_York"`).
    Iana {
        /// Canonical or caller-supplied IANA timezone identifier.
        name: String,
        /// Resolved `jiff` timezone from the bundled timezone database.
        tz: TimeZone,
    },
}

impl CronTimezone {
    /// Parses `"UTC"`, a fixed offset (`+HH:MM` or `-HH:MM`), or an IANA timezone name.
    ///
    /// # Errors
    ///
    /// Returns [`CronError::InvalidTimezone`] when `raw` is empty or unrecognized.
    pub fn parse(raw: &str) -> Result<Self, CronError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(CronError::InvalidTimezone {
                timezone: raw.to_string(),
            });
        }
        if trimmed.eq_ignore_ascii_case("UTC") {
            return Ok(Self::Utc);
        }
        if let Some(offset_seconds) = parse_fixed_offset(trimmed) {
            return Ok(Self::FixedOffset { offset_seconds });
        }
        let tz = TimeZone::get(trimmed).map_err(|_| CronError::InvalidTimezone {
            timezone: raw.to_string(),
        })?;
        Ok(Self::Iana {
            name: trimmed.to_string(),
            tz,
        })
    }

    fn to_jiff_tz(&self) -> Result<TimeZone, CronError> {
        match self {
            Self::Utc => Ok(TimeZone::UTC),
            Self::FixedOffset { offset_seconds } => {
                let offset = Offset::from_seconds(*offset_seconds).map_err(|_| {
                    CronError::InvalidTimezone {
                        timezone: format!("fixed offset {offset_seconds}s"),
                    }
                })?;
                Ok(TimeZone::fixed(offset))
            }
            Self::Iana { tz, .. } => Ok(tz.clone()),
        }
    }
}

/// Parses a strict `±HH:MM` fixed offset within `[-23:59, +23:59]`.
fn parse_fixed_offset(raw: &str) -> Option<i32> {
    let bytes = raw.as_bytes();
    if bytes.len() != 6 || bytes[3] != b':' {
        return None;
    }
    let sign = match bytes[0] {
        b'+' => 1_i32,
        b'-' => -1_i32,
        _ => return None,
    };
    if !bytes[1].is_ascii_digit()
        || !bytes[2].is_ascii_digit()
        || !bytes[4].is_ascii_digit()
        || !bytes[5].is_ascii_digit()
    {
        return None;
    }
    let hours = i32::from(bytes[1] - b'0') * 10 + i32::from(bytes[2] - b'0');
    let minutes = i32::from(bytes[4] - b'0') * 10 + i32::from(bytes[5] - b'0');
    if hours > 23 || minutes > 59 {
        return None;
    }
    Some(sign * (hours * 3600 + minutes * 60))
}

/// Parsed 5-field, 6-field, or macro cron expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CronExpression {
    seconds: u64,
    minutes: u64,
    hours: u32,
    days_of_month: u32,
    dom_is_wildcard: bool,
    months: u16,
    days_of_week: u8,
    dow_is_wildcard: bool,
}

impl CronExpression {
    /// Parses a 5-field cron expression, 6-field seconds cron expression, or supported macro.
    ///
    /// Supported macros: `@hourly`, `@daily`, `@weekly`, `@monthly`.
    ///
    /// # Errors
    ///
    /// Returns [`CronError::InvalidExpression`] or [`CronError::InvalidField`] on malformed input.
    pub fn parse(expr: &str) -> Result<Self, CronError> {
        let trimmed = expr.trim();
        if trimmed.is_empty() {
            return Err(CronError::InvalidExpression {
                reason: String::from("expression must not be empty"),
            });
        }

        let expanded = match trimmed {
            "@hourly" => "0 0 * * * *",
            "@daily" => "0 0 0 * * *",
            "@weekly" => "0 0 0 * * 0",
            "@monthly" => "0 0 0 1 * *",
            other if other.starts_with('@') => {
                return Err(CronError::InvalidExpression {
                    reason: format!("unsupported cron macro `{other}`"),
                });
            }
            other => other,
        };

        let parts: Vec<&str> = expanded.split_whitespace().collect();
        let (sec_str, min_str, hour_str, day_of_month_str, month_str, weekday_str) =
            match parts.as_slice() {
                [min, hour, day_of_month, month, weekday] => {
                    ("0", *min, *hour, *day_of_month, *month, *weekday)
                }
                [sec, min, hour, day_of_month, month, weekday] => {
                    (*sec, *min, *hour, *day_of_month, *month, *weekday)
                }
                _ => {
                    return Err(CronError::InvalidExpression {
                        reason: format!(
                            "expected 5 or 6 whitespace-separated fields, found {}",
                            parts.len()
                        ),
                    });
                }
            };

        let (seconds, _) = parse_field(sec_str, "second", 0, 59, FieldKind::Numeric)?;
        let (minutes, _) = parse_field(min_str, "minute", 0, 59, FieldKind::Numeric)?;
        let (hours, _) = parse_field(hour_str, "hour", 0, 23, FieldKind::Numeric)?;
        let (days_of_month, month_day_wildcard) =
            parse_field(day_of_month_str, "day_of_month", 1, 31, FieldKind::Numeric)?;
        let (months, _) = parse_field(month_str, "month", 1, 12, FieldKind::Month)?;
        let (raw_weekday, weekday_wildcard) =
            parse_field(weekday_str, "day_of_week", 0, 7, FieldKind::DayOfWeek)?;

        // Normalize Sunday value 7 into bit 0.
        let mut weekday_bits = raw_weekday & 0x7F;
        if (raw_weekday & (1_u64 << 7)) != 0 {
            weekday_bits |= 1_u64;
        }

        let hours_u32 = u32::try_from(hours).unwrap_or(0);
        let dom_u32 = u32::try_from(days_of_month).unwrap_or(0);
        let months_u16 = u16::try_from(months).unwrap_or(0);
        let weekday_u8 = u8::try_from(weekday_bits).unwrap_or(0);

        Ok(Self {
            seconds,
            minutes,
            hours: hours_u32,
            days_of_month: dom_u32,
            dom_is_wildcard: month_day_wildcard,
            months: months_u16,
            days_of_week: weekday_u8,
            dow_is_wildcard: weekday_wildcard,
        })
    }

    fn matches_date(&self, date: Date) -> bool {
        let month_day_bit = 1_u32 << u32::try_from(date.day()).unwrap_or(0);
        let month_day_matches = (self.days_of_month & month_day_bit) != 0;

        let weekday_index = weekday_to_cron_index(date.weekday());
        let weekday_bit = 1_u8 << weekday_index;
        let weekday_matches = (self.days_of_week & weekday_bit) != 0;

        match (self.dom_is_wildcard, self.dow_is_wildcard) {
            (true, true) => true,
            (false, true) => month_day_matches,
            (true, false) => weekday_matches,
            // Standard cron union rule when both DOM and DOW are restricted.
            (false, false) => month_day_matches || weekday_matches,
        }
    }

    fn next_month(&self, from_month: i8) -> Option<i8> {
        let start = u32::try_from(from_month).ok()?;
        let shifted = u32::from(self.months) >> start;
        if shifted == 0 {
            None
        } else {
            i8::try_from(start + shifted.trailing_zeros()).ok()
        }
    }

    fn next_hour(&self, from_hour: i8) -> Option<i8> {
        let start = u32::try_from(from_hour).ok()?;
        let shifted = self.hours >> start;
        if shifted == 0 {
            None
        } else {
            i8::try_from(start + shifted.trailing_zeros()).ok()
        }
    }

    fn next_minute(&self, from_minute: i8) -> Option<i8> {
        let start = u32::try_from(from_minute).ok()?;
        let shifted = self.minutes >> start;
        if shifted == 0 {
            None
        } else {
            i8::try_from(start + shifted.trailing_zeros()).ok()
        }
    }

    fn next_second(&self, from_second: i8) -> Option<i8> {
        let start = u32::try_from(from_second).ok()?;
        let shifted = self.seconds >> start;
        if shifted == 0 {
            None
        } else {
            i8::try_from(start + shifted.trailing_zeros()).ok()
        }
    }

    fn first_month(&self) -> Option<i8> {
        self.next_month(1)
    }

    fn first_hour(&self) -> Option<i8> {
        self.next_hour(0)
    }

    fn first_minute(&self) -> Option<i8> {
        self.next_minute(0)
    }

    fn first_second(&self) -> Option<i8> {
        self.next_second(0)
    }

    /// Finds the earliest local civil [`DateTime`] `>= min_dt` that matches this expression.
    fn next_civil_at_or_after(&self, min_dt: DateTime) -> Result<DateTime, CronError> {
        let start_year = min_dt.year();
        let max_year = start_year.saturating_add(MAX_SEARCH_YEARS).min(9999);

        let mut year = start_year;
        let mut month = min_dt.month();
        let mut day = min_dt.day();
        let mut hour = min_dt.hour();
        let mut minute = min_dt.minute();
        let mut second = min_dt.second();

        while year <= max_year {
            let Some(m) = self.next_month(month) else {
                year = year.checked_add(1).ok_or(CronError::NoMatchingTime)?;
                month = self.first_month().ok_or(CronError::NoMatchingTime)?;
                day = 1;
                hour = self.first_hour().ok_or(CronError::NoMatchingTime)?;
                minute = self.first_minute().ok_or(CronError::NoMatchingTime)?;
                second = self.first_second().ok_or(CronError::NoMatchingTime)?;
                continue;
            };
            if m != month {
                month = m;
                day = 1;
                hour = self.first_hour().ok_or(CronError::NoMatchingTime)?;
                minute = self.first_minute().ok_or(CronError::NoMatchingTime)?;
                second = self.first_second().ok_or(CronError::NoMatchingTime)?;
            }

            let days_in_m = days_in_month(year, month);
            if day > days_in_m {
                if month == 12 {
                    year = year.checked_add(1).ok_or(CronError::NoMatchingTime)?;
                    month = self.first_month().ok_or(CronError::NoMatchingTime)?;
                } else {
                    month += 1;
                }
                day = 1;
                hour = self.first_hour().ok_or(CronError::NoMatchingTime)?;
                minute = self.first_minute().ok_or(CronError::NoMatchingTime)?;
                second = self.first_second().ok_or(CronError::NoMatchingTime)?;
                continue;
            }

            let date = Date::new(year, month, day).map_err(|_| CronError::NoMatchingTime)?;
            if !self.matches_date(date) {
                day += 1;
                hour = self.first_hour().ok_or(CronError::NoMatchingTime)?;
                minute = self.first_minute().ok_or(CronError::NoMatchingTime)?;
                second = self.first_second().ok_or(CronError::NoMatchingTime)?;
                continue;
            }

            let Some(h) = self.next_hour(hour) else {
                day += 1;
                hour = self.first_hour().ok_or(CronError::NoMatchingTime)?;
                minute = self.first_minute().ok_or(CronError::NoMatchingTime)?;
                second = self.first_second().ok_or(CronError::NoMatchingTime)?;
                continue;
            };
            if h != hour {
                hour = h;
                minute = self.first_minute().ok_or(CronError::NoMatchingTime)?;
                second = self.first_second().ok_or(CronError::NoMatchingTime)?;
            }

            let Some(min) = self.next_minute(minute) else {
                if hour == 23 {
                    day += 1;
                    hour = self.first_hour().ok_or(CronError::NoMatchingTime)?;
                } else {
                    hour += 1;
                }
                minute = self.first_minute().ok_or(CronError::NoMatchingTime)?;
                second = self.first_second().ok_or(CronError::NoMatchingTime)?;
                continue;
            };
            if min != minute {
                minute = min;
                second = self.first_second().ok_or(CronError::NoMatchingTime)?;
            }

            let Some(sec) = self.next_second(second) else {
                if minute == 59 {
                    if hour == 23 {
                        day += 1;
                        hour = self.first_hour().ok_or(CronError::NoMatchingTime)?;
                    } else {
                        hour += 1;
                    }
                    minute = self.first_minute().ok_or(CronError::NoMatchingTime)?;
                } else {
                    minute += 1;
                }
                second = self.first_second().ok_or(CronError::NoMatchingTime)?;
                continue;
            };

            let time = Time::new(hour, minute, sec, 0).map_err(|_| CronError::NoMatchingTime)?;
            return Ok(DateTime::from_parts(date, time));
        }

        Err(CronError::NoMatchingTime)
    }
}

/// Timezone-aware cron schedule combining a [`CronExpression`] and [`CronTimezone`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CronSchedule {
    expression: CronExpression,
    timezone: CronTimezone,
}

impl CronSchedule {
    /// Parses a cron expression and timezone into a [`CronSchedule`].
    ///
    /// # Errors
    ///
    /// Returns [`CronError`] if either the cron expression or the timezone is invalid.
    pub fn parse(expr: &str, timezone: &str) -> Result<Self, CronError> {
        let expression = CronExpression::parse(expr)?;
        let tz = CronTimezone::parse(timezone)?;
        Ok(Self {
            expression,
            timezone: tz,
        })
    }

    /// Borrows the parsed [`CronExpression`].
    #[must_use]
    pub const fn expression(&self) -> &CronExpression {
        &self.expression
    }

    /// Borrows the parsed [`CronTimezone`].
    #[must_use]
    pub const fn timezone(&self) -> &CronTimezone {
        &self.timezone
    }

    /// Computes the strictly next fire timestamp (`> after_ms`) in UTC unix milliseconds.
    ///
    /// Daylight Saving Time (DST) handling:
    /// - Spring-forward gap: non-existent local wall times are skipped.
    /// - Fall-back overlap: ambiguous local wall times resolve to their earliest UTC instant
    ///   and fire at most once per local wall time.
    ///
    /// # Errors
    ///
    /// Returns [`CronError::TimestampOutOfRange`] or [`CronError::NoMatchingTime`] on failure.
    pub fn next_after_ms(&self, after_ms: u64) -> Result<u64, CronError> {
        let after_i64 = i64::try_from(after_ms).map_err(|_| CronError::TimestampOutOfRange {
            reason: String::from("after_ms exceeds i64::MAX"),
        })?;
        let threshold =
            Timestamp::from_millisecond(after_i64).map_err(|_| CronError::TimestampOutOfRange {
                reason: format!("after_ms {after_ms} is outside jiff Timestamp range"),
            })?;

        let tz = self.timezone.to_jiff_tz()?;

        // Advance to the next whole second strictly after `after_ms`.
        let next_whole_sec_ms = (after_ms / 1000)
            .checked_add(1)
            .and_then(|s| s.checked_mul(1000))
            .ok_or_else(|| CronError::TimestampOutOfRange {
                reason: String::from("next whole second overflowed u64"),
            })?;
        let start_i64 =
            i64::try_from(next_whole_sec_ms).map_err(|_| CronError::TimestampOutOfRange {
                reason: String::from("next whole second exceeds i64::MAX"),
            })?;
        let start_ts =
            Timestamp::from_millisecond(start_i64).map_err(|_| CronError::TimestampOutOfRange {
                reason: format!("timestamp {next_whole_sec_ms} is outside jiff Timestamp range"),
            })?;

        let mut candidate_min = tz.to_datetime(start_ts);
        // Ensure zero subsecond component on the civil search cursor.
        candidate_min = DateTime::new(
            candidate_min.year(),
            candidate_min.month(),
            candidate_min.day(),
            candidate_min.hour(),
            candidate_min.minute(),
            candidate_min.second(),
            0,
        )
        .map_err(|_| CronError::NoMatchingTime)?;

        // Bounded loop handles skipped DST gaps or already-passed fall-back fold instants.
        for _ in 0..4096 {
            let matched = self.expression.next_civil_at_or_after(candidate_min)?;
            let ambiguous = tz.to_ambiguous_timestamp(matched);
            let resolved_ts = match ambiguous.offset() {
                AmbiguousOffset::Unambiguous { offset } => offset.to_timestamp(matched).ok(),
                // Spring-forward gap: non-existent local wall time -> skip to next match.
                AmbiguousOffset::Gap { .. } => None,
                // Fall-back overlap: select earliest UTC instant so repeated hour fires once.
                AmbiguousOffset::Fold { before, .. } => before.to_timestamp(matched).ok(),
            };

            if let Some(ts) = resolved_ts {
                if ts > threshold {
                    let ms = u64::try_from(ts.as_millisecond()).map_err(|_| {
                        CronError::TimestampOutOfRange {
                            reason: String::from("resolved timestamp is negative"),
                        }
                    })?;
                    return Ok(ms);
                }
            }

            // Advance civil cursor by 1 second past `matched`.
            candidate_min = add_one_second_civil(matched)?;
        }

        Err(CronError::NoMatchingTime)
    }

    /// Collects matching fire timestamps in `(from_exclusive_ms, to_inclusive_ms]`.
    ///
    /// Returns timestamps in strict ascending order, bounded by `max_count`.
    ///
    /// # Errors
    ///
    /// Returns [`CronError`] if timestamp conversion fails.
    pub fn fire_times_between(
        &self,
        from_exclusive_ms: u64,
        to_inclusive_ms: u64,
        max_count: usize,
    ) -> Result<Vec<u64>, CronError> {
        if max_count == 0 || from_exclusive_ms >= to_inclusive_ms {
            return Ok(Vec::new());
        }

        let mut results = Vec::new();
        let mut cursor = from_exclusive_ms;
        while results.len() < max_count {
            match self.next_after_ms(cursor) {
                Ok(next_ms) if next_ms <= to_inclusive_ms => {
                    results.push(next_ms);
                    cursor = next_ms;
                }
                Ok(_) | Err(CronError::NoMatchingTime) => break,
                Err(err) => return Err(err),
            }
        }
        Ok(results)
    }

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
    ) -> Result<Option<u64>, CronError> {
        calendar.validate()?;
        let jiff_tz = tz.to_jiff_tz()?;
        let (threshold, mut candidate_min) = compute_start_cursor(after_ms, &jiff_tz)?;

        if max_search_days == 0 {
            return Ok(None);
        }

        let start_date = candidate_min.date();
        let horizon_date = add_days_clamped(start_date, max_search_days);

        while candidate_min.date() <= horizon_date {
            let matched = match self.expression.next_civil_at_or_after(candidate_min) {
                Ok(dt) => dt,
                Err(CronError::NoMatchingTime) => return Ok(None),
                Err(err) => return Err(err),
            };
            if matched.date() > horizon_date {
                return Ok(None);
            }

            let matched_cal = CalendarDate::from_jiff(matched.date());
            if calendar.is_working_day(matched_cal)? {
                if let Some(ms) = resolve_civil_in_tz(matched, &jiff_tz, threshold)? {
                    return Ok(Some(ms));
                }
                let Ok(next_cursor) = add_one_second_civil(matched) else {
                    return Ok(None);
                };
                candidate_min = next_cursor;
                continue;
            }

            match policy {
                HolidayPolicy::Skip => {
                    let Some(next_day) = next_day_midnight(matched.date()) else {
                        return Ok(None);
                    };
                    candidate_min = next_day;
                }
                HolidayPolicy::ShiftNextBusinessDay => {
                    let Some(working_date) =
                        find_next_working_day(matched.date(), horizon_date, calendar)?
                    else {
                        return Ok(None);
                    };
                    let shifted = DateTime::from_parts(working_date, matched.time());
                    if let Some(ms) = resolve_civil_in_tz(shifted, &jiff_tz, threshold)? {
                        return Ok(Some(ms));
                    }
                    let Ok(next_cursor) = add_one_second_civil(matched) else {
                        return Ok(None);
                    };
                    candidate_min = next_cursor;
                }
                HolidayPolicy::ShiftPreviousBusinessDay => {
                    let Some(working_date) = find_previous_working_day(
                        matched.date(),
                        start_date,
                        max_search_days,
                        calendar,
                    )?
                    else {
                        let Some(next_day) = next_day_midnight(matched.date()) else {
                            return Ok(None);
                        };
                        candidate_min = next_day;
                        continue;
                    };
                    let shifted = DateTime::from_parts(working_date, matched.time());
                    if let Some(ms) = resolve_civil_in_tz(shifted, &jiff_tz, threshold)? {
                        return Ok(Some(ms));
                    }
                    let Ok(next_cursor) = add_one_second_civil(matched) else {
                        return Ok(None);
                    };
                    candidate_min = next_cursor;
                }
            }
        }

        Ok(None)
    }

    /// Convenience wrapper around [`Self::next_fire_time_with_calendar`] using `self.timezone()`.
    ///
    /// # Errors
    ///
    /// Returns [`CronError`] when `calendar`, `self.timezone()`, or `after_ms` is invalid.
    pub fn next_after_ms_with_calendar(
        &self,
        after_ms: u64,
        calendar: &HolidayCalendar,
        policy: HolidayPolicy,
        max_search_days: u32,
    ) -> Result<Option<u64>, CronError> {
        self.next_fire_time_with_calendar(
            after_ms,
            &self.timezone,
            calendar,
            policy,
            max_search_days,
        )
    }

    /// Collects matching fire timestamps in `(from_exclusive_ms, to_inclusive_ms]`
    /// under `calendar` and `policy`, bounded by `max_search_days` and `max_count`.
    ///
    /// Shifted fire times that collide are deduplicated because each step advances strictly
    /// past the previous emitted timestamp.
    ///
    /// # Errors
    ///
    /// Returns [`CronError`] when `calendar`, timezone, or timestamp conversion fails.
    pub fn fire_times_between_with_calendar(
        &self,
        from_exclusive_ms: u64,
        to_inclusive_ms: u64,
        calendar: &HolidayCalendar,
        policy: HolidayPolicy,
        max_search_days: u32,
        max_count: usize,
    ) -> Result<Vec<u64>, CronError> {
        calendar.validate()?;
        if max_count == 0 || from_exclusive_ms >= to_inclusive_ms {
            return Ok(Vec::new());
        }

        let mut results = Vec::new();
        let mut cursor = from_exclusive_ms;
        while results.len() < max_count {
            match self.next_after_ms_with_calendar(cursor, calendar, policy, max_search_days)? {
                Some(next_ms) if next_ms <= to_inclusive_ms => {
                    results.push(next_ms);
                    cursor = next_ms;
                }
                Some(_) | None => break,
            }
        }
        Ok(results)
    }
}

#[derive(Clone, Copy)]
enum FieldKind {
    Numeric,
    Month,
    DayOfWeek,
}

fn parse_field(
    raw: &str,
    field: &'static str,
    min: u8,
    max: u8,
    kind: FieldKind,
) -> Result<(u64, bool), CronError> {
    if raw.is_empty() {
        return Err(CronError::InvalidField {
            field,
            reason: String::from("field must not be empty"),
        });
    }

    let is_wildcard = raw == "*";
    let mut mask = 0_u64;

    for item in raw.split(',') {
        if item.is_empty() {
            return Err(CronError::InvalidField {
                field,
                reason: String::from("empty list element"),
            });
        }
        let (base, step) = match item.split_once('/') {
            Some((lhs, rhs)) => {
                if rhs.is_empty() || rhs.contains('/') {
                    return Err(CronError::InvalidField {
                        field,
                        reason: format!("invalid step syntax `{item}`"),
                    });
                }
                let step_val: u8 = rhs.parse().map_err(|_| CronError::InvalidField {
                    field,
                    reason: format!("invalid step value `{rhs}`"),
                })?;
                if step_val == 0 {
                    return Err(CronError::InvalidField {
                        field,
                        reason: String::from("step must be greater than zero"),
                    });
                }
                (lhs, step_val)
            }
            None => (item, 1),
        };

        let (range_start, range_end) = if base == "*" {
            (min, max)
        } else if let Some((lo_str, hi_str)) = base.split_once('-') {
            if lo_str.is_empty() || hi_str.is_empty() || hi_str.contains('-') {
                return Err(CronError::InvalidField {
                    field,
                    reason: format!("invalid range `{base}`"),
                });
            }
            let lo = parse_atom(lo_str, field, min, max, kind)?;
            let hi = parse_atom(hi_str, field, min, max, kind)?;
            if lo > hi {
                return Err(CronError::InvalidField {
                    field,
                    reason: format!("range start {lo} exceeds range end {hi}"),
                });
            }
            (lo, hi)
        } else {
            let val = parse_atom(base, field, min, max, kind)?;
            if item.contains('/') {
                (val, max)
            } else {
                (val, val)
            }
        };

        let mut v = range_start;
        while v <= range_end {
            mask |= 1_u64 << v;
            match v.checked_add(step) {
                Some(next_v) => v = next_v,
                None => break,
            }
        }
    }

    if mask == 0 {
        return Err(CronError::InvalidField {
            field,
            reason: String::from("field matched zero values"),
        });
    }

    Ok((mask, is_wildcard))
}

fn parse_atom(
    token: &str,
    field: &'static str,
    min: u8,
    max: u8,
    kind: FieldKind,
) -> Result<u8, CronError> {
    if let Ok(num) = token.parse::<u8>() {
        if num < min || num > max {
            return Err(CronError::InvalidField {
                field,
                reason: format!("value {num} is outside [{min}, {max}]"),
            });
        }
        return Ok(num);
    }

    let upper = token.to_ascii_uppercase();
    let named = match kind {
        FieldKind::Numeric => None,
        FieldKind::Month => match upper.as_str() {
            "JAN" => Some(1),
            "FEB" => Some(2),
            "MAR" => Some(3),
            "APR" => Some(4),
            "MAY" => Some(5),
            "JUN" => Some(6),
            "JUL" => Some(7),
            "AUG" => Some(8),
            "SEP" => Some(9),
            "OCT" => Some(10),
            "NOV" => Some(11),
            "DEC" => Some(12),
            _ => None,
        },
        FieldKind::DayOfWeek => match upper.as_str() {
            "SUN" => Some(0),
            "MON" => Some(1),
            "TUE" => Some(2),
            "WED" => Some(3),
            "THU" => Some(4),
            "FRI" => Some(5),
            "SAT" => Some(6),
            _ => None,
        },
    };

    named.ok_or_else(|| CronError::InvalidField {
        field,
        reason: format!("invalid token `{token}`"),
    })
}

const fn weekday_to_cron_index(weekday: JiffWeekday) -> u8 {
    match weekday {
        JiffWeekday::Sunday => 0,
        JiffWeekday::Monday => 1,
        JiffWeekday::Tuesday => 2,
        JiffWeekday::Wednesday => 3,
        JiffWeekday::Thursday => 4,
        JiffWeekday::Friday => 5,
        JiffWeekday::Saturday => 6,
    }
}

const fn is_leap_year(year: i16) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

pub(crate) const fn days_in_month(year: i16, month: i8) -> i8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// Maximum number of days between `0001-01-01` and `9999-12-31`.
const MAX_GREGORIAN_DAY_SPAN: u32 = 3_652_059;

fn compute_start_cursor(after_ms: u64, tz: &TimeZone) -> Result<(Timestamp, DateTime), CronError> {
    let after_i64 = i64::try_from(after_ms).map_err(|_| CronError::TimestampOutOfRange {
        reason: String::from("after_ms exceeds i64::MAX"),
    })?;
    let threshold =
        Timestamp::from_millisecond(after_i64).map_err(|_| CronError::TimestampOutOfRange {
            reason: format!("after_ms {after_ms} is outside jiff Timestamp range"),
        })?;

    // Advance to the next whole second strictly after `after_ms`.
    let next_whole_sec_ms = (after_ms / 1000)
        .checked_add(1)
        .and_then(|s| s.checked_mul(1000))
        .ok_or_else(|| CronError::TimestampOutOfRange {
            reason: String::from("next whole second overflowed u64"),
        })?;
    let start_i64 =
        i64::try_from(next_whole_sec_ms).map_err(|_| CronError::TimestampOutOfRange {
            reason: String::from("next whole second exceeds i64::MAX"),
        })?;
    let start_ts =
        Timestamp::from_millisecond(start_i64).map_err(|_| CronError::TimestampOutOfRange {
            reason: format!("timestamp {next_whole_sec_ms} is outside jiff Timestamp range"),
        })?;

    let raw_start = tz.to_datetime(start_ts);
    let candidate_min = DateTime::new(
        raw_start.year(),
        raw_start.month(),
        raw_start.day(),
        raw_start.hour(),
        raw_start.minute(),
        raw_start.second(),
        0,
    )
    .map_err(|_| CronError::TimestampOutOfRange {
        reason: String::from("failed to normalize starting civil datetime"),
    })?;

    Ok((threshold, candidate_min))
}

fn add_days_clamped(date: Date, days: u32) -> Date {
    let clamped = i64::from(days.min(MAX_GREGORIAN_DAY_SPAN));
    date.checked_add(Span::new().days(clamped))
        .unwrap_or_else(|_| Date::constant(9999, 12, 31))
}

fn next_day_midnight(date: Date) -> Option<DateTime> {
    let next_date = date.tomorrow().ok().filter(|d| d.year() <= 9999)?;
    let midnight = Time::constant(0, 0, 0, 0);
    Some(DateTime::from_parts(next_date, midnight))
}

fn resolve_civil_in_tz(
    dt: DateTime,
    tz: &TimeZone,
    threshold: Timestamp,
) -> Result<Option<u64>, CronError> {
    let ambiguous = tz.to_ambiguous_timestamp(dt);
    let resolved_ts = match ambiguous.offset() {
        AmbiguousOffset::Unambiguous { offset } => offset.to_timestamp(dt).ok(),
        // Spring-forward gap: non-existent local wall time -> skip.
        AmbiguousOffset::Gap { .. } => None,
        // Fall-back overlap: select earliest UTC instant so repeated hour fires once.
        AmbiguousOffset::Fold { before, .. } => before.to_timestamp(dt).ok(),
    };

    if let Some(ts) = resolved_ts {
        if ts > threshold {
            let ms =
                u64::try_from(ts.as_millisecond()).map_err(|_| CronError::TimestampOutOfRange {
                    reason: String::from("resolved timestamp is negative"),
                })?;
            return Ok(Some(ms));
        }
    }
    Ok(None)
}

fn find_next_working_day(
    after_date: Date,
    horizon_date: Date,
    calendar: &HolidayCalendar,
) -> Result<Option<Date>, CronError> {
    let Ok(mut cur) = after_date.tomorrow() else {
        return Ok(None);
    };
    while cur <= horizon_date {
        if calendar.is_working_day(CalendarDate::from_jiff(cur))? {
            return Ok(Some(cur));
        }
        let Ok(next) = cur.tomorrow() else {
            break;
        };
        cur = next;
    }
    Ok(None)
}

fn find_previous_working_day(
    before_date: Date,
    min_date: Date,
    max_steps: u32,
    calendar: &HolidayCalendar,
) -> Result<Option<Date>, CronError> {
    let Ok(mut cur) = before_date.yesterday() else {
        return Ok(None);
    };
    let mut steps: u32 = 0;
    while cur >= min_date && steps < max_steps {
        if calendar.is_working_day(CalendarDate::from_jiff(cur))? {
            return Ok(Some(cur));
        }
        steps += 1;
        let Ok(prev) = cur.yesterday() else {
            break;
        };
        cur = prev;
    }
    Ok(None)
}

fn add_one_second_civil(dt: DateTime) -> Result<DateTime, CronError> {
    let mut year = dt.year();
    let mut month = dt.month();
    let mut day = dt.day();
    let mut hour = dt.hour();
    let mut minute = dt.minute();
    let mut second = dt.second() + 1;

    if second >= 60 {
        second = 0;
        minute += 1;
        if minute >= 60 {
            minute = 0;
            hour += 1;
            if hour >= 24 {
                hour = 0;
                day += 1;
                if day > days_in_month(year, month) {
                    day = 1;
                    month += 1;
                    if month > 12 {
                        month = 1;
                        year = year.checked_add(1).ok_or(CronError::NoMatchingTime)?;
                    }
                }
            }
        }
    }

    DateTime::new(year, month, day, hour, minute, second, 0).map_err(|_| CronError::NoMatchingTime)
}
