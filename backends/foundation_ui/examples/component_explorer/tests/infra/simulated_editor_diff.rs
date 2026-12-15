//! Operate the Editor Diff panel on the simulated desktop.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

pub(crate) const ORIGINAL_HEADING: &str = "editor-diff-revision-original-heading";
pub(crate) const MODIFIED_HEADING: &str = "editor-diff-revision-modified-heading";
pub(crate) const ORIGINAL_LINE: &str = "editor-diff-revision-before-0";
pub(crate) const MODIFIED_LINE: &str = "editor-diff-revision-after-0";
pub(crate) const LINE_NUMBER: &str = "editor-diff-revision-line-number-0";
pub(crate) const GUTTER_STATUS: &str = "editor-diff-gutters-status";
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

pub(crate) fn toggle_line_numbers(desktop: &mut HeadlessDesktop) -> bool {
    let activated = desktop.enter_named("editor-diff-gutters");
    desktop.redraw();
    activated
}

pub(crate) fn scroll(desktop: &mut HeadlessDesktop, pixels: f32) {
    let viewport = desktop
        .named_bounds(REVISION_VIEWPORT)
        .expect("Measure the comparison viewport");
    desktop.scroll_event(ScrollEvent {
        position: viewport.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(pixels))),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Pointer,
    });
    desktop.redraw();
}
