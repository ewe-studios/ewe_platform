//! Verify Calendar layout, scroll geometry and accessibility on simulated desktop.

use crate::simulated_calendar::{click, open, reveal};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::px;

#[valtron_test]
async fn calendar_matches_all_three_kit_frames() {
    for server in [false, true] {
        let mut desktop = open(server).await;
        desktop.resize(gpui::size(px(1141.), px(1399.)));
        for _ in 0..2 {
            for (section, top, height) in [
                ("single", 235., 286.),
                ("multiple", 608., 332.),
                ("disabled", 1027., 286.),
            ] {
                let frame = desktop
                    .named_bounds(&format!("calendar-{section}-frame"))
                    .unwrap();
                assert_eq!(frame.origin, gpui::point(px(271.), px(top)), "{section}");
                assert_eq!(frame.size, gpui::size(px(854.), px(height)), "{section}");
            }
            let dark = desktop.is_dark();
            assert!(desktop.enter_named("catalog-theme"));
            desktop.redraw();
            assert_ne!(desktop.is_dark(), dark);
        }
    }
}

#[valtron_test]
async fn calendar_wheel_axes_keep_february_target_inside_both_viewports() {
    use gpui::{point, size, ScrollDelta, ScrollEvent};

    for server in [false, true] {
        let mut desktop = open(server).await;
        let single = "calendar-single-2026-12-01";
        click(&mut desktop, single);
        desktop.resize(size(px(640.), px(760.)));
        reveal(&mut desktop, "calendar-multiple-heading");
        let first = "calendar-multiple-2026-12-01";
        let february_target = "calendar-multiple-2027-02-06";
        let december = desktop.named_bounds("calendar-multiple-december").unwrap();
        let january = desktop.named_bounds("calendar-multiple-january").unwrap();
        assert_eq!(december.top() - january.top(), px(16.));
        assert!(december.left() < january.left());
        click(&mut desktop, first);
        let first_bounds = desktop.named_bounds(first).unwrap();
        desktop.scroll_event(ScrollEvent {
            position: first_bounds.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-32.))),
            modifiers: gpui::Modifiers::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        desktop.redraw();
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

        let february_target_before = desktop.named_bounds(february_target).unwrap();
        desktop.scroll_event(ScrollEvent {
            position: first_below.center(),
            delta: ScrollDelta::Pixels(point(px(-900.), px(0.))),
            modifiers: gpui::Modifiers::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        desktop.redraw();
        let february_target_after = desktop.named_bounds(february_target).unwrap();
        let horizontal = desktop.named_bounds("calendar-multiple-viewport").unwrap();
        let vertical = desktop.named_bounds("panel-detail-scroll").unwrap();
        assert!(february_target_after.left() < february_target_before.left());
        assert_eq!(
            february_target_after.top(),
            february_target_before.top(),
            "Keep the page position"
        );
        assert!(
            horizontal.contains(&february_target_after.center()),
            "{february_target_after:?} inside {horizontal:?}"
        );
        assert!(
            vertical.contains(&february_target_after.center()),
            "{february_target_after:?} inside {vertical:?}"
        );
        assert!(february_target_after.right() <= px(640.));
        desktop.pointer_hover(february_target_after.center());
        click(&mut desktop, february_target);
        assert_eq!(desktop.selected_flag(february_target), Some(true));
        assert_eq!(desktop.selected_flag(first), Some(false));
        assert_eq!(desktop.selected_flag(single), Some(true));
        let selected = desktop.named_bounds(february_target).unwrap();
        assert!(selected.right()<=px(640.) && horizontal.contains(&selected.center()),"Keep the selected day in view. Before {february_target_after:?}, after {selected:?} in {horizontal:?}");
    }
}

#[valtron_test]
async fn calendar_accessibility_toggles_only_the_selected_available_day() {
    for server in [false, true] {
        let mut desktop = open(server).await;
        reveal(&mut desktop, "calendar-disabled-heading");
        let first = "calendar-disabled-2026-12-01";
        click(&mut desktop, first);
        let tree: serde_json::Value =
            serde_json::from_str(&desktop.current_accessibility_tree().unwrap()).unwrap();
        let nodes = tree["nodes"].as_object().unwrap();
        for day in 1..=31 {
            let label = format!("2026-12-{day:02}");
            let entries = nodes
                .values()
                .map(|node| &node["aria"])
                .filter(|aria| aria["role"] == "Button" && aria["label"] == label)
                .collect::<Vec<_>>();
            assert_eq!(entries.len(), 3, "One {label} in each example");
            let unavailable = matches!(
                day,
                2 | 5 | 6 | 9 | 12 | 13 | 16 | 19 | 20 | 23 | 26 | 27 | 30
            );
            // The debug tree omits disabled flags. Inspect the accessible button directly.
            let id = format!("calendar-disabled-{label}");
            assert_eq!(
                desktop.checked_control_accessibility_disabled(&id),
                Some(unavailable),
                "{label}"
            );
            assert_eq!(desktop.selected_flag(&id), Some(day == 1), "{label}");
            assert_eq!(
                entries
                    .iter()
                    .filter(|aria| aria["toggled"] == "True")
                    .count(),
                usize::from(day == 1),
                "{label}"
            );
            for aria in entries {
                assert!(
                    matches!(aria["toggled"].as_str(), Some("True" | "False")),
                    "{label}"
                );
            }
        }
    }
}

#[valtron_test]
async fn calendar_vertical_scroll_reveals_the_last_date_and_keeps_title_fixed() {
    use gpui::{point, size, ScrollDelta, ScrollEvent};

    for server in [false, true] {
        let mut desktop = open(server).await;
        desktop.resize(size(px(640.), px(760.)));
        let first = desktop.named_bounds("calendar-single-2026-12-01").unwrap();
        let viewport = desktop.named_bounds("panel-detail-scroll").unwrap();
        let title = desktop.named_bounds("panel-title").unwrap();
        let last = "calendar-disabled-2026-12-31";
        desktop.scroll_event(ScrollEvent {
            position: first.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-2000.))),
            modifiers: gpui::Modifiers::default(),
            touch_phase: gpui::TouchPhase::Moved,
            source: gpui::ScrollSource::Pointer,
        });
        desktop.redraw();
        let last_bounds = desktop.named_bounds(last).unwrap();
        assert!(
            last_bounds.bottom() <= viewport.bottom() && last_bounds.top() >= viewport.top(),
            "Last date: {last_bounds:?}"
        );
        assert_eq!(desktop.named_bounds("panel-title"), Some(title));
    }
}

