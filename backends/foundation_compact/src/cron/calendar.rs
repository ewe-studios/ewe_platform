//! Pure-Rust deterministic holiday calendars, exclusion dates, and active date windows.
//!
//! All types are `no_std` + `alloc` compatible, perform zero network input/output (I/O),
//! and never read a global clock.

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;
use core::str::FromStr;
use jiff::civil::{Date, Weekday as JiffWeekday};

use super::{days_in_month, CronError};

/// Day of the week used by [`HolidayRule::NthWeekdayOfMonth`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Weekday {
    /// Monday.
    Monday,
    /// Tuesday.
    Tuesday,
    /// Wednesday.
    Wednesday,
    /// Thursday.
    Thursday,
    /// Friday.
    Friday,
    /// Saturday.
    Saturday,
    /// Sunday.
    Sunday,
}

impl Weekday {
    /// Converts a `jiff` weekday to [`Weekday`].
    #[must_use]
    pub(crate) const fn from_jiff(weekday: JiffWeekday) -> Self {
        match weekday {
            JiffWeekday::Monday => Self::Monday,
            JiffWeekday::Tuesday => Self::Tuesday,
            JiffWeekday::Wednesday => Self::Wednesday,
            JiffWeekday::Thursday => Self::Thursday,
            JiffWeekday::Friday => Self::Friday,
            JiffWeekday::Saturday => Self::Saturday,
            JiffWeekday::Sunday => Self::Sunday,
        }
    }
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

impl CalendarDate {
    /// Constructs and validates a [`CalendarDate`].
    ///
    /// Restricts `year` to `1..=9999` and validates `(year, month, day)` via `jiff::civil::Date`.
    ///
    /// # Errors
    ///
    /// Returns [`CronError::InvalidCalendar`] when `year` is outside `1..=9999` or the date does
    /// not exist on the Gregorian calendar.
    pub fn new(year: i16, month: i8, day: i8) -> Result<Self, CronError> {
        let candidate = Self { year, month, day };
        candidate.validate()?;
        Ok(candidate)
    }

    /// Parses a strict International Organization for Standardization (ISO) 8601 `YYYY-MM-DD` date.
    ///
    /// Requires exactly 10 American Standard Code for Information Interchange (ASCII) bytes with
    /// `-` separators and a year in `1..=9999`.
    ///
    /// # Errors
    ///
    /// Returns [`CronError::InvalidCalendar`] when the format or calendar date is invalid.
    pub fn parse(raw: &str) -> Result<Self, CronError> {
        let bytes = raw.as_bytes();
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return Err(CronError::InvalidCalendar {
                reason: format!("expected ISO-8601 YYYY-MM-DD date, got `{raw}`"),
            });
        }
        let digit_indices = [0, 1, 2, 3, 5, 6, 8, 9];
        if !digit_indices.iter().all(|&i| bytes[i].is_ascii_digit()) {
            return Err(CronError::InvalidCalendar {
                reason: format!("date `{raw}` contains non-ASCII-digit characters"),
            });
        }

        let year = i16::from(bytes[0] - b'0') * 1000
            + i16::from(bytes[1] - b'0') * 100
            + i16::from(bytes[2] - b'0') * 10
            + i16::from(bytes[3] - b'0');
        let month = i8::try_from((bytes[5] - b'0') * 10 + (bytes[6] - b'0')).unwrap_or(0);
        let day = i8::try_from((bytes[8] - b'0') * 10 + (bytes[9] - b'0')).unwrap_or(0);

        Self::new(year, month, day)
    }

    /// Validates this date against `1..=9999` and `jiff::civil::Date`.
    ///
    /// Rejects invalid deserialized dates such as February 30 or year 0.
    ///
    /// # Errors
    ///
    /// Returns [`CronError::InvalidCalendar`] when this date is not valid.
    pub fn validate(&self) -> Result<Date, CronError> {
        if !(1..=9999).contains(&self.year) {
            return Err(CronError::InvalidCalendar {
                reason: format!("year {} is outside 1..=9999", self.year),
            });
        }
        Date::new(self.year, self.month, self.day).map_err(|_| CronError::InvalidCalendar {
            reason: format!(
                "invalid Gregorian date {:04}-{:02}-{:02}",
                self.year, self.month, self.day
            ),
        })
    }

