//! Open the Image panel and reach its controls on the simulated desktop.

use foundation_ui_native::desktop::{px, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

pub(crate) async fn open_gallery(server: bool) -> HeadlessDesktop {
    let mut app = crate::explorer(server).await;
    assert!(app.enter_named("catalog-components"));
    app
}

pub(crate) async fn open(server: bool) -> HeadlessDesktop {
    let mut app = open_gallery(server).await;
    crate::type_into(&mut app, "component-search", "image");
    assert!(app.enter_named("Image"));
    app.redraw();
    app
}

pub(crate) fn click(app: &mut HeadlessDesktop, name: &str) {
    let viewport = app.named_bounds("panel-detail-scroll").unwrap();
    let item = app.named_bounds(name).unwrap();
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
    let target = app.named_bounds(name).unwrap().center();
    assert!(viewport.contains(&target), "Reach {name}");
    app.pointer_press(target);
    app.pointer_release(target);
    app.redraw();
}
