//! Integration tests for `foundation_compact::cron` holiday calendars and active windows.

#![cfg(feature = "cron")]

use foundation_compact::cron::{
    CalendarDate, CronError, CronSchedule, CronTimezone, DateRange, HolidayCalendar, HolidayPolicy,
    HolidayRule, ObservedRule, Weekday,
};

/// Converts a UTC `(year, month, day, hour, minute, second)` tuple to unix milliseconds.
fn utc_ms(year: i64, month: i64, day: i64, hour: i64, min: i64, sec: i64) -> u64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = month;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let total_secs = days * 86_400 + hour * 3_600 + min * 60 + sec;
    u64::try_from(total_secs * 1_000).expect("positive unix timestamp")
}

#[test]
fn calendar_date_parses_iso_8601_and_rejects_invalid_dates() {
    let valid = CalendarDate::parse("2026-07-04").expect("valid ISO-8601 date");
    assert_eq!(valid, CalendarDate::new(2026, 7, 4).expect("new"));
    assert_eq!(valid.to_string(), "2026-07-04");
    assert_eq!(valid.weekday().expect("weekday"), Weekday::Saturday);
    assert!(valid.is_weekend().expect("weekend"));

    let leap = "2024-02-29".parse::<CalendarDate>().expect("leap day");
    assert_eq!(leap.to_string(), "2024-02-29");
    assert!(!leap.is_weekend().expect("weekday"));

    for bad in [
        "2026-02-30",
        "2026-02-29",
        "2026-7-4",
        "2026/07/04",
        "0000-01-01",
        "10000-01-01",
        "abcd-01-01",
        "",
    ] {
        assert!(
            matches!(
                CalendarDate::parse(bad),
                Err(CronError::InvalidCalendar { .. })
            ),
            "expected InvalidCalendar for `{bad}`"
        );
    }

    assert!(matches!(
        CalendarDate::new(0, 1, 1),
        Err(CronError::InvalidCalendar { .. })
    ));
    assert!(matches!(
        CalendarDate::new(10000, 1, 1),
        Err(CronError::InvalidCalendar { .. })
    ));

    let raw_invalid = CalendarDate {
        year: 2026,
        month: 2,
        day: 30,
    };
    assert!(matches!(
        raw_invalid.validate(),
        Err(CronError::InvalidCalendar { .. })
    ));
}

#[test]
fn calendar_date_utc_day_bounds_ms_handles_epoch_leap_day_max_date_and_errors() {
    let epoch = CalendarDate::parse("1970-01-01").expect("epoch");
    assert_eq!(
        epoch.utc_day_bounds_ms().expect("epoch bounds"),
        (0, 86_400_000)
    );

    let leap_day = CalendarDate::parse("2024-02-29").expect("leap day");
    let expected_leap_start = utc_ms(2024, 2, 29, 0, 0, 0);
    assert_eq!(
        leap_day.utc_day_bounds_ms().expect("leap bounds"),
        (expected_leap_start, expected_leap_start + 86_400_000)
    );
    assert_eq!(
        expected_leap_start + 86_400_000,
        utc_ms(2024, 3, 1, 0, 0, 0)
    );

    let max_date = CalendarDate::parse("9999-12-31").expect("max date");
    let expected_max_start = utc_ms(9999, 12, 31, 0, 0, 0);
    assert_eq!(
        max_date.utc_day_bounds_ms().expect("max bounds"),
        (expected_max_start, expected_max_start + 86_400_000)
    );

    for bad_date in [
        CalendarDate::new(1969, 12, 31).expect("pre-epoch"),
        CalendarDate::new(1, 1, 1).expect("year 1"),
        CalendarDate {
            year: 2026,
            month: 2,
            day: 30,
        },
        CalendarDate {
            year: 0,
            month: 1,
            day: 1,
        },
    ] {
        assert!(
            matches!(
                bad_date.utc_day_bounds_ms(),
                Err(CronError::InvalidCalendar { .. })
            ),
            "expected InvalidCalendar for {bad_date:?}"
        );
    }
}

#[test]
fn date_range_validates_bounds_and_contains_inclusively() {
    let start = CalendarDate::parse("2026-11-01").expect("start");
    let end = CalendarDate::parse("2026-12-31").expect("end");
    let range = DateRange::new(start, end).expect("valid range");

    assert!(range.contains(start));
    assert!(range.contains(end));
    assert!(range.contains(CalendarDate::parse("2026-11-15").expect("mid")));
    assert!(!range.contains(CalendarDate::parse("2026-10-31").expect("before")));
    assert!(!range.contains(CalendarDate::parse("2027-01-01").expect("after")));

    let single = DateRange::new(start, start).expect("single-day range");
    assert!(single.contains(start));

    assert!(matches!(
        DateRange::new(end, start),
        Err(CronError::InvalidCalendar { .. })
    ));
}

