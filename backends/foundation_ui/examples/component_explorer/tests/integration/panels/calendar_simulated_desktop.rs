//! Verify Calendar layout, scroll geometry and accessibility on simulated desktop.

use crate::simulated_calendar::{click, open, reveal};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::px;

#[valtron_test]
async fn calendar_shows_four_ordered_examples_inline() {
    use gpui::size;

    for server in [false, true] {
        let mut desktop = open(server).await;
        for (width, height) in [(1320., 1000.), (640., 760.)] {
            desktop.resize(size(px(width), px(height)));
            let headings = [
                "calendar-single-heading",
                "calendar-multiple-heading",
                "calendar-disabled-heading",
                "calendar-travel-heading",
            ];
            let bounds = headings.map(|name| {
                desktop
                    .named_bounds(name)
                    .unwrap_or_else(|| panic!("Measure {name}"))
            });
            assert!(bounds.windows(2).all(|rows| rows[0].top() < rows[1].top()));
            assert!(desktop.named_bounds("calendar-example-single").is_none());
            let frame = desktop.named_bounds("calendar-single-frame").unwrap();
            let month = desktop.named_bounds("calendar-single-february").unwrap();
            assert!((month.size.width - px(248.)).abs() <= px(2.));
            assert!((month.center().x - frame.center().x).abs() <= px(2.));
            let day = desktop.named_bounds("calendar-single-2028-02-01").unwrap();
            let next = desktop.named_bounds("calendar-single-2028-02-02").unwrap();
            assert!((next.left() - day.left() - px(32.)).abs() <= px(2.));
            let viewport = desktop.named_bounds("calendar-multiple-viewport").unwrap();
            let april = desktop.named_bounds("calendar-multiple-april").unwrap();
            if width > 1000. {
                assert!(
                    april.right() <= viewport.right(),
                    "{april:?} in {viewport:?}"
                );
            } else {
                assert!(
                    april.right() > viewport.right(),
                    "{april:?} in {viewport:?}"
                );
            }
        }
    }
}

#[valtron_test]
async fn calendar_wheel_axes_keep_april_inside_both_viewports() {
    use gpui::{point, size, ScrollDelta, ScrollEvent};

    for server in [false, true] {
        let mut desktop = open(server).await;
        let single = "calendar-single-2028-02-01";
        click(&mut desktop, single);
        desktop.resize(size(px(640.), px(760.)));
        reveal(&mut desktop, "calendar-multiple-heading");
        let first = "calendar-multiple-2028-02-01";
        let april = "calendar-multiple-2028-04-06";
        let february = desktop.named_bounds("calendar-multiple-february").unwrap();
        let march = desktop.named_bounds("calendar-multiple-march").unwrap();
        assert_eq!(february.top(), march.top());
        assert!(february.left() < march.left());
        click(&mut desktop, first);
        let first_bounds = desktop.named_bounds(first).unwrap();
        desktop.scroll_event(ScrollEvent {
            position: first_bounds.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-32.))),
            ..Default::default()
        });
        let first_below = desktop.named_bounds(first).unwrap();
        assert_eq!(
            first_below.left(),
            first_bounds.left(),
            "Keep horizontal offset"
        );
        assert!(
            first_below.top() < first_bounds.top(),
            "Scroll the page vertically"
        );

        let april_before = desktop.named_bounds(april).unwrap();
        desktop.scroll_event(ScrollEvent {
            position: first_below.center(),
            delta: ScrollDelta::Pixels(point(px(-900.), px(0.))),
            ..Default::default()
        });
        let april_after = desktop.named_bounds(april).unwrap();
        let horizontal = desktop.named_bounds("calendar-multiple-viewport").unwrap();
        let vertical = desktop.named_bounds("panel-detail-scroll").unwrap();
        assert!(april_after.left() < april_before.left());
        assert_eq!(
            april_after.top(),
            april_before.top(),
            "Keep the page position"
        );
        assert!(
            horizontal.contains(&april_after.center()),
            "{april_after:?} inside {horizontal:?}"
        );
        assert!(
            vertical.contains(&april_after.center()),
            "{april_after:?} inside {vertical:?}"
        );
        assert!(april_after.right() <= px(640.));
        desktop.pointer_hover(april_after.center());
        click(&mut desktop, april);
        assert!(desktop.named_bounds(april).unwrap().right() <= px(640.));
    }
}

#[valtron_test]
async fn calendar_accessibility_toggles_only_the_selected_available_day() {
    for server in [false, true] {
        let mut desktop = open(server).await;
        reveal(&mut desktop, "calendar-disabled-heading");
        let first = "calendar-disabled-2028-02-01";
        click(&mut desktop, first);
        let tree: serde_json::Value =
            serde_json::from_str(&desktop.current_accessibility_tree().unwrap()).unwrap();
        let nodes = tree["nodes"].as_object().unwrap();
        let aria_for = |day| {
            let label = format!("Disabled dates: February 2028, day {day}");
            nodes
                .values()
                .map(|node| &node["aria"])
                .find(|aria| aria["role"] == "Button" && aria["label"] == label)
                .unwrap_or_else(|| panic!("Find accessible calendar day {day}"))
        };
        assert_eq!(aria_for(1)["toggled"], "True");
        for day in [2, 5, 6, 9, 12, 13] {
            assert_eq!(aria_for(day)["toggled"], "False");
        }
    }
}

#[valtron_test]
async fn calendar_vertical_scroll_reveals_the_last_date_and_keeps_title_fixed() {
    use gpui::{point, size, ScrollDelta, ScrollEvent};

    for server in [false, true] {
        let mut desktop = open(server).await;
        desktop.resize(size(px(640.), px(760.)));
        let first = desktop.named_bounds("calendar-single-2028-02-01").unwrap();
        let viewport = desktop.named_bounds("panel-detail-scroll").unwrap();
        let title = desktop.named_bounds("panel-title").unwrap();
        let last = "calendar-days-2028-03-31";
        desktop.scroll_event(ScrollEvent {
            position: first.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-2000.))),
            ..Default::default()
        });
        let last_bounds = desktop.named_bounds(last).unwrap();
        assert!(
            last_bounds.bottom() <= viewport.bottom() && last_bounds.top() >= viewport.top(),
            "Last date: {last_bounds:?}"
        );
        assert_eq!(desktop.named_bounds("panel-title"), Some(title));
    }
}

#[valtron_test]
async fn calendar_detail_aligns_weekday_columns_in_two_months() {
    for server in [false, true] {
        let mut desktop = open(server).await;
        reveal(&mut desktop, "calendar-travel-heading");
        let first = desktop.named_bounds("calendar-days-2028-02-01").unwrap();
        let next = desktop.named_bounds("calendar-days-2028-02-02").unwrap();
        let following_week = desktop.named_bounds("calendar-days-2028-02-08").unwrap();
        assert_eq!(first.top(), next.top());
        assert!(first.left() < next.left());
        assert_eq!(first.left(), following_week.left());
        assert!(first.top() < following_week.top());
    }
}
