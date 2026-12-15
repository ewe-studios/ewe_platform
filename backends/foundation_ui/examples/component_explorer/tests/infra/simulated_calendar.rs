//! Shared native desktop inputs for the Calendar example.

use foundation_ui_native::desktop::{px, HeadlessDesktop};
use gpui::{point, size, Pixels, Point, ScrollDelta, ScrollEvent};

pub(crate) async fn open(server: bool) -> HeadlessDesktop {
    let mut desktop = crate::explorer(server).await;
    assert!(desktop.enter_named("catalog-components"));
    assert!(
        desktop.enter_named("Calendar"),
        "Open Calendar, server = {server}"
    );
    desktop
}

pub(crate) fn center(desktop: &HeadlessDesktop, control: &str) -> Point<Pixels> {
    desktop
        .named_bounds(control)
        .unwrap_or_else(|| panic!("Measure {control}"))
        .center()
}

pub(crate) fn click(desktop: &mut HeadlessDesktop, control: &str) {
    let position = center(desktop, control);
    desktop.pointer_press(position);
    desktop.pointer_release(position);
    desktop.redraw();
}

pub(crate) fn scroll(desktop: &mut HeadlessDesktop, position: Point<Pixels>, x: Pixels, y: Pixels) {
    desktop.scroll_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(x, y)),
        ..Default::default()
    });
}

pub(crate) fn narrow(desktop: &mut HeadlessDesktop) {
    desktop.resize(size(px(640.), px(760.)));
}

pub(crate) fn reveal(desktop: &mut HeadlessDesktop, heading: &str) {
    let viewport = desktop
        .named_bounds("panel-detail-scroll")
        .expect("Measure example viewport");
    let heading = desktop
        .named_bounds(heading)
        .expect("Measure example heading");
    let distance = (viewport.top() + px(8.) - heading.top()).min(px(0.));
    let position = point(viewport.left() + px(8.), viewport.top() + px(8.));
    scroll(desktop, position, px(0.), distance);
}
