//! Open Sidebar fixtures and deliver desktop pointer and keyboard input.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

pub(crate) async fn open_catalog(server: bool) -> HeadlessDesktop {
    let mut host = crate::explorer(server).await;
    assert!(host.enter_named("catalog-components"));
    host
}

pub(crate) async fn open_detail(server: bool) -> HeadlessDesktop {
    let mut host = open_catalog(server).await;
    assert!(host.enter_named("Sidebar"));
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

pub(crate) fn click(host: &mut HeadlessDesktop, name: &str) {
    reveal(host, name);
    let point = host.named_bounds(name).unwrap().center();
    host.pointer_press(point);
    host.pointer_release(point);
    host.redraw();
}

pub(crate) fn enter(host: &mut HeadlessDesktop, name: &str) -> bool {
    let accepted = host.enter_named(name);
    host.redraw();
    accepted
}

pub(crate) fn resize(host: &mut HeadlessDesktop, width: f32, height: f32) {
    host.resize(size(px(width), px(height)));
    host.redraw();
}
