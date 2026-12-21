//! Check the rendered Input label, suggestion targets, and field geometry.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, HeadlessDesktop};
use gpui::{point, Bounds, Modifiers, Pixels, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

use crate::simulated_input::{accessibility_nodes, open_input, REVIEW_VIEWPORTS};

fn bounds(app: &HeadlessDesktop, name: &str) -> Bounds<Pixels> {
    app.named_bounds(name)
        .unwrap_or_else(|| panic!("Measure {name}"))
}

fn contains(outer: Bounds<Pixels>, inner: Bounds<Pixels>) -> bool {
    inner.left() >= outer.left()
        && inner.right() <= outer.right()
        && inner.top() >= outer.top()
        && inner.bottom() <= outer.bottom()
}

#[valtron_test]
async fn separate_accessibility_label_announces_the_live_draft() {
    for server in [false, true] {
        let mut app = open_input(server, None).await;
        assert!(app.focus_named("input-draft"));
        app.press_key("x");

        assert!(
            accessibility_nodes(&app)
                .values()
                .any(|node| node["aria"]["role"] == "Label" && node["aria"]["value"] == "x"),
            "Paint and announce the live draft as a separate label, server={server}"
        );
    }
}

#[valtron_test]
async fn suggestion_actions_fit_inside_the_popup_and_accept_outer_edge_clicks() {
    for server in [false, true] {
        for viewport @ (width, _) in REVIEW_VIEWPORTS {
            let mut app = open_input(server, Some(viewport)).await;
            let panel = bounds(&app, "panel-detail-scroll");
            let list = bounds(&app, "input-list");
            app.scroll_event(ScrollEvent {
                position: point(panel.right() - px(4.), panel.center().y),
                delta: ScrollDelta::Pixels(point(px(0.), panel.center().y - list.center().y)),
                modifiers: Modifiers::default(),
                touch_phase: TouchPhase::Moved,
                source: ScrollSource::Pointer,
            });
            app.redraw();
            let list = bounds(&app, "input-list");
            assert!(
                list.top() >= panel.top() && list.bottom() <= panel.bottom(),
                "Scroll the input into view at {width}, server={server}"
            );
            assert!(app.focus_named("input-list"));
            for key in ["g", "p", "u", "down"] {
                app.press_key(key);
            }
            assert_eq!(app.selected_flag("input-list-match-0"), Some(true));

            let popup = bounds(&app, "input-popup");
            let previous = bounds(&app, "input-list-previous");
            let next = bounds(&app, "input-list-next");
            for (name, target) in [("Previous match", previous), ("Next match", next)] {
                assert!(
                    contains(popup, target),
                    "{name} {target:?} is outside {popup:?} at {width}, server={server}"
                );
                assert!(
                    target.size.height >= px(44.) && target.size.width >= px(44.),
                    "{name} {target:?} is below the action size at {width}, server={server}"
                );
            }

            for (name, expected, right_edge) in [
                ("input-list-next", "input-list-match-1", true),
                ("input-list-previous", "input-list-match-0", false),
            ] {
                let target = bounds(&app, name);
                let x = if right_edge {
                    target.right() - px(6.)
                } else {
                    target.left() + px(6.)
                };
                let pointer = point(x, target.center().y);
                app.pointer_press(pointer);
                app.pointer_release(pointer);
                app.redraw();

                assert_eq!(
                    app.selected_flag(expected),
                    Some(true),
                    "{name} at {width}, server={server}"
                );
                assert_eq!(app.draft_value("input-list").as_deref(), Some("gpu"));
            }
        }
    }
}

#[valtron_test]
async fn all_field_heights_grow_with_size_and_reset_restores_medium() {
    let samples = [
        "input-example",
        "input-draft",
        "input-phone",
        "input-email",
        "input-readonly",
        "input-disabled",
        "input-password",
        "input-center",
        "input-right",
        "input-currency",
        "input-pattern",
        "input-validation",
        "input-custom",
        "input-color",
        "input-search",
        "input-search-filtered",
        "input-search-composed",
        "input-search-disabled",
        "input-content-username",
        "input-context",
        "input-list",
        "input-completion",
        "input-token-editor",
    ];
    let measure = |app: &HeadlessDesktop| samples.map(|name| bounds(app, name).size.height);

    for server in [false, true] {
        for viewport @ (width, _) in REVIEW_VIEWPORTS {
            let mut app = open_input(server, Some(viewport)).await;
            let medium = measure(&app);
            assert!(app.focus_named("input-draft"));
            app.press_key("x");
            assert!(app.focus_named("input-search"));
            app.press_key("q");

            let mut last = None;
            for choice in [
                "input-size-xsmall",
                "input-size-small",
                "input-size-medium",
                "input-size-large",
            ] {
                assert!(
                    contains(bounds(&app, "panel-detail-scroll"), bounds(&app, choice)),
                    "{choice} stays in view at {width}, server={server}"
                );
                assert!(app.enter_named(choice), "{choice}");
                let current = measure(&app);
                if let Some(previous) = last {
                    for ((name, height), prior) in samples.into_iter().zip(current).zip(previous) {
                        assert!(
                            height > prior,
                            "{choice} makes {name} taller at {width}, server={server}"
                        );
                    }
                }
                if choice == "input-size-medium" {
                    assert_eq!(current, medium, "Keep default Medium heights at {width}");
                }
                last = Some(current);
            }

            assert!(app.enter_named("input-reset"));
            assert_eq!(measure(&app), medium, "Reset to Medium heights at {width}");
        }
    }
}

#[valtron_test]
async fn field_rows_and_controls_share_the_centered_column() {
    for server in [false, true] {
        for viewport @ (width, _) in REVIEW_VIEWPORTS {
            let app = open_input(server, Some(viewport)).await;
            let sample = bounds(&app, "panel-content");
            let anchor = bounds(&app, "input-phone");
            assert!(
                (f32::from(sample.center().x - anchor.center().x)).abs() <= 1.,
                "Center the Input column at {width}, server={server}: {anchor:?} in {sample:?}"
            );
            assert!(
                anchor.size.width >= px(400.),
                "Use the available width for editable input"
            );
            for name in [
                "input-message-group",
                "input-example-group",
                "input-email",
                "input-center",
                "input-right",
                "input-custom",
                "input-color",
                "input-readonly",
                "input-password",
                "input-currency",
                "input-pattern",
                "input-validation",
                "input-content-username",
                "input-search",
                "input-search-composed-group",
                "input-search-disabled-group",
                "input-token-editor",
                "input-context",
                "input-list",
                "input-completion",
            ] {
                let field = bounds(&app, name);
                assert_eq!(field.left(), anchor.left(), "{name} left edge at {width}");
                assert_eq!(
                    field.right(),
                    anchor.right(),
                    "{name} right edge at {width}"
                );
            }
            for name in [
                "input-clear",
                "input-example-clear",
                "input-search-composed-select",
                "input-search-composed-clear",
                "input-search-disabled-clear",
            ] {
                let action = bounds(&app, name);
                assert!(
                    action.left() >= anchor.left() && action.right() <= anchor.right(),
                    "{name} stays inside the field column at {width}, server={server}"
                );
            }
        }
    }
}
