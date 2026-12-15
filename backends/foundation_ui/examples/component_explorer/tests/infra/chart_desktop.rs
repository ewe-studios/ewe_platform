//! Open and scroll the Chart panel in the simulated desktop host.

use foundation_ui_native::desktop::{px, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

use super::{explorer, type_into};

pub(crate) async fn open(server: bool) -> HeadlessDesktop {
    let mut app = explorer(server).await;
    assert!(app.enter_named("catalog-components"));
    type_into(&mut app, "component-search", "chart");
    assert!(app.enter_named("Chart"));
    app.redraw();
    app
}

pub(crate) fn reveal(app: &mut HeadlessDesktop, name: &str) {
    let viewport = app.named_bounds("panel-detail-scroll").unwrap();
    let bounds = app
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Missing {name}"));
    app.scroll_event(ScrollEvent {
        position: viewport.center(),
        delta: ScrollDelta::Pixels(point(px(0.), viewport.center().y - bounds.center().y)),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Pointer,
    });
    app.redraw();
    let shown = app.named_bounds(name).unwrap();
    assert!(
        shown.top() >= viewport.top() && shown.bottom() <= viewport.bottom(),
        "{name} {shown:?} {viewport:?}"
    );
    assert!(
        shown.left() >= viewport.left() && shown.right() <= viewport.right(),
        "{name}"
    );
}