#[test]
fn observed_fixed_date_rules_shift_across_weekends_and_year_boundaries() {
    // Jan 1, 2022 is Saturday -> NearestWeekday shifts to Friday 2021-12-31 (replaces Saturday).
    let ny_nearest = HolidayRule::FixedDate {
        month: 1,
        day: 1,
        observed: ObservedRule::NearestWeekday,
    };
    assert!(ny_nearest
        .matches(CalendarDate::parse("2021-12-31").expect("fri"))
        .expect("match"));
    assert!(!ny_nearest
        .matches(CalendarDate::parse("2022-01-01").expect("sat"))
        .expect("replaces weekend"));

    // July 4, 2021 is Sunday -> FollowingMonday shifts to Monday 2021-07-05 (replaces Sunday).
    let july4_mon = HolidayRule::FixedDate {
        month: 7,
        day: 4,
        observed: ObservedRule::FollowingMonday,
    };
    assert!(july4_mon
        .matches(CalendarDate::parse("2021-07-05").expect("mon"))
        .expect("match"));
    assert!(!july4_mon
        .matches(CalendarDate::parse("2021-07-04").expect("sun"))
        .expect("replaces weekend"));

    // Dec 31, 2022 is Saturday -> FollowingMonday shifts across year boundary to Monday 2023-01-02.
    let dec31_mon = HolidayRule::FixedDate {
        month: 12,
        day: 31,
        observed: ObservedRule::FollowingMonday,
    };
    assert!(dec31_mon
        .matches(CalendarDate::parse("2023-01-02").expect("mon"))
        .expect("cross-year match"));
    assert!(!dec31_mon
        .matches(CalendarDate::parse("2022-12-31").expect("sat"))
        .expect("replaces weekend"));

    // Feb 29 matches only in leap years.
    let leap_rule = HolidayRule::FixedDate {
        month: 2,
        day: 29,
        observed: ObservedRule::None,
    };
    assert!(leap_rule
        .matches(CalendarDate::parse("2024-02-29").expect("leap"))
        .expect("leap match"));
    assert!(!leap_rule
        .matches(CalendarDate::parse("2026-02-28").expect("non-leap"))
        .expect("non-leap no match"));
}

#[test]
fn us_federal_and_uk_bank_presets_evaluate_deterministically() {
    let us = HolidayCalendar::us_federal();
    us.validate().expect("us_federal valid");

    // 2026 US federal holidays.
    for holiday in [
        "2026-01-01", // New Year's Day (Thu)
        "2026-01-19", // MLK Jr. Day (3rd Mon Jan)
        "2026-02-16", // Washington's Birthday (3rd Mon Feb)
        "2026-05-25", // Memorial Day (last Mon May)
        "2026-06-19", // Juneteenth (Fri)
        "2026-07-03", // Independence Day observed (Fri, since Jul 4 is Sat)
        "2026-09-07", // Labor Day (1st Mon Sep)
        "2026-10-12", // Columbus Day (2nd Mon Oct)
        "2026-11-11", // Veterans Day (Wed)
        "2026-11-26", // Thanksgiving (4th Thu Nov)
        "2026-12-25", // Christmas Day (Fri)
    ] {
        let d = CalendarDate::parse(holiday).expect("date");
        assert!(
            !us.is_working_day(d).expect("is_working_day"),
            "expected {holiday} to be a US federal holiday"
        );
    }
    assert!(us
        .is_working_day(CalendarDate::parse("2026-07-02").expect("thu"))
        .expect("working"));
    assert!(us
        .is_working_day(CalendarDate::parse("2026-07-06").expect("mon"))
        .expect("working"));

    // UK bank holiday preset: Dec 25, 2021 (Sat) and Dec 26, 2021 (Sun) both shift independently to Mon Dec 27.
    let uk = HolidayCalendar::uk_bank();
    uk.validate().expect("uk_bank valid");
    assert!(!uk
        .is_working_day(CalendarDate::parse("2021-12-27").expect("mon"))
        .expect("observed mon"));
    assert!(uk
        .is_working_day(CalendarDate::parse("2021-12-28").expect("tue"))
        .expect("no automatic tuesday cascade"));

    let uk_with_tue = uk.with_rule(HolidayRule::ExactDate(
        CalendarDate::parse("2021-12-28").expect("tue"),
    ));
    assert!(!uk_with_tue
        .is_working_day(CalendarDate::parse("2021-12-28").expect("tue"))
        .expect("custom exact date"));
}

