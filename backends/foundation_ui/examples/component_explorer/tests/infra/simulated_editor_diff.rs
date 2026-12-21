//! Operate the Editor Diff panel on the simulated desktop.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

pub(crate) const ORIGINAL_HEADING: &str = "editor-diff-revision-original-heading";
pub(crate) const MODIFIED_HEADING: &str = "editor-diff-revision-modified-heading";
pub(crate) const ORIGINAL_LINE: &str = "editor-diff-revision-before-0";
pub(crate) const MODIFIED_LINE: &str = "editor-diff-revision-after-0";
pub(crate) const ORIGINAL_CHANGED_LINE: &str = "editor-diff-revision-before-9";
pub(crate) const MODIFIED_CHANGED_LINE: &str = "editor-diff-revision-after-9";
pub(crate) const ORIGINAL_NUMBER: &str = "editor-diff-revision-line-number-0";
pub(crate) const MODIFIED_NUMBER: &str = "editor-diff-revision-modified-line-number-0";
pub(crate) const CHANGED_ORIGINAL_NUMBER: &str = "editor-diff-revision-line-number-9";
pub(crate) const CHANGED_MODIFIED_NUMBER: &str = "editor-diff-revision-modified-line-number-9";
pub(crate) const ORIGINAL_CHANGE_ICON: &str = "editor-diff-revision-before-icon-9";
pub(crate) const MODIFIED_CHANGE_ICON: &str = "editor-diff-revision-after-icon-9";
pub(crate) const REVISION_VIEWPORT: &str = "editor-diff-revision";

pub(crate) async fn open(server: bool) -> HeadlessDesktop {
    let mut desktop = crate::explorer(server).await;
    assert!(desktop.enter_named("catalog-components"), "Open Components");
    assert!(desktop.enter_named("EditorDiff"), "Open Editor Diff");
    desktop.redraw();
    desktop
}

pub(crate) fn resize(desktop: &mut HeadlessDesktop, width: f32) {
    desktop.resize(size(px(width), px(760.)));
}

pub(crate) fn select_option(desktop: &mut HeadlessDesktop, option: &str) -> bool {
    if !desktop.enter_named("editor-diff-options") {
        return false;
    }
    desktop.redraw();
    let activated = desktop.enter_named(option);
    desktop.redraw();
    activated
}

pub(crate) fn scroll(desktop: &mut HeadlessDesktop, pixels: f32, original: bool) {
    let viewport = desktop
        .named_bounds(REVISION_VIEWPORT)
        .expect("Measure the comparison viewport");
    let center = viewport.center();
    let quarter = (viewport.right() - viewport.left()) / 4.;
    let x = if original {
        center.x - quarter
    } else {
        center.x + quarter
    };
    desktop.scroll_event(ScrollEvent {
        position: point(x, center.y),
        delta: ScrollDelta::Pixels(point(px(0.), px(pixels))),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Pointer,
    });
    desktop.redraw();
}

pub(crate) fn copy_scrolled_source(desktop: &mut HeadlessDesktop) -> (String, String) {
    let line = desktop.named_bounds(MODIFIED_LINE).expect("Show Modified");
    let (select_all, copy) = if cfg!(target_os = "macos") {
        ("cmd-a", "cmd-c")
    } else {
        ("ctrl-a", "ctrl-c")
    };
    desktop.scroll_event(ScrollEvent {
        position: line.center(),
        delta: ScrollDelta::Pixels(point(px(-2000.), px(0.))),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Pointer,
    });
    desktop.redraw();
    let y = line.center().y;
    desktop.pointer_press(point(line.right() - px(80.), y));
    let end = point(line.right() - px(2.), y);
    desktop.pointer_drag(end);
    desktop.pointer_release(end);
    desktop.press_key(copy);
    let suffix = desktop.clipboard_text().expect("Copy the end of the line");
    // Select All covers the complete pane. Use the line shortcuts to verify the first line.
    desktop.press_key(select_all);
    desktop.press_key(copy);
    assert_eq!(
        desktop.clipboard_text().as_deref(),
        Some(include_str!(
            "../acceptance/controls/editor_diff/modified.txt"
        ))
    );
    desktop.pointer_press(end);
    desktop.pointer_release(end);
    desktop.press_key("home");
    desktop.press_key("shift-end");
    desktop.press_key(copy);
    let source = desktop.clipboard_text().expect("Copy the full source line");
    (suffix, source)
}

/// Read the right edge of the longest replacement after scrolling each pane.
pub(crate) fn schedule_edges(desktop: &mut HeadlessDesktop) -> [String; 2] {
    let viewport = desktop
        .named_bounds(REVISION_VIEWPORT)
        .expect("Measure the source");
    let line = "editor-diff-revision-after-37";
    let bounds = |desktop: &HeadlessDesktop, name: &str| {
        desktop.named_bounds(name).expect("Measure a schedule row")
    };
    let distance = viewport.center().y - bounds(desktop, line).center().y;
    scroll(desktop, distance.into(), true);
    let original = "editor-diff-revision-before-37";
    let number = "editor-diff-revision-modified-line-number-37";
    let gutter = bounds(desktop, number);
    let heading = bounds(desktop, MODIFIED_HEADING);
    let mut read_edge = |target| {
        let position = bounds(desktop, target).center();
        assert!(position.y > viewport.top() && position.y < viewport.bottom());
        desktop.scroll_event(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(-2000.), px(0.))),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        desktop.redraw();
        assert_eq!(bounds(desktop, number), gutter);
        assert_eq!(bounds(desktop, MODIFIED_HEADING), heading);
        let row = bounds(desktop, line);
        assert_eq!(row.top(), bounds(desktop, original).top());
        assert_eq!(row.size.height, bounds(desktop, MODIFIED_LINE).size.height);
        let y = row.center().y;
        let end = point(row.right() - px(1.), y);
        desktop.pointer_press(point(row.left() + px(1.), y));
        desktop.pointer_drag(end);
        desktop.pointer_release(end);
        desktop.press_key(if cfg!(target_os = "macos") {
            "cmd-c"
        } else {
            "ctrl-c"
        });
        desktop.clipboard_text().expect("Copy the visible schedule")
    };
    [read_edge(line), read_edge(original)]
}
