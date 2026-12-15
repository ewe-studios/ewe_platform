//! Exercise the eight Popover examples through the desktop host.

use std::time::Duration;

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{Bounds, Pixels};

use super::explorer;

fn bounds(app: &HeadlessDesktop, name: &str) -> Bounds<Pixels> {
    app.named_bounds(name)
        .unwrap_or_else(|| panic!("Measure {name}"))
}

fn activate(app: &mut HeadlessDesktop, name: &str) {
    assert!(app.enter_named(name), "Activate {name}");
    app.redraw();
    assert_eq!(app.surface_error(), None);
}

fn click(app: &mut HeadlessDesktop, name: &str) {
    let point = bounds(app, name).center();
    app.pointer_press(point);
    app.pointer_release(point);
    app.redraw();
    assert_eq!(app.surface_error(), None);
}

fn read(app: &HeadlessDesktop, text: &str) {
    assert!(
        app.current_accessibility_tree().unwrap().contains(text),
        "Read {text}"
    );
}

fn closed(app: &mut HeadlessDesktop, trigger: &str) {
    app.redraw();
    assert_eq!(app.surface_error(), None);
    assert!(app.named_bounds("popover-form").is_none());
    assert_eq!(app.focused_name().as_deref(), Some(trigger));
}

async fn panel(server: bool) -> HeadlessDesktop {
    let mut app = explorer(server).await;
    activate(&mut app, "Popover");
    app.press_key("escape");
    app.redraw();
    app
}

#[valtron_test]
async fn default_opens_once_and_returns_focus_after_escape_and_click() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        activate(&mut app, "Popover");
        read(&app, "This popover is open by default when first rendered.");
        assert_eq!(app.focused_name().as_deref(), Some("popover-close"));
        app.press_key("escape");
        closed(&mut app, "popover-default");
        click(&mut app, "popover-open");
        read(&app, "Hello, this is a Popover.");
        assert!(bounds(&app, "popover-divider").size.width > px(0.));
        click(&mut app, "popover-close");
        closed(&mut app, "popover-open");
        activate(&mut app, "popover-default");
        app.press_key("escape");
        closed(&mut app, "popover-default");
    }
}

#[valtron_test]
async fn form_preserves_the_draft_across_cancel_and_submit() {
    for server in [false, true] {
        let mut app = panel(server).await;
        activate(&mut app, "popover-edit");
        assert_eq!(app.focused_name().as_deref(), Some("popover-input"));
        read(&app, "Click submit to dismiss the popover.");
        for key in ["k", "e", "e", "p"] {
            app.press_key(key);
        }
        app.press_key("escape");
        closed(&mut app, "popover-edit");
        click(&mut app, "popover-edit");
        assert_eq!(app.draft_value("popover-input").as_deref(), Some("keep"));
        click(&mut app, "popover-submit");
        closed(&mut app, "popover-edit");
    }
}

#[valtron_test]
async fn searchable_list_scrolls_and_closes_on_confirm_or_cancel() {
    for server in [false, true] {
        let mut app = panel(server).await;
        activate(&mut app, "popover-list");
        assert_eq!(app.focused_name().as_deref(), Some("popover-search"));
        for index in 0..10 {
            read(&app, &format!("Item {index}"));
        }
        let viewport = bounds(&app, "popover-rows");
        assert!(app
            .named_bounds("popover-item-9")
            .is_none_or(|row| row.bottom() > viewport.bottom()));
        app.scroll_to_offset("popover-rows", px(-480.));
        app.redraw();
        let last = bounds(&app, "popover-item-9");
        assert!(last.top() >= viewport.top() && last.bottom() <= viewport.bottom());
        click(&mut app, "popover-item-9");
        closed(&mut app, "popover-list");
        activate(&mut app, "popover-list");
        app.press_key("7");
        app.redraw();
        assert_eq!(app.surface_error(), None);
        assert!(app.named_bounds("popover-item-6").is_none());
        read(&app, "Item 7");
        assert_eq!(app.focused_name().as_deref(), Some("popover-search"));
        app.press_key("enter");
        closed(&mut app, "popover-list");
        activate(&mut app, "popover-list");
        app.press_key("escape");
        closed(&mut app, "popover-list");
    }
}

#[valtron_test]
async fn only_secondary_click_or_context_key_opens_the_dismiss_action() {
    for server in [false, true] {
        let mut app = explorer(server).await;
        activate(&mut app, "Popover");
        click(&mut app, "popover-close");
        closed(&mut app, "popover-default");
        click(&mut app, "popover-right");
        assert!(app.named_bounds("popover-form").is_none());
        app.pointer_secondary_click(bounds(&app, "popover-right").center());
        app.redraw();
        read(&app, "Hello, this is a Popover on the Bottom Right.");
        click(&mut app, "popover-dismiss");
        closed(&mut app, "popover-right");
        assert_eq!(
            app.named_text("popover-result").as_deref(),
            Some("You have clicked dismiss via DismissEvent.")
        );
        app.press_key("shift-f10");
        app.redraw();
        assert!(app.named_bounds("popover-dismiss").is_some());
        app.press_key("escape");
        closed(&mut app, "popover-right");
    }
}

fn face(app: &mut HeadlessDesktop) -> gpui::Quad {
    let target = bounds(app, "popover-form").scale(app.scale_factor());
    app.painted_quads()
        .into_iter()
        // The renderer splits the flat interior from the rounded edge strips.
        .find(|quad| {
            quad.bounds == target
                && !quad.background.is_transparent()
                && quad.corner_radii.top_left > gpui::ScaledPixels(0.)
        })
        .expect("Paint popover content")
}

