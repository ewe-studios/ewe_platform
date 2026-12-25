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
async fn first_range_click_exposes_a_selected_button_inside_anchored_popover() {
    for server in [false, true] {
        let mut host = open_detail(server).await;
        enter(&mut host, "date-picker-range-open");
        assert!(host.named_bounds("date-picker-range-popup").is_some());
        click(&mut host, "date-picker-range-calendar-2026-12-10");
        accessible_day(&host, "2026-12-10", true);
    }
}

#[valtron_test]
async fn blocked_days_expose_unselected_buttons_after_pointer_input() {
    for server in [false, true] {
        let mut host = open_detail(server).await;
        for (picker, blocked, permitted) in [
            ("default", [19, 20], 17),
            ("interval", [15, 22], 20),
            ("excluded", [16, 23], 14),
            ("custom", [1, 5], 6),
        ] {
            let prefix = format!("date-picker-{picker}");
            enter(&mut host, &format!("{prefix}-open"));
            for day in blocked {
                let name = format!("{prefix}-calendar-2026-12-{day:02}");
                assert!(!host.focus_named(&name), "{name}");
                click(&mut host, &name);
                accessible_day(&host, &format!("2026-12-{day:02}"), false);
            }
            click(
                &mut host,
                &format!("{prefix}-calendar-2026-12-{permitted:02}"),
            );
            assert_eq!(host.named_expanded(&format!("{prefix}-open")), Some(false));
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
                enter(&mut host, "date-picker-size");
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
            enter(&mut host, "date-picker-plain-calendar-2026-12-17");
            assert_eq!(
                host.named_text("date-picker-plain-value").as_deref(),
                Some("2026/12/17"),
                "{width} × {height}"
            );
        }
    }
}
