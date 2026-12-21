//! Measure Popover paint, scrolling and placement on the simulated desktop.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, HeadlessDesktop};

use crate::simulated_popover::{
    activate, bounds, click, panel, redraw, resize, scroll_list_to_end,
};

#[valtron_test]
async fn popover_greeting_paints_a_divider_with_positive_width() {
    for server in [false, true] {
        let mut app = panel(server).await;
        click(&mut app, "popover-open");
        assert!(bounds(&app, "popover-divider").size.width > px(0.));
    }
}

#[valtron_test]
async fn popover_scroll_reveals_the_last_row_within_the_viewport() {
    for server in [false, true] {
        let mut app = panel(server).await;
        activate(&mut app, "popover-list");
        let viewport = bounds(&app, "popover-rows");
        assert!(app
            .named_bounds("popover-item-9")
            .is_none_or(|row| row.bottom() > viewport.bottom()));
        scroll_list_to_end(&mut app);
        let last = bounds(&app, "popover-item-9");
        assert!(last.top() >= viewport.top() && last.bottom() <= viewport.bottom());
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
async fn popover_style_changes_the_painted_background_and_radius() {
    for server in [false, true] {
        let mut app = panel(server).await;
        activate(&mut app, "popover-open");
        let normal = face(&mut app);
        app.press_key("escape");
        activate(&mut app, "popover-style");
        let custom = face(&mut app);
        assert_ne!(normal.background, custom.background);
        assert!(custom.corner_radii.top_left < normal.corner_radii.top_left);
        app.press_key("escape");
        redraw(&mut app);
    }
}

#[valtron_test]
async fn popover_boundary_clamps_only_the_bounded_pane_at_both_widths() {
    for server in [false, true] {
        let mut app = panel(server).await;
        for (width, height) in [(1320., 1000.), (640., 760.)] {
            resize(&mut app, width, height);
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
                redraw(&mut app);
            }
        }
    }
}

#[valtron_test]
async fn popover_arrow_and_eight_anchors_follow_the_trigger_edges() {
    for server in [false, true] {
        let mut app = panel(server).await;
        for arrow in [false, true] {
            if arrow {
                click(&mut app, "popover-arrow");
            }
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
                redraw(&mut app);
            }
        }
    }
}