#[valtron_test]
async fn custom_style_changes_the_background_and_radius() {
    for server in [false, true] {
        let mut app = panel(server).await;
        activate(&mut app, "popover-open");
        let normal = face(&mut app);
        app.press_key("escape");
        activate(&mut app, "popover-style");
        read(
            &app,
            "A styled Popover with custom background and text color.",
        );
        let custom = face(&mut app);
        assert_ne!(normal.background, custom.background);
        assert!(custom.corner_radii.top_left < normal.corner_radii.top_left);
        app.press_key("escape");
        closed(&mut app, "popover-style");
    }
}

#[valtron_test]
async fn async_submenu_replaces_loading_with_three_distinct_actions() {
    for server in [false, true] {
        let mut app = panel(server).await;
        activate(&mut app, "popover-async");
        click(&mut app, "popover-copy");
        closed(&mut app, "popover-async");
        assert_eq!(
            app.named_text("popover-result").as_deref(),
            Some("You have clicked copy")
        );
        activate(&mut app, "popover-async");
        activate(&mut app, "popover-submenu");
        app.advance_animation(Duration::from_millis(500));
        app.press_key("escape");
        closed(&mut app, "popover-async");
        for index in 1..=3 {
            activate(&mut app, "popover-async");
            activate(&mut app, "popover-submenu");
            read(&app, "Loading...");
            assert!(!app.enter_named("popover-loading"));
            assert!(app.named_bounds("popover-loaded-1").is_none());
            app.advance_animation(Duration::from_millis(500));
            read(&app, "Loading...");
            app.advance_animation(Duration::from_millis(500));
            app.redraw();
            assert!(app.named_bounds("popover-loading").is_none());
            for item in 1..=3 {
                read(&app, &format!("Loaded Item {item}"));
            }
            activate(&mut app, &format!("popover-loaded-{index}"));
            closed(&mut app, "popover-async");
            assert_eq!(
                app.named_text("popover-result"),
                Some(format!("You have clicked info: {index}"))
            );
        }
    }
}

#[valtron_test]
async fn boundary_clamps_only_the_bounded_pane_at_both_widths() {
    for server in [false, true] {
        let mut app = panel(server).await;
        for (width, height) in [(1320., 1000.), (640., 760.)] {
            app.resize(size(px(width), px(height)));
            for (trigger, pane, bounded) in [
                ("popover-free", "popover-free-pane", false),
                ("popover-bounded", "popover-bounded-pane", true),
            ] {
                activate(&mut app, trigger);
                let area = bounds(&app, pane);
                let popup = bounds(&app, "popover-form");
                assert!(popup.left() >= px(0.) && popup.right() <= px(width));
                assert!(popup.top() >= px(0.) && popup.bottom() <= px(height));
                if bounded {
                    assert!(
                        popup.left() >= area.left() && popup.right() <= area.right(),
                        "{popup:?} in {area:?}"
                    );
                    assert!(popup.top() >= area.top() && popup.bottom() <= area.bottom());
                } else {
                    assert!(
                        popup.left() < area.left(),
                        "{popup:?} extends left of {area:?}"
                    );
                }
                app.press_key("escape");
                closed(&mut app, trigger);
            }
        }
    }
}

#[valtron_test]
async fn arrow_and_eight_anchors_follow_the_trigger_edges() {
    for server in [false, true] {
        let mut app = panel(server).await;
        for arrow in [false, true] {
            if arrow {
                click(&mut app, "popover-arrow");
            }
            assert_eq!(app.checked_flag("popover-arrow"), Some(arrow));
            for edge in [
                "TopLeft",
                "TopCenter",
                "TopRight",
                "LeftCenter",
                "RightCenter",
                "BottomLeft",
                "BottomCenter",
                "BottomRight",
            ] {
                let name = format!("popover-{edge}");
                activate(&mut app, &name);
                read(&app, "Popover content");
                let trigger = bounds(&app, &name);
                let popup = bounds(&app, "popover-form");
                if edge.starts_with("Top") {
                    assert!(popup.top() >= trigger.bottom());
                } else if edge.starts_with("Bottom") {
                    assert!(popup.bottom() <= trigger.top());
                } else if edge == "LeftCenter" {
                    assert!(popup.left() >= trigger.right());
                } else {
                    assert!(popup.right() <= trigger.left());
                }
                let alignment = if edge.ends_with("Left") {
                    popup.left() - trigger.left()
                } else if edge.ends_with("Right") {
                    popup.right() - trigger.right()
                } else if matches!(edge, "LeftCenter" | "RightCenter") {
                    popup.center().y - trigger.center().y
                } else {
                    popup.center().x - trigger.center().x
                };
                assert!(alignment.abs() <= px(1.), "{edge} {popup:?} {trigger:?}");
                assert_eq!(app.named_bounds("popover-tip").is_some(), arrow);
                if arrow {
                    let tip = bounds(&app, "popover-tip");
                    let edge_distance = if edge.starts_with("Top") {
                        tip.center().y - popup.top()
                    } else if edge.starts_with("Bottom") {
                        tip.center().y - popup.bottom()
                    } else if edge == "LeftCenter" {
                        tip.center().x - popup.left()
                    } else {
                        tip.center().x - popup.right()
                    };
                    assert!(edge_distance.abs() <= px(3.), "{edge} {tip:?} {popup:?}");
                }
                app.press_key("escape");
                closed(&mut app, &name);
            }
        }
    }
}
