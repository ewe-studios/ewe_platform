//! Open the Components catalog and send input through the simulated desktop.

use foundation_ui_native::desktop::{px, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

pub(crate) async fn catalog(server: bool) -> HeadlessDesktop {
    let mut app = crate::explorer(server).await;
    assert!(app.enter_named("catalog-components"), "Open Components");
    app
}

pub(crate) fn activate(app: &mut HeadlessDesktop, name: &str) -> bool {
    let accepted = app.enter_named(name);
    app.redraw();
    accepted
}

pub(crate) fn press_key(app: &mut HeadlessDesktop, name: &str, key: &str) -> bool {
    let focused = app.focus_named(name);
    if focused {
        app.press_key(key);
        app.redraw();
    }
    focused
}

pub(crate) fn choose(app: &mut HeadlessDesktop, name: &str, across: f32, down: f32) {
    let viewport = app
        .named_bounds("panel-detail-scroll")
        .expect("Find the Slider detail viewport");
    let item = app
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Find {name}"));
    if item.top() < viewport.top() || item.bottom() > viewport.bottom() {
        app.scroll_event(ScrollEvent {
            position: viewport.center(),
            delta: ScrollDelta::Pixels(point(px(0.), viewport.center().y - item.center().y)),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        app.redraw();
    }
    let bounds = app
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Find {name} after scrolling"));
    let position = point(
        bounds.left() + bounds.size.width * across,
        bounds.top() + bounds.size.height * down,
    );
    assert!(viewport.contains(&position), "Reach {name}");
    app.pointer_press(position);
    app.pointer_release(position);
    app.redraw();
}
