//! Open the Tabs panel and exercise named targets with desktop input.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

pub(crate) async fn open(server: bool) -> HeadlessDesktop {
    let mut host = crate::explorer(server).await;
    assert!(host.enter_named("catalog-components"));
    assert!(host.enter_named("Tabs"));
    host.resize(size(px(1320.), px(1000.)));
    host.redraw();
    host
}

pub(crate) fn reveal(host: &mut HeadlessDesktop, name: &str) {
    let viewport = host.named_bounds("panel-detail-scroll").unwrap();
    for _ in 0..16 {
        let bounds = host
            .named_bounds(name)
            .unwrap_or_else(|| panic!("Find {name}"));
        if viewport.contains(&bounds.center()) {
            return;
        }
        let step = if bounds.top() < viewport.top() {
            260.
        } else {
            -260.
        };
        host.scroll_event(ScrollEvent {
            position: viewport.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(step))),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        host.redraw();
    }
    panic!("Scroll {name} into view");
}

pub(crate) fn click(host: &mut HeadlessDesktop, name: &str) {
    reveal(host, name);
    let target = host.named_bounds(name).unwrap().center();
    host.pointer_press(target);
    host.pointer_release(target);
    host.redraw();
}

pub(crate) fn drag(host: &mut HeadlessDesktop, from: &str, to: &str, right: bool) {
    reveal(host, from);
    let start = host.named_bounds(from).unwrap().center();
    let target = host.named_bounds(to).unwrap();
    let offset = target.size.width * 0.25;
    let end = point(
        if right {
            target.right() - offset
        } else {
            target.left() + offset
        },
        target.center().y,
    );
    assert!(host
        .named_bounds("panel-detail-scroll")
        .unwrap()
        .contains(&end));
    host.pointer_press(start);
    host.pointer_drag(point(start.x + px(6.), start.y));
    host.pointer_drag(end);
    host.pointer_release(end);
    host.redraw();
}

pub(crate) fn context(host: &mut HeadlessDesktop, name: &str) {
    reveal(host, name);
    let position = host.named_bounds(name).unwrap().center();
    host.pointer_secondary_click(position);
    host.redraw();
}
