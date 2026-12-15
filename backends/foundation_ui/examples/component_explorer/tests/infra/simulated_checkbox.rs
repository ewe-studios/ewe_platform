//! Share the Checkbox route and desktop input helpers.

use foundation_ui_native::desktop::{px, HeadlessDesktop};
use gpui::{
    point, Bounds, Modifiers, Pixels, Point, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase,
};

pub(crate) async fn open_detail(server: bool) -> HeadlessDesktop {
    let mut host = crate::explorer(server).await;
    assert!(host.enter_named("catalog-components"), "Open Components");
    assert!(host.enter_named("Checkbox"), "Open the Checkbox example");
    host.redraw();
    host
}

pub(crate) struct PointerTarget {
    pub viewport: Bounds<Pixels>,
    pub bounds: Bounds<Pixels>,
    pub position: Point<Pixels>,
    scrolled: bool,
    moved: bool,
}

impl PointerTarget {
    pub(crate) fn fits_vertically(&self) -> bool {
        self.bounds.top() >= self.viewport.top() && self.bounds.bottom() <= self.viewport.bottom()
    }
}

pub(crate) fn prepare_pointer(host: &mut HeadlessDesktop, name: &str) -> Option<PointerTarget> {
    let viewport = host.named_bounds("panel-detail-scroll")?;
    let item = host.named_bounds(name)?;
    let scrolled = item.top() < viewport.top() || item.bottom() > viewport.bottom();
    if scrolled {
        host.scroll_event(ScrollEvent {
            position: viewport.center(),
            delta: ScrollDelta::Pixels(point(px(0.), viewport.center().y - item.center().y)),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        host.redraw();
    }
    let bounds = host.named_bounds(name)?;
    let mut position = bounds.center();
    if host.named_text(name).is_some_and(|text| !text.is_empty()) {
        // Hit the label past the indicator and its leading padding.
        position.x = bounds.right() - px(16.);
    }
    Some(PointerTarget {
        viewport,
        bounds,
        position,
        scrolled,
        moved: bounds != item,
    })
}

pub(crate) fn click_at(host: &mut HeadlessDesktop, position: Point<Pixels>) {
    host.pointer_press(position);
    host.pointer_release(position);
    host.redraw();
}

pub(crate) fn click(host: &mut HeadlessDesktop, name: &str) {
    let target = prepare_pointer(host, name).unwrap_or_else(|| panic!("Find {name}"));
    if target.scrolled {
        assert!(target.moved, "Scroll to {name}");
    }
    assert!(target.fits_vertically(), "Show {name}: {:?}", target.bounds);
    assert!(target.viewport.contains(&target.position), "Reach {name}");
    click_at(host, target.position);
}

pub(crate) fn space(host: &mut HeadlessDesktop, name: &str) {
    assert!(host.focus_named(name), "Focus {name}");
    host.press_key("space");
    host.redraw();
}
