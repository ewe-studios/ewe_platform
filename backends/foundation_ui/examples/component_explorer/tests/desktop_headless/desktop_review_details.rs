use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

use super::explorer;

async fn open_panel(server: bool, key: &str) -> HeadlessDesktop {
    let mut host = explorer(server).await;
    assert!(host.enter_named("catalog-components"));
    assert!(host.enter_named(key));
    host.redraw();
    host
}

fn tap(host: &mut HeadlessDesktop, name: &str) {
    let point = host
        .named_bounds(name)
        .expect("Measure the control")
        .center();
    host.pointer_press(point);
    host.pointer_release(point);
    host.redraw();
}

#[valtron_test]
async fn desktop_review_disabled_button_paint_matches_its_activation_state() {
    for server in [false, true] {
        for width in [1320., 640.] {
            let mut host = open_panel(server, "Button").await;
            host.resize(size(px(width), px(760.)));
            assert!(!host.enter_named("button-locked"));
            assert!(!host.enter_named("button-finish"));
            tap(&mut host, "button-locked");
            tap(&mut host, "button-finish");
            assert_eq!(
                host.named_text("button-activation-count").as_deref(),
                Some("Accepted activations: 0")
            );

            let face = |host: &mut HeadlessDesktop, name| {
                let bounds = host.named_bounds(name).unwrap().scale(host.scale_factor());
                host.painted_quads()
                    .into_iter()
                    .find(|quad| quad.bounds == bounds)
                    .unwrap_or_else(|| panic!("The button {name} has no painted face"))
            };
            let locked = face(&mut host, "button-locked");
            let finish = face(&mut host, "button-finish");
            let save = face(&mut host, "button-save");
            assert_eq!(locked.background, finish.background);
            assert!(host.enter_named("button-save"));
            host.redraw();
            assert!(!host.enter_named("button-save"));
            let active_finish = face(&mut host, "button-finish");
            assert_eq!(active_finish.background, save.background);
            assert_ne!(locked.background, save.background);
            tap(&mut host, "button-finish");
            assert_eq!(
                host.named_text("button-activation-count").as_deref(),
                Some("Accepted activations: 2")
            );
            assert!(!host.enter_named("button-finish"));
        }
    }
}

#[valtron_test]
async fn desktop_review_editor_diff_keeps_labeled_columns_aligned() {
    for server in [false, true] {
        let mut host = open_panel(server, "EditorDiff").await;
        for width in [1320., 640.] {
            host.resize(size(px(width), px(760.)));
            assert_eq!(
                host.named_text("editor-diff-revision-original-heading")
                    .as_deref(),
                Some("Original")
            );
            assert_eq!(
                host.named_text("editor-diff-revision-modified-heading")
                    .as_deref(),
                Some("Modified")
            );
            for show_gutter in [false, true] {
                let before = host.named_bounds("editor-diff-revision-before-0").unwrap();
                let after = host.named_bounds("editor-diff-revision-after-0").unwrap();
                let original = host
                    .named_bounds("editor-diff-revision-original-heading")
                    .unwrap();
                let modified = host
                    .named_bounds("editor-diff-revision-modified-heading")
                    .unwrap();
                let rail = host.named_bounds("editor-diff-revision").unwrap();
                assert_eq!(before.top(), after.top());
                assert!(after.left() >= before.right() + px(8.));
                assert!(after.right() <= rail.right());
                assert_eq!(before.left(), original.left());
                assert_eq!(after.left(), modified.left());
                assert!(host.enter_named("editor-diff-gutters"));
                host.redraw();
                assert_eq!(
                    host.named_text("editor-diff-gutters-status").as_deref(),
                    Some(if show_gutter {
                        "Line numbers hidden"
                    } else {
                        "Line numbers shown"
                    })
                );
            }
            let read_top = |host: &HeadlessDesktop, name| host.named_bounds(name).unwrap().top();
            let before = "editor-diff-revision-before-0";
            let after = "editor-diff-revision-after-0";
            let heading = "editor-diff-revision-original-heading";
            let line_y = read_top(&host, before);
            let heading_y = read_top(&host, heading);
            let rail = host.named_bounds("editor-diff-revision").unwrap();
            for delta in [-96., 96.] {
                host.scroll_event(ScrollEvent {
                    position: rail.center(),
                    delta: ScrollDelta::Pixels(point(px(0.), px(delta))),
                    modifiers: Modifiers::default(),
                    touch_phase: TouchPhase::Moved,
                    source: ScrollSource::Pointer,
                });
                host.redraw();
                let before_y = read_top(&host, before);
                assert_eq!(before_y, read_top(&host, after));
                assert_eq!(read_top(&host, heading), heading_y);
                if delta < 0. {
                    assert!(before_y < line_y);
                } else {
                    assert_eq!(before_y, line_y);
                }
            }
        }
    }
}
