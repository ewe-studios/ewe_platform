//! Measure labeled row geometry through the original desktop input sequence.

use crate::simulated_editor_diff::{
    open, resize, scroll, select_option, MODIFIED_HEADING, MODIFIED_LINE, ORIGINAL_HEADING,
    ORIGINAL_LINE, REVISION_VIEWPORT,
};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::px;

#[valtron_test]
async fn comparison_keeps_column_geometry_and_fixed_headings() {
    for server in [false, true] {
        let mut desktop = open(server).await;
        for width in [1320., 640.] {
            resize(&mut desktop, width);
            for option in ["editor-diff-gutters-left", "editor-diff-gutters-center"] {
                assert!(select_option(&mut desktop, option));
                let before = desktop.named_bounds(ORIGINAL_LINE).unwrap();
                let after = desktop.named_bounds(MODIFIED_LINE).unwrap();
                let original = desktop.named_bounds(ORIGINAL_HEADING).unwrap();
                let modified = desktop.named_bounds(MODIFIED_HEADING).unwrap();
                let viewport = desktop.named_bounds(REVISION_VIEWPORT).unwrap();
                assert_eq!(before.top(), after.top());
                assert!(
                    after.left() >= before.right() + px(8.),
                    "Keep the eight-pixel column gap"
                );
                assert!(
                    after.right() <= viewport.right(),
                    "Keep Modified inside the viewport"
                );
                assert!(before.left() >= original.left());
                assert!(after.left() >= modified.left());
            }

            let line_y = desktop.named_bounds(ORIGINAL_LINE).unwrap().top();
            let original_heading_y = desktop.named_bounds(ORIGINAL_HEADING).unwrap().top();
            let modified_heading_y = desktop.named_bounds(MODIFIED_HEADING).unwrap().top();

            for (delta, original) in [(-96., true), (96., false)] {
                scroll(&mut desktop, delta, original);
                let before_y = desktop.named_bounds(ORIGINAL_LINE).unwrap().top();
                let after_y = desktop.named_bounds(MODIFIED_LINE).unwrap().top();
                assert_eq!(before_y, after_y);
                assert_eq!(
                    desktop.named_bounds(ORIGINAL_HEADING).unwrap().top(),
                    original_heading_y
                );
                assert_eq!(
                    desktop.named_bounds(MODIFIED_HEADING).unwrap().top(),
                    modified_heading_y
                );
                if delta < 0. {
                    assert!(before_y < line_y);
                } else {
                    assert_eq!(before_y, line_y);
                }
            }
        }
    }
}

#[valtron_test]
async fn selection_and_find_keep_the_two_revisions_separate() {
    let mut desktop = open(false).await;
    resize(&mut desktop, 1320.);
    let (copy, find) = if cfg!(target_os = "macos") {
        ("cmd-c", "cmd-f")
    } else {
        ("ctrl-c", "ctrl-f")
    };
    for (side, query, first, second) in [
        (
            "before",
            "schedule",
            "        Self { progress: 72. }",
            "    }",
        ),
        (
            "after",
            "milestone",
            "        Self { progress: 84. }",
            "    }",
        ),
    ] {
        let line = format!("editor-diff-revision-{side}-9");
        let bounds = desktop.named_bounds(&line).expect("Locate line ten");
        desktop.pointer_press(bounds.center());
        desktop.pointer_release(bounds.center());
        desktop.press_key("home");
        desktop.press_key("shift-down");
        desktop.press_key("shift-end");
        desktop.press_key(copy);
        assert_eq!(desktop.clipboard_text(), Some(format!("{first}\n{second}")));
        desktop.press_key("home");
        desktop.press_key(find);
        for character in query.chars() {
            desktop.press_key(&character.to_string());
        }
        desktop.press_key("enter");
        desktop.redraw();
        desktop.press_key("escape");
        desktop.press_key(copy);
        assert_eq!(desktop.clipboard_text().as_deref(), Some(query));
        desktop.redraw();
        let viewport = desktop.named_bounds(REVISION_VIEWPORT).unwrap();
        let original = desktop
            .named_bounds("editor-diff-revision-before-37")
            .unwrap();
        let modified = desktop
            .named_bounds("editor-diff-revision-after-37")
            .unwrap();
        assert_eq!(original.top(), modified.top());
        assert!(viewport.contains(&original.center()));
        scroll(&mut desktop, 10000., true);
    }
}

#[valtron_test]
async fn folding_one_constructor_keeps_the_other_change_visible() {
    let mut desktop = open(false).await;
    resize(&mut desktop, 1320.);
    let changes = |desktop: &mut foundation_ui_native::desktop::HeadlessDesktop| {
        let paint = desktop.painted_quads();
        ["before", "after"].map(|side| {
            let cell = desktop
                .named_bounds(&format!("editor-diff-revision-{side}-cell-9"))
                .unwrap()
                .scale(desktop.scale_factor());
            paint.iter().any(|quad| {
                if quad.bounds != cell {
                    return false;
                }
                let Some(color) = quad.background.as_solid() else {
                    return false;
                };
                let rgb: gpui::Rgba = color.into();
                (rgb.r - rgb.g).abs() > 0.04
            })
        })
    };
    assert_eq!(changes(&mut desktop), [true, true]);
    for (side, folded) in [("before", [false, true]), ("after", [true, false])] {
        let toggle = desktop
            .named_bounds(&format!("editor-diff-revision-{side}-icon-8"))
            .expect("Measure the constructor fold control")
            .center();
        for expected in [folded, [true, true]] {
            desktop.pointer_press(toggle);
            desktop.pointer_release(toggle);
            desktop.redraw();
            assert_eq!(changes(&mut desktop), expected);
        }
    }
}

#[valtron_test]
async fn toolbar_and_gutters_fit_the_desktop_window() {
    let mut desktop = open(false).await;
    resize(&mut desktop, 1078.);
    let options = desktop
        .named_bounds("editor-diff-options")
        .expect("Measure Options");
    assert_eq!(
        desktop.named_text("editor-diff-options").as_deref(),
        Some("Options")
    );
    assert_eq!(options.size.width, px(69.));
    assert_eq!(options.size.height, px(24.));
    let original = desktop.named_bounds(ORIGINAL_LINE).unwrap();
    let modified = desktop.named_bounds(MODIFIED_LINE).unwrap();
    let left = desktop
        .named_bounds("editor-diff-revision-line-number-0")
        .unwrap();
    let right = desktop
        .named_bounds("editor-diff-revision-modified-line-number-0")
        .unwrap();
    assert!(left.left() - original.right() >= px(5.));
    assert!(modified.left() - right.right() >= px(5.));
}