#[test]
fn holiday_rule_validation_rejects_out_of_range_fields() {
    for rule in [
        HolidayRule::FixedDate {
            month: 0,
            day: 1,
            observed: ObservedRule::None,
        },
        HolidayRule::FixedDate {
            month: 2,
            day: 30,
            observed: ObservedRule::None,
        },
        HolidayRule::NthWeekdayOfMonth {
            month: 13,
            weekday: Weekday::Monday,
            nth: 1,
        },
        HolidayRule::NthWeekdayOfMonth {
            month: 5,
            weekday: Weekday::Monday,
            nth: 0,
        },
        HolidayRule::NthWeekdayOfMonth {
            month: 5,
            weekday: Weekday::Monday,
            nth: 6,
        },
        HolidayRule::NthWeekdayOfMonth {
            month: 5,
            weekday: Weekday::Monday,
            nth: -6,
        },
    ] {
        assert!(matches!(
            rule.validate(),
            Err(CronError::InvalidCalendar { .. })
        ));
    }

    // 5th Monday in February 2026 does not exist -> matches no date in February.
    let fifth_mon = HolidayRule::NthWeekdayOfMonth {
        month: 2,
        weekday: Weekday::Monday,
        nth: 5,
    };
    fifth_mon.validate().expect("valid rule");
    for day in 1..=28 {
        let d = CalendarDate::new(2026, 2, day).expect("feb day");
        assert!(!fifth_mon.matches(d).expect("no 5th monday"));
    }
}

#[test]
fn blackout_ranges_and_active_windows_gate_working_days() {
    let cal = HolidayCalendar::new("q4_ops")
        .with_active_window(
            DateRange::new(
                CalendarDate::parse("2026-11-01").expect("start"),
                CalendarDate::parse("2026-12-31").expect("end"),
            )
            .expect("window"),
        )
        .with_rule(HolidayRule::DateRange(
            DateRange::new(
                CalendarDate::parse("2026-12-24").expect("blackout start"),
                CalendarDate::parse("2026-12-26").expect("blackout end"),
            )
            .expect("blackout"),
        ));

    assert!(!cal
        .is_working_day(CalendarDate::parse("2026-10-31").expect("before"))
        .expect("check"));
    assert!(cal
        .is_working_day(CalendarDate::parse("2026-11-02").expect("inside"))
        .expect("check"));
    assert!(!cal
        .is_working_day(CalendarDate::parse("2026-12-25").expect("blackout"))
        .expect("check"));
    assert!(!cal
        .is_working_day(CalendarDate::parse("2027-01-04").expect("after"))
        .expect("check"));
}

#[test]
fn holiday_policy_skip_skips_observed_holiday_and_weekend_in_iana_tz() {
    let sched = CronSchedule::parse("0 9 * * *", "America/New_York").expect("schedule");
    let cal = HolidayCalendar::us_federal();

    // 2026-07-02 14:00 UTC = 10:00 EDT (Thursday).
    // Friday 2026-07-03 is observed Independence Day, Jul 4 Sat, Jul 5 Sun -> next is Mon 2026-07-06 09:00 EDT (13:00 UTC).
    let after = utc_ms(2026, 7, 2, 14, 0, 0);
    let next = sched
        .next_after_ms_with_calendar(after, &cal, HolidayPolicy::Skip, 366)
        .expect("eval");
    assert_eq!(next, Some(utc_ms(2026, 7, 6, 13, 0, 0)));
}

#[test]
fn holiday_policy_shift_next_business_day_shifts_holiday_match() {
    let sched = CronSchedule::parse("0 9 1 * *", "UTC").expect("monthly 1st 09:00 UTC");
    let cal = HolidayCalendar::us_federal();

    // 2026-01-01 is Thursday (New Year's Day) -> shifts to Friday 2026-01-02 09:00 UTC.
    let after = utc_ms(2025, 12, 15, 0, 0, 0);
    let next = sched
        .next_after_ms_with_calendar(after, &cal, HolidayPolicy::ShiftNextBusinessDay, 366)
        .expect("eval");
    assert_eq!(next, Some(utc_ms(2026, 1, 2, 9, 0, 0)));

    // Only raw cron matches strictly after after_ms shift:
    // querying at 2026-01-01 10:00 UTC does NOT retroactively shift 2026-01-01 09:00 UTC;
    // it evaluates 2026-02-01 09:00 UTC (Sunday) -> shifts to Monday 2026-02-02 09:00 UTC.
    let after_jan1 = utc_ms(2026, 1, 1, 10, 0, 0);
    let next_feb = sched
        .next_after_ms_with_calendar(after_jan1, &cal, HolidayPolicy::ShiftNextBusinessDay, 366)
        .expect("eval");
    assert_eq!(next_feb, Some(utc_ms(2026, 2, 2, 9, 0, 0)));
}

