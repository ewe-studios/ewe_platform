//! Exercise the desktop Switch examples through pointer and keyboard input.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

use super::{explorer, type_into};

async fn detail(server: bool) -> HeadlessDesktop {
    let mut host = explorer(server).await;
    assert!(host.enter_named("catalog-components"));
    assert!(host.enter_named("Switch"));
    host.redraw();
    host
}

fn reveal(host: &mut HeadlessDesktop, name: &str) {
    let viewport = host.named_bounds("panel-detail-scroll").unwrap();
    let item = host
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Find {name}"));
    if item.top() < viewport.top() || item.bottom() > viewport.bottom() {
        host.scroll_event(ScrollEvent {
            position: viewport.center(),
            delta: ScrollDelta::Pixels(point(px(0.), viewport.center().y - item.center().y)),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        host.redraw();
    }
    let shown = host.named_bounds(name).unwrap();
    assert!(
        shown.top() >= viewport.top() && shown.bottom() <= viewport.bottom(),
        "Show {name}"
    );
}

fn click(host: &mut HeadlessDesktop, name: &str) {
    reveal(host, name);
    let point = host.named_bounds(name).unwrap().center();
    host.pointer_press(point);
    host.pointer_release(point);
    host.redraw();
}

fn count(host: &mut HeadlessDesktop, expected: usize) {
    assert_eq!(
        host.named_text("switch-activation-count"),
        Some(format!("Accepted changes: {expected}"))
    );
}

fn accessible(host: &mut HeadlessDesktop, label: &str, value: bool) {
    let tree: serde_json::Value =
        serde_json::from_str(&host.current_accessibility_tree().unwrap()).unwrap();
    let mut switches = tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .map(|node| &node["aria"])
        .filter(|aria| aria["label"] == label && aria["role"] == "Switch");
    let aria = switches
        .next()
        .unwrap_or_else(|| panic!("Find switch {label}"));
    assert_eq!(
        aria["toggled"],
        if value { "True" } else { "False" },
        "{label}"
    );
    assert!(switches.next().is_none(), "Expose {label} once");
}

#[valtron_test]
async fn each_setting_changes_once_and_keeps_keyboard_focus() {
    let choices = [
        ("switch-enabled", "Product updates", false),
        ("switch-security", "Security alerts", false),
        (
            "switch-transcribe",
            "Automatically transcribe downloaded episodes",
            false,
        ),
        ("switch-success", "Success", true),
        ("switch-destructive", "Destructive", false),
    ];
    for server in [false, true] {
        let mut host = detail(server).await;
        for (index, (id, label, initial)) in choices.into_iter().enumerate() {
            click(&mut host, id);
            accessible(&mut host, label, !initial);
            assert_eq!(host.checked_control_accessibility_disabled(id), Some(false));
            count(&mut host, index * 2 + 1);
            for (other, _, value) in choices {
                assert_eq!(
                    host.checked_flag(other),
                    Some(value ^ (other == id)),
                    "{other}"
                );
            }
            assert!(host.focus_named(id));
            let position = host.named_bounds(id).unwrap();
            host.press_key("space");
            host.redraw();
            assert_eq!(host.focused_name().as_deref(), Some(id));
            assert_eq!(
                host.named_bounds(id),
                Some(position),
                "Retain {id} position"
            );
            accessible(&mut host, label, initial);
            count(&mut host, index * 2 + 2);
        }
    }
}

#[valtron_test]
async fn locked_on_and_off_switches_ignore_pointer_and_keyboard() {
    for server in [false, true] {
        let mut host = detail(server).await;
        for (id, label, value) in [
            (
                "switch-download",
                "Automatically download new episodes",
                true,
            ),
            ("switch-locked", "Locked preference", true),
            ("switch-airplane", "Airplane mode", true),
            ("switch-disabled", "Disabled", true),
            (
                "switch-long-label",
                "Send a weekly summary when a product update is ready for review",
                false,
            ),
            ("switch-locked-updates", "Locked product updates", false),
        ] {
            click(&mut host, id);
            assert!(!host.enter_named(id));
            assert_eq!(host.checked_control_accessibility_disabled(id), Some(true));
            assert_eq!(host.checked_flag(id), Some(value), "{id}");
            accessible(&mut host, label, value);
            count(&mut host, 0);
        }
    }
}

fn track(host: &mut HeadlessDesktop, name: &str, width: f32, height: f32) -> gpui::Quad {
    reveal(host, name);
    let scale = host.scale_factor();
    let bounds = host.named_bounds(name).unwrap().scale(scale);
    host.painted_quads()
        .into_iter()
        .find(|quad| {
            bounds.contains(&quad.bounds.center())
                && quad.bounds.size
                    == gpui::Bounds::new(point(px(0.), px(0.)), size(px(width), px(height)))
                        .scale(scale)
                        .size
        })
        .unwrap_or_else(|| panic!("Measure {name} at {width} by {height}"))
}

#[valtron_test]
async fn size_changes_keep_long_tracks_and_semantic_colors() {
    for server in [false, true] {
        let mut host = detail(server).await;
        host.resize(size(px(640.), px(760.)));
        assert_eq!(host.selected_flag("switch-size-medium"), Some(true));
        click(&mut host, "switch-destructive");
        for (id, width, height) in [
            ("switch-size-small", 28., 16.),
            ("switch-size-xsmall", 28., 16.),
            ("switch-size-large", 44., 24.),
            ("switch-size-medium", 36., 20.),
        ] {
            click(&mut host, id);
            assert_eq!(host.selected_flag(id), Some(true));
            track(&mut host, "switch-transcribe", width, height);
            track(&mut host, "switch-download", width, height);
            let success = track(&mut host, "switch-success", width, height);
            let danger = track(&mut host, "switch-destructive", width, height);
            assert_ne!(success.background, danger.background);
            assert_eq!(host.checked_flag("switch-destructive"), Some(true));
            count(&mut host, 1);
        }
        for (w, h) in [(640., 760.), (1320., 1000.)] {
            host.resize(size(px(w), px(h)));
            let panel = host.named_bounds("panel-content").unwrap();
            for id in [
                "switch-enabled",
                "switch-security",
                "switch-transcribe",
                "switch-download",
                "switch-airplane",
                "switch-disabled",
            ] {
                let row = host.named_bounds(id).unwrap();
                assert!(
                    row.left() >= panel.left() && row.right() <= panel.right(),
                    "{id}"
                );
            }
        }
    }
}

#[valtron_test]
async fn preview_changes_reach_detail_and_reset_restores_defaults() {
    for server in [false, true] {
        let mut host = explorer(server).await;
        assert!(host.enter_named("catalog-components"));
        type_into(&mut host, "component-search", "switch");
        assert!(host.focus_named("gallery-switch-enabled"));
        host.press_key("space");
        host.redraw();
        assert_eq!(host.checked_flag("gallery-switch-enabled"), Some(true));
        assert!(host.enter_named("Switch"));
        count(&mut host, 1);
        assert_eq!(
            host.named_text("switch-status").as_deref(),
            Some("Product updates are on")
        );
        assert!(host.enter_named("switch-size-large"));
        assert!(host.enter_named("panel-back"));
        host.redraw();
        assert_eq!(host.focused_name().as_deref(), Some("Switch"));
        assert_eq!(host.checked_flag("gallery-switch-enabled"), Some(true));
        assert!(host.enter_named("Switch"));
        assert_eq!(host.selected_flag("switch-size-large"), Some(true));
        count(&mut host, 1);
        assert!(host.enter_named("switch-reset"));
        host.redraw();
        count(&mut host, 0);
        assert_eq!(host.checked_flag("switch-enabled"), Some(false));
        assert_eq!(host.checked_flag("switch-success"), Some(true));
        assert_eq!(host.selected_flag("switch-size-medium"), Some(true));
    }
}