#[valtron_test]
async fn calendar_preview_keeps_independent_travel_dates() {
    for server in [false, true] {
        let mut catalog = crate::simulated_owned_outcomes::FrameCatalog::setup(server).await;
        catalog.tap("catalog-components").await;
        let blocked = "gallery-calendar-days-2028-03-02";
        let available = "gallery-calendar-days-2028-03-03";
        assert!(catalog.node(blocked).unwrap().tap_action().is_none());
        catalog.tap(available).await;
        assert_eq!(catalog.node(available).unwrap().tab_selected(), Some(true));
        assert_eq!(catalog.node(blocked).unwrap().tab_selected(), Some(false));
    }
}

fn move_focus(d: &mut foundation_ui_native::desktop::HeadlessDesktop, key: &str, date: &str) {
    d.press_key(key);
    d.redraw();
    let id = format!("calendar-single-{date}");
    assert_eq!(d.focused_name().as_deref(), Some(id.as_str()), "{key}");
    assert_eq!(
        d.selected_flag(&id),
        Some(false),
        "Moving focus with {key} must not select {date}"
    );
}

fn week(d: &mut foundation_ui_native::desktop::HeadlessDesktop) {
    let original = "calendar-single-2026-12-15";
    assert!(d.focus_named(original));
    move_focus(d, "left", "2026-12-14");
    move_focus(d, "home", "2026-12-13");
    move_focus(d, "end", "2026-12-19");
    assert_eq!(d.selected_flag(original), Some(false));
    d.press_key("enter");
    d.redraw();
    assert_eq!(d.selected_flag("calendar-single-2026-12-19"), Some(true));
    assert_eq!(d.selected_flag("calendar-multiple-2026-12-19"), Some(false));
}

fn page(d: &mut foundation_ui_native::desktop::HeadlessDesktop, shift: bool) {
    let original = "calendar-single-2026-12-15";
    assert!(d.enter_named("calendar-single-2026-12-14"));
    d.redraw();
    assert!(d.focus_named(original));
    let (up, down, prior, next) = if shift {
        ("shift-pageup", "shift-pagedown", "2025-12-15", "2027-12-15")
    } else {
        ("pageup", "pagedown", "2026-11-15", "2027-01-15")
    };
    move_focus(d, up, prior);
    move_focus(d, down, "2026-12-15");
    move_focus(d, down, next);
    move_focus(d, up, "2026-12-15");
    assert_eq!(d.selected_flag("calendar-single-2026-12-14"), Some(true));
    d.press_key("enter");
    d.redraw();
    assert_eq!(d.selected_flag(original), Some(true));
    assert_eq!(d.selected_flag("calendar-single-2026-12-14"), Some(false));
}

macro_rules! keyboard_delivery {
    ($mode:ident,$server:literal) => {
        mod $mode {
            use super::*;
            #[valtron_test]
            async fn week_edges_and_enter() {
                week(&mut open($server).await);
            }
            #[valtron_test]
            async fn month_keys_preserve_selection() {
                page(&mut open($server).await, false);
            }
            #[valtron_test]
            async fn year_keys_preserve_selection() {
                page(&mut open($server).await, true);
            }
        }
    };
}
keyboard_delivery!(local, false);
keyboard_delivery!(signed_server, true);