    /// Returns the day of the week for this date.
    ///
    /// # Errors
    ///
    /// Returns [`CronError::InvalidCalendar`] when this date is invalid.
    pub fn weekday(&self) -> Result<Weekday, CronError> {
        let date = self.validate()?;
        Ok(Weekday::from_jiff(date.weekday()))
    }

    /// Returns `true` when this date falls on Saturday or Sunday.
    ///
    /// # Errors
    ///
    /// Returns [`CronError::InvalidCalendar`] when this date is invalid.
    pub fn is_weekend(&self) -> Result<bool, CronError> {
        Ok(matches!(
            self.weekday()?,
            Weekday::Saturday | Weekday::Sunday
        ))
    }

    /// Returns half-open Coordinated Universal Time (UTC) unix millisecond bounds `[start_ms, end_ms)` for this date.
    ///
    /// Computes `start_ms` at `00:00:00.000Z` and `end_ms = start_ms + 86_400_000`.
    ///
    /// # Errors
    ///
    /// Returns [`CronError::InvalidCalendar`] when this date is invalid or precedes `1970-01-01`.
    pub fn utc_day_bounds_ms(&self) -> Result<(u64, u64), CronError> {
        let date = self.validate()?;
        if date < Date::constant(1970, 1, 1) {
            return Err(CronError::InvalidCalendar {
                reason: format!(
                    "date {:04}-{:02}-{:02} precedes Unix epoch 1970-01-01",
                    self.year, self.month, self.day
                ),
            });
        }
        let y = i64::from(date.year()) - i64::from(date.month() <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = i64::from(date.month());
        let d = i64::from(date.day());
        let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        let days_since_epoch = era * 146_097 + doe - 719_468;
        let start_ms = u64::try_from(days_since_epoch)
            .ok()
            .and_then(|days| days.checked_mul(86_400_000))
            .ok_or_else(|| CronError::InvalidCalendar {
                reason: format!(
                    "date {:04}-{:02}-{:02} overflows UTC unix milliseconds",
                    self.year, self.month, self.day
                ),
            })?;
        let end_ms =
            start_ms
                .checked_add(86_400_000)
                .ok_or_else(|| CronError::InvalidCalendar {
                    reason: format!(
                        "date {:04}-{:02}-{:02} end bound overflows u64",
                        self.year, self.month, self.day
                    ),
                })?;
        Ok((start_ms, end_ms))
    }

    /// Builds a [`CalendarDate`] from a validated `jiff::civil::Date`.
    #[must_use]
    pub(crate) fn from_jiff(date: Date) -> Self {
        Self {
            year: date.year(),
            month: date.month(),
            day: date.day(),
        }
    }
}

impl fmt::Display for CalendarDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl FromStr for CalendarDate {
    type Err = CronError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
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

impl DateRange {
    /// Constructs and validates an inclusive [`DateRange`].
    ///
    /// # Errors
    ///
    /// Returns [`CronError::InvalidCalendar`] when either date is invalid or `start > end`.
    pub fn new(start: CalendarDate, end: CalendarDate) -> Result<Self, CronError> {
        let range = Self { start, end };
        range.validate()?;
        Ok(range)
    }

    /// Validates both endpoints and checks `start <= end`.
    ///
    /// # Errors
    ///
    /// Returns [`CronError::InvalidCalendar`] when either date is invalid or `start > end`.
    pub fn validate(&self) -> Result<(), CronError> {
        self.start.validate()?;
        self.end.validate()?;
        if self.start > self.end {
            return Err(CronError::InvalidCalendar {
                reason: format!("date range start {} exceeds end {}", self.start, self.end),
            });
        }
        Ok(())
    }

