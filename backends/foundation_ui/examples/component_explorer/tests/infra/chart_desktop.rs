//! Open and scroll the Chart panel in the simulated desktop host.

use foundation_ui_native::desktop::{px, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

use crate::chart::protocol::Margins;

pub(crate) fn reveal(app: &mut HeadlessDesktop, name: &str) -> Option<Margins> {
    let viewport = app.named_bounds("panel-detail-scroll")?;
    let bounds = app.named_bounds(name)?;
    app.scroll_event(ScrollEvent {
        position: viewport.center(),
        delta: ScrollDelta::Pixels(point(px(0.), viewport.center().y - bounds.center().y)),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Pointer,
    });
    app.redraw();
    let shown = app.named_bounds(name)?;
    Some(Margins {
        top: (shown.top() - viewport.top()).into(),
        bottom: (viewport.bottom() - shown.bottom()).into(),
        left: (shown.left() - viewport.left()).into(),
        right: (viewport.right() - shown.right()).into(),
    })
}