#[test]
fn holiday_policy_shift_previous_business_day_shifts_or_skips() {
    let sched = CronSchedule::parse("0 9 1 * *", "UTC").expect("monthly 1st 09:00 UTC");
    let cal = HolidayCalendar::us_federal();

    // After 2025-12-30 09:00 UTC: Thursday 2026-01-01 shifts backward to Wednesday 2025-12-31 09:00 UTC.
    let after1 = utc_ms(2025, 12, 30, 9, 0, 0);
    let first = sched
        .next_after_ms_with_calendar(after1, &cal, HolidayPolicy::ShiftPreviousBusinessDay, 366)
        .expect("first");
    assert_eq!(first, Some(utc_ms(2025, 12, 31, 9, 0, 0)));

    // After 2025-12-31 09:00 UTC: 2026-01-01 would shift to 2025-12-31 09:00 (not > after_ms),
    // so it skips to Sunday 2026-02-01 09:00 UTC -> shifts backward to Friday 2026-01-30 09:00 UTC.
    let second = sched
        .next_after_ms_with_calendar(
            first.expect("first"),
            &cal,
            HolidayPolicy::ShiftPreviousBusinessDay,
            366,
        )
        .expect("second");
    assert_eq!(second, Some(utc_ms(2026, 1, 30, 9, 0, 0)));
}

#[test]
fn bounded_search_returns_none_without_spin_when_no_working_day_exists() {
    // Per-second cron would spin if non-working days were stepped second by second.
    let sched = CronSchedule::parse("* * * * * *", "UTC").expect("per-second cron");
    let expired_window = HolidayCalendar::new("expired_2025").with_active_window(
        DateRange::new(
            CalendarDate::parse("2025-01-01").expect("start"),
            CalendarDate::parse("2025-12-31").expect("end"),
        )
        .expect("window"),
    );

    let after = utc_ms(2026, 1, 1, 0, 0, 0);
    for policy in [
        HolidayPolicy::Skip,
        HolidayPolicy::ShiftNextBusinessDay,
        HolidayPolicy::ShiftPreviousBusinessDay,
    ] {
        assert_eq!(
            sched
                .next_after_ms_with_calendar(after, &expired_window, policy, 366)
                .expect("bounded"),
            None,
            "expected None for {policy:?}"
        );
    }

    // max_search_days == 0 returns Ok(None) immediately.
    let empty_cal = HolidayCalendar::new("empty");
    assert_eq!(
        sched
            .next_after_ms_with_calendar(after, &empty_cal, HolidayPolicy::Skip, 0)
            .expect("zero horizon"),
        None
    );
}

#[test]
fn fire_times_between_with_calendar_deduplicates_shifted_times() {
    // Daily 09:00 UTC, weekends excluded.
    // 2026-07-03 (Fri, working), 2026-07-04 (Sat), 2026-07-05 (Sun), 2026-07-06 (Mon, working).
    let sched = CronSchedule::parse("0 9 * * *", "UTC").expect("daily");
    let cal = HolidayCalendar::new("weekends_only").with_exclude_weekends(true);

    let from = utc_ms(2026, 7, 3, 8, 0, 0);
    let to = utc_ms(2026, 7, 7, 9, 0, 0);

    let next_shifted = sched
        .fire_times_between_with_calendar(
            from,
            to,
            &cal,
            HolidayPolicy::ShiftNextBusinessDay,
            30,
            10,
        )
        .expect("shift next");
    assert_eq!(
        next_shifted,
        vec![
            utc_ms(2026, 7, 3, 9, 0, 0),
            utc_ms(2026, 7, 6, 9, 0, 0),
            utc_ms(2026, 7, 7, 9, 0, 0),
        ]
    );

    let prev_shifted = sched
        .fire_times_between_with_calendar(
            from,
            to,
            &cal,
            HolidayPolicy::ShiftPreviousBusinessDay,
            30,
            10,
        )
        .expect("shift prev");
    assert_eq!(
        prev_shifted,
        vec![
            utc_ms(2026, 7, 3, 9, 0, 0),
            utc_ms(2026, 7, 6, 9, 0, 0),
            utc_ms(2026, 7, 7, 9, 0, 0),
        ]
    );
}

