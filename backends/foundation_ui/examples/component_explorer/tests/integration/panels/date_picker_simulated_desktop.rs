//! Check the Date Picker accessibility tree and desktop measurements.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use crate::simulated_date_picker::{click, enter, open_detail};

fn accessible_day(host: &HeadlessDesktop, label: &str, selected: bool) {
    let tree: serde_json::Value = serde_json::from_str(
        &host
            .current_accessibility_tree()
            .expect("Read accessibility tree"),
    )
    .expect("Decode accessibility tree");
    let day = tree["nodes"]
        .as_object()
        .expect("Read accessible nodes")
        .values()
        .map(|node| &node["aria"])
        .find(|aria| aria["role"] == "Button" && aria["label"] == label)
        .unwrap_or_else(|| panic!("Find accessible button {label}"));
    assert_eq!(
        day["toggled"],
        if selected { "True" } else { "False" },
        "{label}"
    );
}

#[valtron_test]
async fn leap_day_exposes_a_selected_button_while_the_range_is_pending() {
    for server in [false, true] {
        let mut host = open_detail(server).await;
        enter(&mut host, "date-picker-range-open");
        click(&mut host, "date-picker-range-calendar-2028-02-29");
        accessible_day(&host, "February 2028, day 29", true);
    }
}

#[valtron_test]
async fn blocked_days_expose_unselected_buttons_after_pointer_input() {
    for server in [false, true] {
        let mut host = open_detail(server).await;
        for (picker, blocked, permitted) in [
            ("default", [11, 12], 10),
            ("interval", [7, 14], 13),
            ("excluded", [8, 15], 16),
            ("custom", [1, 5], 6),
        ] {
            let prefix = format!("date-picker-{picker}");
            enter(&mut host, &format!("{prefix}-open"));
            for day in blocked {
                let name = format!("{prefix}-calendar-2028-03-{day:02}");
                assert!(!host.focus_named(&name), "{name}");
                click(&mut host, &name);
                accessible_day(&host, &format!("March 2028, day {day}"), false);
                assert!(!host.focus_named(&format!("{prefix}-confirm")));
            }
            click(
                &mut host,
                &format!("{prefix}-calendar-2028-03-{permitted:02}"),
            );
            enter(&mut host, &format!("{prefix}-confirm"));
        }
    }
}

#[valtron_test]
async fn default_and_plain_openers_grow_together_at_both_viewport_sizes() {
    for server in [false, true] {
        let mut host = open_detail(server).await;
        for (width, height) in [(1320., 1000.), (640., 760.)] {
            host.resize(size(px(width), px(height)));
            let mut previous = px(0.);
            for picker_size in ["xsmall", "small", "medium", "large"] {
                enter(&mut host, &format!("date-picker-size-{picker_size}"));
                let plain_height = host
                    .named_bounds("date-picker-plain-open")
                    .expect("Measure plain opener")
                    .size
                    .height;
                let default_height = host
                    .named_bounds("date-picker-default-open")
                    .expect("Measure default opener")
                    .size
                    .height;
                assert!(plain_height > previous, "{width} × {height} {picker_size}");
                assert_eq!(
                    plain_height, default_height,
                    "{width} × {height} {picker_size}"
                );
                previous = plain_height;
            }
            enter(&mut host, "date-picker-plain-open");
            enter(&mut host, "date-picker-plain-calendar-2028-03-10");
            enter(&mut host, "date-picker-plain-confirm");
            assert_eq!(
                host.named_text("date-picker-plain-value").as_deref(),
                Some("2028-03-10"),
                "{width} × {height}"
            );
        }
    }
}
