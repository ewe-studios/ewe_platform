//! Check date drafts, independent picker values and the shared change results.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::{explorer, type_into};

async fn detail(server: bool) -> HeadlessDesktop {
    let mut host = explorer(server).await;
    enter(&mut host, "catalog-components");
    enter(&mut host, "DatePicker");
    host
}

fn enter(host: &mut HeadlessDesktop, name: &str) {
    assert!(host.enter_named(name), "Activate {name}");
    host.redraw();
}

fn click(host: &mut HeadlessDesktop, name: &str) {
    let point = host
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Measure {name}"))
        .center();
    host.pointer_press(point);
    host.pointer_release(point);
    host.redraw();
}

fn text(host: &mut HeadlessDesktop, name: &str, value: &str) {
    assert_eq!(host.named_text(name).as_deref(), Some(value), "{name}");
}

fn accessible_day(host: &HeadlessDesktop, label: &str, selected: bool) {
    let tree: serde_json::Value =
        serde_json::from_str(&host.current_accessibility_tree().unwrap()).unwrap();
    let day = tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .map(|node| &node["aria"])
        .find(|aria| aria["role"] == "Button" && aria["label"] == label)
        .unwrap_or_else(|| panic!("Find {label}"));
    assert_eq!(day["toggled"], if selected { "True" } else { "False" });
}

// WHY: A first endpoint must stay pending until the user completes the range.
// WHAT: Select across months, reject a blocked day, commit once and cancel a new draft.
#[valtron_test]
async fn partial_range_preserves_the_committed_value_and_other_pickers() {
    for server in [false, true] {
        let mut host = detail(server).await;
        let opener = "date-picker-range-open";
        let confirm = "date-picker-range-confirm";
        let first = "date-picker-range-calendar-2028-02-29";
        let blocked = "date-picker-range-calendar-2028-03-02";
        enter(&mut host, opener);
        assert_eq!(host.named_expanded(opener), Some(true));
        assert!(!host.focus_named(confirm));
        click(&mut host, first);
        accessible_day(&host, "February 2028, day 29", true);
        assert_eq!(
            host.named_value("date-picker-range").as_deref(),
            Some("2028-02-29")
        );
        assert!(!host.focus_named(confirm));
        assert!(!host.focus_named(blocked));
        click(&mut host, blocked);
        assert!(!host.focus_named(confirm));
        text(&mut host, "date-picker-changes", "Changes: 0");
        enter(&mut host, "date-picker-range-calendar-2028-03-03");
        assert_eq!(
            host.named_value("date-picker-range").as_deref(),
            Some("2028-02-29 – 2028-03-03")
        );
        enter(&mut host, confirm);
        assert_eq!(host.focused_name().as_deref(), Some(opener));
        assert_eq!(host.named_expanded(opener), Some(false));
        text(&mut host, "date-picker-result", "2028-02-29 – 2028-03-03");
        enter(&mut host, opener);
        enter(&mut host, "date-picker-range-calendar-2028-03-01");
        assert!(!host.focus_named(confirm));
        host.press_key("escape");
        host.redraw();
        assert_eq!(host.focused_name().as_deref(), Some(opener));
        text(&mut host, "date-picker-result", "2028-02-29 – 2028-03-03");
        text(&mut host, "date-picker-changes", "Changes: 1");
        text(&mut host, "date-picker-default-value", "2028-03-08");
        text(
            &mut host,
            "date-picker-filled-value",
            "2028-03-08 – 2028-03-12",
        );
    }
}

// WHY: Presets and clear actions must update only their own picker and the shared result.
// WHAT: Check all offsets across leap day and the previous year.
#[valtron_test]
async fn presets_and_clear_work_for_single_and_both_range_pickers() {
    for server in [false, true] {
        let mut host = detail(server).await;
        for (days, date) in [(1, "2028-03-07"), (7, "2028-03-01"), (30, "2028-02-07")] {
            enter(&mut host, &format!("date-picker-default-last-{days}"));
            text(&mut host, "date-picker-default-value", date);
            text(&mut host, "date-picker-result", date);
        }
        enter(&mut host, "date-picker-default-clear");
        text(&mut host, "date-picker-default-value", "Choose a date");
        for name in ["filled", "range"] {
            for (days, start) in [
                (7, "2028-03-01"),
                (14, "2028-02-23"),
                (30, "2028-02-07"),
                (90, "2027-12-09"),
            ] {
                enter(&mut host, &format!("date-picker-{name}-last-{days}"));
                let expected = format!("{start} – 2028-03-08");
                text(&mut host, &format!("date-picker-{name}-value"), &expected);
                text(&mut host, "date-picker-result", &expected);
            }
            enter(&mut host, &format!("date-picker-{name}-clear"));
            text(
                &mut host,
                &format!("date-picker-{name}-value"),
                "Range mode picker",
            );
        }
        enter(&mut host, "date-picker-filled-open");
        enter(&mut host, "date-picker-filled-calendar-2028-02-29");
        enter(&mut host, "date-picker-filled-calendar-2028-03-08");
        enter(&mut host, "date-picker-filled-confirm");
        text(
            &mut host,
            "date-picker-filled-value",
            "2028-02-29 – 2028-03-08",
        );
    }
}