#[test]
fn calendar_evaluation_preserves_dst_spring_forward_and_fall_back_rules() {
    let tz = CronTimezone::parse("America/New_York").expect("tz");
    let cal = HolidayCalendar::new("none");

    // Spring-forward: 2026-03-08 02:30 does not exist -> skips to 2026-03-09 02:30 EDT (06:30 UTC).
    let spring = CronSchedule::parse("30 2 * * *", "America/New_York").expect("spring");
    let next = spring
        .next_fire_time_with_calendar(
            utc_ms(2026, 3, 8, 6, 0, 0),
            &tz,
            &cal,
            HolidayPolicy::Skip,
            30,
        )
        .expect("spring eval");
    assert_eq!(next, Some(utc_ms(2026, 3, 9, 6, 30, 0)));

    // Fall-back: 2026-11-01 01:30 fires once at earliest instant (05:30 UTC).
    let fall = CronSchedule::parse("30 1 * * *", "America/New_York").expect("fall");
    let first = fall
        .next_fire_time_with_calendar(
            utc_ms(2026, 11, 1, 5, 0, 0),
            &tz,
            &cal,
            HolidayPolicy::Skip,
            30,
        )
        .expect("fall eval 1");
    assert_eq!(first, Some(utc_ms(2026, 11, 1, 5, 30, 0)));

    let second = fall
        .next_fire_time_with_calendar(
            utc_ms(2026, 11, 1, 6, 0, 0),
            &tz,
            &cal,
            HolidayPolicy::Skip,
            30,
        )
        .expect("fall eval 2");
    assert_eq!(second, Some(utc_ms(2026, 11, 2, 6, 30, 0)));
}

#[test]
fn holiday_policy_string_round_trip_and_invalid_name() {
    for (policy, expected) in [
        (HolidayPolicy::Skip, "skip"),
        (
            HolidayPolicy::ShiftNextBusinessDay,
            "shift_next_business_day",
        ),
        (
            HolidayPolicy::ShiftPreviousBusinessDay,
            "shift_previous_business_day",
        ),
    ] {
        assert_eq!(policy.as_str(), expected);
        assert_eq!(
            HolidayPolicy::from_str_name(expected).expect("parse"),
            policy
        );
    }
    assert!(matches!(
        HolidayPolicy::from_str_name("unknown"),
        Err(CronError::InvalidCalendar { .. })
    ));
}

#[cfg(feature = "serde")]
#[test]
fn serde_round_trip_calendar_types() {
    use serde_test::{assert_tokens, Token};

    assert_tokens(
        &Weekday::Wednesday,
        &[Token::UnitVariant {
            name: "Weekday",
            variant: "wednesday",
        }],
    );
    assert_tokens(
        &ObservedRule::NearestWeekday,
        &[Token::UnitVariant {
            name: "ObservedRule",
            variant: "nearest_weekday",
        }],
    );
    assert_tokens(
        &HolidayPolicy::ShiftNextBusinessDay,
        &[Token::UnitVariant {
            name: "HolidayPolicy",
            variant: "shift_next_business_day",
        }],
    );

    let date = CalendarDate::new(2026, 7, 4).expect("date");
    assert_tokens(
        &date,
        &[
            Token::Struct {
                name: "CalendarDate",
                len: 3,
            },
            Token::Str("year"),
            Token::I16(2026),
            Token::Str("month"),
            Token::I8(7),
            Token::Str("day"),
            Token::I8(4),
            Token::StructEnd,
        ],
    );

    let rule = HolidayRule::FixedDate {
        month: 7,
        day: 4,
        observed: ObservedRule::NearestWeekday,
    };
    assert_tokens(
        &rule,
        &[
            Token::Struct {
                name: "HolidayRule",
                len: 4,
            },
            Token::Str("kind"),
            Token::Str("fixed_date"),
            Token::Str("month"),
            Token::I8(7),
            Token::Str("day"),
            Token::I8(4),
            Token::Str("observed"),
            Token::UnitVariant {
                name: "ObservedRule",
                variant: "nearest_weekday",
            },
            Token::StructEnd,
        ],
    );
}