    /// Returns `true` when `start <= date <= end`.
    #[must_use]
    pub fn contains(&self, date: CalendarDate) -> bool {
        date >= self.start && date <= self.end
    }
}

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
        /// Month of the year (`1..=12`).
        month: i8,
        /// Day of the month (`1..=days_in_month(2000, month)`).
        day: i8,
        /// Weekend observation rule.
        #[cfg_attr(feature = "serde", serde(default))]
        observed: ObservedRule,
    },
    /// Nth occurrence of a weekday in a month (`1..=5` from start, `-5..=-1` from end).
    NthWeekdayOfMonth {
        /// Month of the year (`1..=12`).
        month: i8,
        /// Target day of the week.
        weekday: Weekday,
        /// Occurrence index (`1..=5` from month start, `-5..=-1` from month end).
        nth: i8,
    },
    /// Single exact calendar date (one-off holiday or custom off-day).
    ExactDate(CalendarDate),
    /// Inclusive blackout, maintenance, or off date window.
    DateRange(DateRange),
}

impl HolidayRule {
    /// Validates this holiday rule.
    ///
    /// # Errors
    ///
    /// Returns [`CronError::InvalidCalendar`] when any field is out of range.
    pub fn validate(&self) -> Result<(), CronError> {
        match *self {
            Self::FixedDate { month, day, .. } => {
                if !(1..=12).contains(&month) {
                    return Err(CronError::InvalidCalendar {
                        reason: format!("fixed date month {month} is outside 1..=12"),
                    });
                }
                let max_day = days_in_month(2000, month);
                if day < 1 || day > max_day {
                    return Err(CronError::InvalidCalendar {
                        reason: format!(
                            "fixed date day {day} is outside 1..={max_day} for month {month}"
                        ),
                    });
                }
                Ok(())
            }
            Self::NthWeekdayOfMonth { month, nth, .. } => {
                if !(1..=12).contains(&month) {
                    return Err(CronError::InvalidCalendar {
                        reason: format!("nth weekday month {month} is outside 1..=12"),
                    });
                }
                if nth == 0 || !(-5..=5).contains(&nth) {
                    return Err(CronError::InvalidCalendar {
                        reason: format!("nth weekday index {nth} must be in -5..=-1 or 1..=5"),
                    });
                }
                Ok(())
            }
            Self::ExactDate(date) => {
                date.validate()?;
                Ok(())
            }
            Self::DateRange(range) => range.validate(),
        }
    }