// WHY: Each exclusion rule has different boundaries.
// WHAT: Attempt disabled days by pointer and keyboard. Commit a permitted neighbor.
#[valtron_test]
async fn disabled_days_reject_input_without_changes() {
    for server in [false, true] {
        let mut host = detail(server).await;
        for (index, (name, blocked, allowed)) in [
            ("default", [11, 12], 10),
            ("interval", [7, 14], 13),
            ("excluded", [8, 15], 16),
            ("custom", [1, 5], 6),
        ]
        .into_iter()
        .enumerate()
        {
            let prefix = format!("date-picker-{name}");
            enter(&mut host, &format!("{prefix}-open"));
            for day in blocked {
                let id = format!("{prefix}-calendar-2028-03-{day:02}");
                assert!(!host.focus_named(&id));
                click(&mut host, &id);
                accessible_day(&host, &format!("March 2028, day {day}"), false);
                assert!(!host.focus_named(&format!("{prefix}-confirm")));
            }
            text(
                &mut host,
                "date-picker-changes",
                &format!("Changes: {index}"),
            );
            let date = format!("2028-03-{allowed:02}");
            click(&mut host, &format!("{prefix}-calendar-{date}"));
            enter(&mut host, &format!("{prefix}-confirm"));
            text(&mut host, &format!("{prefix}-value"), &date);
        }
        text(&mut host, "date-picker-changes", "Changes: 4");
    }
}

// WHY: A time change must preserve the date and apply immediately.
// WHAT: Edit each precision and change the period on the twelve-hour clock.
#[valtron_test]
async fn date_and_time_editors_apply_changes_independently() {
    for server in [false, true] {
        let mut host = detail(server).await;
        for (name, part, expected) in [
            ("minute", "minute", "09:01:00"),
            ("seconds", "second", "09:00:01"),
            ("twelve", "hour", "12:00:00"),
        ] {
            let prefix = format!("date-picker-{name}");
            enter(&mut host, &format!("{prefix}-open"));
            click(&mut host, &format!("{prefix}-calendar-2028-03-09"));
            enter(&mut host, &format!("{prefix}-confirm"));
            let steps = if name == "twelve" { 3 } else { 1 };
            for _ in 0..steps {
                assert!(host.focus_named(&format!("{prefix}-time-{part}")));
                host.press_key("up");
                host.redraw();
            }
            text(
                &mut host,
                "date-picker-time-result",
                &format!("2028-03-09 {expected}"),
            );
        }
        text(&mut host, "date-picker-twelve-value", "2028-03-09 12:00 PM");
        enter(&mut host, "date-picker-seconds-clear");
        text(&mut host, "date-picker-seconds-value", "With seconds");
        enter(&mut host, "date-picker-twelve-clear");
        text(&mut host, "date-picker-twelve-value", "12-hour clock");
        text(&mut host, "date-picker-minute-value", "2028-03-09 09:01");
    }
}

// WHY: The birthday limit must also apply to typed dates.
// WHAT: Reject dates outside the year range and accept both boundary years.
#[valtron_test]
async fn birthday_limits_apply_to_typed_dates() {
    for server in [false, true] {
        for (date, valid) in [
            ("1926-12-31", false),
            ("1927-01-01", true),
            ("2028-12-31", true),
            ("2029-01-01", false),
        ] {
            let mut host = detail(server).await;
            text(&mut host, "date-picker-birthday-value", "Select birthday");
            enter(&mut host, "date-picker-birthday-open");
            type_into(&mut host, "date-picker-birthday", date);
            host.redraw();
            assert_eq!(
                host.focus_named("date-picker-birthday-confirm"),
                valid,
                "{date}"
            );
            if valid {
                host.press_key("enter");
                host.redraw();
                text(&mut host, "date-picker-birthday-value", date);
            }
        }
    }
}

// WHY: A size change must keep the custom picker usable.
// WHAT: Compare heights and select a day in the appearance-free example.
#[valtron_test]
async fn sizes_preserve_custom_picker_focus_and_value() {
    for server in [false, true] {
        let mut host = detail(server).await;
        for (width, height) in [(1320., 1000.), (640., 760.)] {
            host.resize(size(px(width), px(height)));
            let mut previous = px(0.);
            for size in ["xsmall", "small", "medium", "large"] {
                enter(&mut host, &format!("date-picker-size-{size}"));
                let custom = host.named_bounds("date-picker-plain-open").unwrap();
                assert!(custom.size.height > previous);
                assert_eq!(
                    custom.size.height,
                    host.named_bounds("date-picker-default-open")
                        .unwrap()
                        .size
                        .height
                );
                previous = custom.size.height;
            }
            enter(&mut host, "date-picker-plain-open");
            enter(&mut host, "date-picker-plain-calendar-2028-03-10");
            enter(&mut host, "date-picker-plain-confirm");
            text(&mut host, "date-picker-plain-value", "2028-03-10");
        }
    }
}

// WHY: The preview and detail must share one committed range.
// WHAT: Complete a range in the filtered gallery and open the detail.
#[valtron_test]
async fn preview_range_survives_navigation() {
    for server in [false, true] {
        let mut host = explorer(server).await;
        enter(&mut host, "catalog-components");
        type_into(&mut host, "component-search", "datepicker");
        for control in [
            "open",
            "calendar-2028-02-29",
            "calendar-2028-03-03",
            "confirm",
        ] {
            enter(&mut host, &format!("gallery-date-picker-range-{control}"));
        }
        text(
            &mut host,
            "gallery-date-picker-result",
            "2028-02-29 – 2028-03-03",
        );
        enter(&mut host, "DatePicker");
        text(&mut host, "date-picker-result", "2028-02-29 – 2028-03-03");
    }
}
