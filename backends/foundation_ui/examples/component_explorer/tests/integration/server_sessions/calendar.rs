//! Check independent calendar state through signed actions.
use super::{named, Panel};
use foundation_core::valtron::valtron_test;
use foundation_ui::components::fields::CalendarDate;

#[valtron_test]
async fn signed_calendar_preserves_selections_across_leap_year_navigation() {
    let ctx = foundation_core::env::host();
    ctx.store(component_explorer::CalendarToday(
        CalendarDate::new(2026, 12, 16).unwrap(),
    ));
    let mut panel = Panel::open_with_context("Calendar", ctx).await;
    let available = "calendar-disabled-2026-12-15";
    let blocked = "calendar-disabled-2026-12-16";
    let winter = "calendar-multiple-2027-01-05";
    let leap = "calendar-single-2028-02-29";
    assert_eq!(
        named(&panel.view, "calendar-single-month")["text"],
        "December"
    );
    assert!(named(&panel.view, blocked)["actions"]["TAP"].is_null());
    for id in [
        available,
        winter,
        "calendar-single-year",
        "calendar-single-pick-year-2028",
        "calendar-single-month",
        "calendar-single-pick-month-2",
        leap,
    ] {
        panel.tap(id).await;
    }
    for id in [available, winter, leap] {
        assert_eq!(named(&panel.view, id)["props"]["CHECKED"], "true", "{id}");
    }
    assert!(named(&panel.view, blocked)["actions"]["TAP"].is_null());
    assert_eq!(
        named(&panel.view, "calendar-single-month")["text"],
        "February"
    );
}

#[valtron_test]
async fn signed_calendar_opens_the_month_of_the_host_clock() {
    use chrono::TimeZone;
    use std::sync::{atomic::AtomicU64, Arc};
    let ctx = foundation_core::env::host();
    let noon = chrono::Local
        .with_ymd_and_hms(2026, 12, 16, 12, 0, 0)
        .single()
        .unwrap();
    let clock = super::SessionClock {
        start: ctx.clock().now(),
        seconds: AtomicU64::new(u64::try_from(noon.timestamp()).unwrap()),
    };
    let panel = Panel::open_with_context("Calendar", ctx.with_clock(Arc::new(clock))).await;
    assert_eq!(
        named(&panel.view, "calendar-single-month")["text"],
        "December"
    );
    assert_eq!(named(&panel.view, "calendar-single-year")["text"], "2026");
    let today = named(&panel.view, "calendar-single-2026-12-16");
    assert!(today["props"]["UTILITY_CLASSES"]
        .as_str()
        .unwrap()
        .split_whitespace()
        .any(|class| class == "calendar-today"));
}
