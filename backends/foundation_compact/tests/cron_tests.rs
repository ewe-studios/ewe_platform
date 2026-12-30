//! Integration tests for `foundation_compact::cron`.

#![cfg(feature = "cron")]

use foundation_compact::cron::{CronError, CronExpression, CronSchedule, CronTimezone};

/// Converts a UTC `(year, month, day, hour, minute, second)` tuple to unix milliseconds.
fn utc_ms(year: i64, month: i64, day: i64, hour: i64, min: i64, sec: i64) -> u64 {
    // Howard Hinnant's civil-from-days inverse algorithm.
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
fn five_field_cron_computes_exact_next_utc_timestamps() {
    let sched = CronSchedule::parse("*/15 * * * *", "UTC").expect("valid 5-field cron");
    let start = utc_ms(2026, 5, 10, 14, 7, 30);
    let next1 = sched.next_after_ms(start).expect("next1");
    assert_eq!(next1, utc_ms(2026, 5, 10, 14, 15, 0));

    let next2 = sched.next_after_ms(next1).expect("next2");
    assert_eq!(next2, utc_ms(2026, 5, 10, 14, 30, 0));
}

#[test]
fn six_field_seconds_cron_fires_at_exact_seconds() {
    let sched = CronSchedule::parse("*/10 * * * * *", "UTC").expect("valid 6-field cron");
    let start = utc_ms(2026, 5, 10, 14, 0, 0);
    let slots = sched
        .fire_times_between(start, utc_ms(2026, 5, 10, 14, 0, 35), 10)
        .expect("fire_times_between");
    assert_eq!(
        slots,
        vec![
            utc_ms(2026, 5, 10, 14, 0, 10),
            utc_ms(2026, 5, 10, 14, 0, 20),
            utc_ms(2026, 5, 10, 14, 0, 30),
        ]
    );
}

#[test]
fn macros_hourly_daily_weekly_monthly_work() {
    let start = utc_ms(2026, 5, 10, 14, 30, 0); // Sunday, May 10, 2026

    let hourly = CronSchedule::parse("@hourly", "UTC").expect("@hourly");
    assert_eq!(
        hourly.next_after_ms(start).expect("hourly"),
        utc_ms(2026, 5, 10, 15, 0, 0)
    );

    let daily = CronSchedule::parse("@daily", "UTC").expect("@daily");
    assert_eq!(
        daily.next_after_ms(start).expect("daily"),
        utc_ms(2026, 5, 11, 0, 0, 0)
    );

    let weekly = CronSchedule::parse("@weekly", "UTC").expect("@weekly");
    assert_eq!(
        weekly.next_after_ms(start).expect("weekly"),
        utc_ms(2026, 5, 17, 0, 0, 0)
    );

    let monthly = CronSchedule::parse("@monthly", "UTC").expect("@monthly");
    assert_eq!(
        monthly.next_after_ms(start).expect("monthly"),
        utc_ms(2026, 6, 1, 0, 0, 0)
    );
}

#[test]
fn ranges_lists_steps_and_named_months_and_weekdays() {
    let sched = CronSchedule::parse("0 9 * JAN,FEB MON-FRI", "UTC").expect("named tokens");
    // 2026-01-01 is Thursday.
    let start = utc_ms(2026, 1, 1, 8, 59, 59);
    assert_eq!(
        sched.next_after_ms(start).expect("jan 1"),
        utc_ms(2026, 1, 1, 9, 0, 0)
    );

    // Day-of-week 7 and 0 both mean Sunday.
    let sun7 = CronSchedule::parse("0 0 * * 7", "UTC").expect("dow 7");
    let sun0 = CronSchedule::parse("0 0 * * 0", "UTC").expect("dow 0");
    let sat = utc_ms(2026, 5, 9, 12, 0, 0);
    assert_eq!(
        sun7.next_after_ms(sat).expect("sun7"),
        sun0.next_after_ms(sat).expect("sun0")
    );
    assert_eq!(
        sun7.next_after_ms(sat).expect("sun7 value"),
        utc_ms(2026, 5, 10, 0, 0, 0)
    );
}

#[test]
fn leap_year_feb_29_skips_non_leap_years() {
    let sched = CronSchedule::parse("0 12 29 2 *", "UTC").expect("feb 29");
    let start = utc_ms(2025, 1, 1, 0, 0, 0);
    let next = sched.next_after_ms(start).expect("next feb 29");
    assert_eq!(next, utc_ms(2028, 2, 29, 12, 0, 0));
}

#[test]
fn fixed_offset_timezone_evaluates_local_wall_time() {
    // 09:00 at +02:00 equals 07:00 UTC.
    let sched = CronSchedule::parse("0 9 * * *", "+02:00").expect("fixed offset");
    assert_eq!(
        sched.timezone(),
        &CronTimezone::FixedOffset {
            offset_seconds: 7_200
        }
    );
    let start = utc_ms(2026, 5, 10, 6, 30, 0);
    assert_eq!(
        sched.next_after_ms(start).expect("09:00 +02:00"),
        utc_ms(2026, 5, 10, 7, 0, 0)
    );

    // 09:00 at -05:30 equals 14:30 UTC.
    let neg = CronSchedule::parse("0 9 * * *", "-05:30").expect("negative offset");
    assert_eq!(
        neg.next_after_ms(utc_ms(2026, 5, 10, 14, 0, 0))
            .expect("09:00 -05:30"),
        utc_ms(2026, 5, 10, 14, 30, 0)
    );
}

#[test]
fn iana_timezone_dst_spring_forward_gap_skips_non_existent_local_time() {
    // America/New_York springs forward on 2026-03-08 at 02:00 -> 03:00 EDT (-04:00).
    // Local 02:30 does not exist on 2026-03-08, so it must skip to 2026-03-09 02:30 EDT (06:30 UTC).
    let sched = CronSchedule::parse("30 2 * * *", "America/New_York").expect("NY spring-forward");
    let before_gap = utc_ms(2026, 3, 8, 6, 0, 0); // 01:00 EST
    let next = sched.next_after_ms(before_gap).expect("skip gap");
    assert_eq!(next, utc_ms(2026, 3, 9, 6, 30, 0));
}

#[test]
fn iana_timezone_dst_fall_back_overlap_fires_once_at_earliest_occurrence() {
    // America/New_York falls back on 2026-11-01 at 02:00 EDT -> 01:00 EST.
    // Local 01:30 occurs twice: 05:30 UTC (EDT) and 06:30 UTC (EST).
    // Must fire once at 05:30 UTC, then advance to 2026-11-02 01:30 EST (06:30 UTC).
    let sched = CronSchedule::parse("30 1 * * *", "America/New_York").expect("NY fall-back");
    let before_fold = utc_ms(2026, 11, 1, 5, 0, 0); // 01:00 EDT
    let first = sched.next_after_ms(before_fold).expect("first 01:30");
    assert_eq!(first, utc_ms(2026, 11, 1, 5, 30, 0));

    let second = sched.next_after_ms(first).expect("next day 01:30");
    assert_eq!(second, utc_ms(2026, 11, 2, 6, 30, 0));

    // Even if queried at 06:00 UTC (the repeated 01:00 EST), it must NOT fire at 06:30 UTC.
    let mid_repeat = utc_ms(2026, 11, 1, 6, 0, 0);
    let after_repeat = sched.next_after_ms(mid_repeat).expect("after repeat");
    assert_eq!(after_repeat, utc_ms(2026, 11, 2, 6, 30, 0));
}

#[test]
fn invalid_expressions_and_timezones_return_typed_errors() {
    assert!(matches!(
        CronExpression::parse(""),
        Err(CronError::InvalidExpression { .. })
    ));
    assert!(matches!(
        CronExpression::parse("* * *"),
        Err(CronError::InvalidExpression { .. })
    ));
    assert!(matches!(
        CronExpression::parse("@unknown"),
        Err(CronError::InvalidExpression { .. })
    ));
    assert!(matches!(
        CronExpression::parse("60 * * * *"),
        Err(CronError::InvalidField {
            field: "minute",
            ..
        })
    ));
    assert!(matches!(
        CronExpression::parse("*/0 * * * *"),
        Err(CronError::InvalidField {
            field: "minute",
            ..
        })
    ));
    assert!(matches!(
        CronExpression::parse("5-2 * * * *"),
        Err(CronError::InvalidField {
            field: "minute",
            ..
        })
    ));
    assert!(matches!(
        CronSchedule::parse("* * * * *", "Mars/Olympus_Mons"),
        Err(CronError::InvalidTimezone { .. })
    ));
    assert!(matches!(
        CronSchedule::parse("* * * * *", "+25:00"),
        Err(CronError::InvalidTimezone { .. })
    ));
    // Impossible date: February 31 never exists.
    let feb31 = CronSchedule::parse("0 0 31 2 *", "UTC").expect("parses syntactically");
    assert_eq!(
        feb31.next_after_ms(utc_ms(2026, 1, 1, 0, 0, 0)),
        Err(CronError::NoMatchingTime)
    );
}
