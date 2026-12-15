//! Send pointer input to a visible Toggle control on the simulated desktop.

use foundation_ui_native::desktop::{px, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

pub(crate) fn reveal(host: &mut HeadlessDesktop, name: &str) {
    let viewport = host
        .named_bounds("panel-detail-scroll")
        .expect("Find the detail viewport");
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
    let shown = host
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Find {name} after scroll"));
    assert!(
        shown.top() >= viewport.top() && shown.bottom() <= viewport.bottom(),
        "Show {name} in the detail viewport"
    );
}

pub(crate) fn click(host: &mut HeadlessDesktop, name: &str) {
    reveal(host, name);
    let point = host.named_bounds(name).unwrap().center();
    host.pointer_press(point);
    host.pointer_release(point);
    host.redraw();
}