    /// Returns `true` when this rule marks `date` as a holiday or blackout date.
    ///
    /// # Errors
    ///
    /// Returns [`CronError::InvalidCalendar`] when `date` or this rule is invalid.
    pub fn matches(&self, date: CalendarDate) -> Result<bool, CronError> {
        let target = date.validate()?;
        match *self {
            Self::FixedDate {
                month,
                day,
                observed,
            } => {
                self.validate()?;
                let prev_year = date.year.saturating_sub(1).clamp(1, 9999);
                let curr_year = date.year.clamp(1, 9999);
                let next_year = date.year.saturating_add(1).clamp(1, 9999);
                for cand_year in [prev_year, curr_year, next_year] {
                    let Ok(base) = Date::new(cand_year, month, day) else {
                        continue;
                    };
                    if observed_date(base, observed) == Some(target) {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            Self::NthWeekdayOfMonth {
                month,
                weekday,
                nth,
            } => {
                self.validate()?;
                if date.month != month || Weekday::from_jiff(target.weekday()) != weekday {
                    return Ok(false);
                }
                if nth > 0 {
                    let occ = (target.day() - 1) / 7 + 1;
                    Ok(occ == nth)
                } else {
                    let dim = days_in_month(target.year(), target.month());
                    let occ_from_end = -((dim - target.day()) / 7 + 1);
                    Ok(occ_from_end == nth)
                }
            }
            Self::ExactDate(exact) => {
                exact.validate()?;
                Ok(date == exact)
            }
            Self::DateRange(range) => {
                range.validate()?;
                Ok(range.contains(date))
            }
        }
    }
}

fn observed_date(base: Date, rule: ObservedRule) -> Option<Date> {
    match rule {
        ObservedRule::None => Some(base),
        ObservedRule::NearestWeekday => match base.weekday() {
            JiffWeekday::Saturday => base.yesterday().ok().filter(|d| d.year() >= 1),
            JiffWeekday::Sunday => base.tomorrow().ok().filter(|d| d.year() <= 9999),
            _ => Some(base),
        },
        ObservedRule::FollowingMonday => match base.weekday() {
            JiffWeekday::Saturday => base
                .tomorrow()
                .ok()
                .and_then(|d| d.tomorrow().ok())
                .filter(|d| d.year() <= 9999),
            JiffWeekday::Sunday => base.tomorrow().ok().filter(|d| d.year() <= 9999),
            _ => Some(base),
        },
    }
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

impl HolidayCalendar {
    /// Creates an empty named [`HolidayCalendar`] with `exclude_weekends = false`.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            rules: Vec::new(),
            active_windows: Vec::new(),
            exclude_weekends: false,
        }
    }

    /// Appends one [`HolidayRule`] to this calendar.
    #[must_use]
    pub fn with_rule(mut self, rule: HolidayRule) -> Self {
        self.rules.push(rule);
        self
    }

    /// Appends one inclusive active [`DateRange`] window to this calendar.
    #[must_use]
    pub fn with_active_window(mut self, window: DateRange) -> Self {
        self.active_windows.push(window);
        self
    }

    /// Sets whether Saturday and Sunday are non-working days.
    #[must_use]
    pub const fn with_exclude_weekends(mut self, exclude_weekends: bool) -> Self {
        self.exclude_weekends = exclude_weekends;
        self
    }

    /// Returns the pure-Rust United States (US) federal holiday preset (`exclude_weekends = true`).
    #[must_use]
    pub fn us_federal() -> Self {
        Self {
            name: String::from("us_federal"),
            rules: vec![
                // New Year's Day
                HolidayRule::FixedDate {
                    month: 1,
                    day: 1,
                    observed: ObservedRule::NearestWeekday,
                },
                // Martin Luther King Jr. Day
                HolidayRule::NthWeekdayOfMonth {
                    month: 1,
                    weekday: Weekday::Monday,
                    nth: 3,
                },
                // Washington's Birthday
                HolidayRule::NthWeekdayOfMonth {
                    month: 2,
                    weekday: Weekday::Monday,
                    nth: 3,
                },
                // Memorial Day
                HolidayRule::NthWeekdayOfMonth {
                    month: 5,
                    weekday: Weekday::Monday,
                    nth: -1,
                },
                // Juneteenth National Independence Day
                HolidayRule::FixedDate {
                    month: 6,
                    day: 19,
                    observed: ObservedRule::NearestWeekday,
                },
                // Independence Day
                HolidayRule::FixedDate {
                    month: 7,
                    day: 4,
                    observed: ObservedRule::NearestWeekday,
                },
                // Labor Day
                HolidayRule::NthWeekdayOfMonth {
                    month: 9,
                    weekday: Weekday::Monday,
                    nth: 1,
                },
                // Columbus Day
                HolidayRule::NthWeekdayOfMonth {
                    month: 10,
                    weekday: Weekday::Monday,
                    nth: 2,
                },
                // Veterans Day
                HolidayRule::FixedDate {
                    month: 11,
                    day: 11,
                    observed: ObservedRule::NearestWeekday,
                },
                // Thanksgiving Day
                HolidayRule::NthWeekdayOfMonth {
                    month: 11,
                    weekday: Weekday::Thursday,
                    nth: 4,
                },
                // Christmas Day
                HolidayRule::FixedDate {
                    month: 12,
                    day: 25,
                    observed: ObservedRule::NearestWeekday,
                },
            ],
            active_windows: Vec::new(),
            exclude_weekends: true,
        }
    }

    /// Returns the pure-Rust United Kingdom (UK) bank holiday preset (`exclude_weekends = true`).
    ///
    /// Applies independent [`ObservedRule::FollowingMonday`] shifts with no two-day Boxing Day
    /// Tuesday cascade. When December 25 is Saturday and December 26 is Sunday, both rules shift
    /// independently to Monday December 27. Callers that need a Tuesday December 28 substitute
    /// bank holiday or lunar holidays (such as Good Friday and Easter Monday) can append
    /// `.with_rule(HolidayRule::ExactDate(...))`.
    #[must_use]
    pub fn uk_bank() -> Self {
        Self {
            name: String::from("uk_bank"),
            rules: vec![
                // New Year's Day
                HolidayRule::FixedDate {
                    month: 1,
                    day: 1,
                    observed: ObservedRule::FollowingMonday,
                },
                // Early May Bank Holiday
                HolidayRule::NthWeekdayOfMonth {
                    month: 5,
                    weekday: Weekday::Monday,
                    nth: 1,
                },
                // Spring Bank Holiday
                HolidayRule::NthWeekdayOfMonth {
                    month: 5,
                    weekday: Weekday::Monday,
                    nth: -1,
                },
                // Summer Bank Holiday
                HolidayRule::NthWeekdayOfMonth {
                    month: 8,
                    weekday: Weekday::Monday,
                    nth: -1,
                },
                // Christmas Day
                HolidayRule::FixedDate {
                    month: 12,
                    day: 25,
                    observed: ObservedRule::FollowingMonday,
                },
                // Boxing Day
                HolidayRule::FixedDate {
                    month: 12,
                    day: 26,
                    observed: ObservedRule::FollowingMonday,
                },
            ],
            active_windows: Vec::new(),
            exclude_weekends: true,
        }
    }

    /// Validates all holiday rules and active windows in this calendar.
    ///
    /// # Errors
    ///
    /// Returns [`CronError::InvalidCalendar`] when any rule or active window is invalid.
    pub fn validate(&self) -> Result<(), CronError> {
        for rule in &self.rules {
            rule.validate()?;
        }
        for window in &self.active_windows {
            window.validate()?;
        }
        Ok(())
    }

    /// Returns `true` when `date` is a valid working day under this calendar.
    ///
    /// # Errors
    ///
    /// Returns [`CronError::InvalidCalendar`] when `date` or any rule in this calendar is invalid.
    pub fn is_working_day(&self, date: CalendarDate) -> Result<bool, CronError> {
        date.validate()?;
        if !self.active_windows.is_empty() && !self.active_windows.iter().any(|w| w.contains(date))
        {
            return Ok(false);
        }
        if self.exclude_weekends && date.is_weekend()? {
            return Ok(false);
        }
        for rule in &self.rules {
            if rule.matches(date)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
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

impl HolidayPolicy {
    /// Returns the canonical lowercase snake-case string name for this policy.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Skip => "skip",
            Self::ShiftNextBusinessDay => "shift_next_business_day",
            Self::ShiftPreviousBusinessDay => "shift_previous_business_day",
        }
    }

    /// Parses a canonical lowercase snake-case holiday policy name.
    ///
    /// # Errors
    ///
    /// Returns [`CronError::InvalidCalendar`] when `raw` is not recognized.
    pub fn from_str_name(raw: &str) -> Result<Self, CronError> {
        match raw {
            "skip" => Ok(Self::Skip),
            "shift_next_business_day" => Ok(Self::ShiftNextBusinessDay),
            "shift_previous_business_day" => Ok(Self::ShiftPreviousBusinessDay),
            other => Err(CronError::InvalidCalendar {
                reason: format!("unknown holiday policy: `{other}`"),
            }),
        }
    }
}
