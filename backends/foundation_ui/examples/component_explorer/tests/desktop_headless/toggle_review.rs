//! Exercise the desktop Toggle examples through pointer and keyboard input.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

use super::{explorer, type_into};

async fn detail(server: bool) -> HeadlessDesktop {
    let mut host = explorer(server).await;
    assert!(host.enter_named("catalog-components"));
    assert!(host.enter_named("Toggle"));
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

fn space(host: &mut HeadlessDesktop, name: &str) {
    assert!(host.focus_named(name), "Focus {name}");
    host.press_key("space");
    host.redraw();
}

fn pressed(host: &mut HeadlessDesktop, name: &str, label: &str, expected: bool) {
    assert_eq!(host.checked_flag(name), Some(expected), "{name}");
    let tree: serde_json::Value =
        serde_json::from_str(&host.current_accessibility_tree().unwrap()).unwrap();
    assert!(
        tree["nodes"].as_object().unwrap().values().any(|node| {
            let aria = &node["aria"];
            aria["label"] == label
                && aria["role"] == "Button"
                && aria["toggled"] == if expected { "True" } else { "False" }
        }),
        "Expose {label} pressed={expected}"
    );
}

#[valtron_test]
async fn single_choices_replace_and_clear_within_their_group() {
    for server in [false, true] {
        let mut host = detail(server).await;
        pressed(&mut host, "toggle-week", "Week", true);
        click(&mut host, "toggle-week");
        assert_eq!(
            host.named_text("toggle-current-period").as_deref(),
            Some("None")
        );
        let periods = ["day", "week", "month"];
        let densities = ["compact", "comfortable", "spacious"];
        for group in [periods, densities] {
            for item in group {
                let name = format!("toggle-{item}");
                click(&mut host, &name);
                for other in group {
                    assert_eq!(
                        host.checked_flag(&format!("toggle-{other}")),
                        Some(other == item),
                        "{other}"
                    );
                }
            }
        }
        space(&mut host, "toggle-spacious");
        pressed(&mut host, "toggle-spacious", "Spacious", false);
        pressed(&mut host, "toggle-month", "Month", true);
        space(&mut host, "toggle-month");
        pressed(&mut host, "toggle-month", "Month", false);
    }
}

#[valtron_test]
async fn formatting_and_icon_groups_keep_independent_pressed_values() {
    let choices = [
        "bold",
        "italic",
        "code",
        "ghost-bell",
        "ghost-inbox",
        "ghost-check",
        "outline-bell",
        "outline-inbox",
        "outline-check",
        "favorite",
    ];
    for server in [false, true] {
        let mut host = detail(server).await;
        host.resize(size(px(640.), px(760.)));
        for (index, item) in choices.into_iter().enumerate() {
            click(&mut host, &format!("toggle-{item}"));
            for (other, key) in choices.into_iter().enumerate() {
                assert_eq!(
                    host.checked_flag(&format!("toggle-{key}")),
                    Some(other <= index),
                    "{key}"
                );
            }
        }
        assert_eq!(
            host.named_text("toggle-current-formatting").as_deref(),
            Some("Bold, Italic, Code")
        );
        for item in choices {
            let name = format!("toggle-{item}");
            reveal(&mut host, &name);
            space(&mut host, &name);
            assert_eq!(host.checked_flag(&name), Some(false), "{item}");
            if item == "bold" {
                pressed(&mut host, "toggle-italic", "Italic", true);
            }
        }
        pressed(&mut host, "toggle-preview", "Preview", true);
    }
}

#[valtron_test]
async fn preview_and_size_changes_survive_navigation_until_reset() {
    for server in [false, true] {
        let mut host = explorer(server).await;
        assert!(host.enter_named("catalog-components"));
        type_into(&mut host, "component-search", "toggle");
        space(&mut host, "gallery-toggle-preview");
        assert!(host.enter_named("Toggle"));
        host.redraw();
        pressed(&mut host, "toggle-preview", "Preview", false);
        assert_eq!(host.selected_flag("toggle-size-medium"), Some(true));
        let mut last = px(0.);
        for size in ["xsmall", "small", "medium", "large"] {
            let id = format!("toggle-size-{size}");
            click(&mut host, &id);
            assert_eq!(host.selected_flag(&id), Some(true));
            let height = host.named_bounds("toggle-preview").unwrap().size.height;
            assert!(height > last, "{size} height {height:?} after {last:?}");
            last = height;
            pressed(&mut host, "toggle-preview", "Preview", false);
        }
        click(&mut host, "toggle-favorite");
        assert!(host.enter_named("panel-back"));
        host.redraw();
        assert_eq!(host.checked_flag("gallery-toggle-favorite"), Some(true));
        assert!(host.enter_named("Toggle"));
        assert_eq!(host.selected_flag("toggle-size-large"), Some(true));
        assert!(host.enter_named("toggle-reset"));
        host.redraw();
        pressed(&mut host, "toggle-preview", "Preview", true);
        assert_eq!(host.checked_flag("toggle-favorite"), Some(false));
        assert_eq!(host.selected_flag("toggle-size-medium"), Some(true));
    }
}
