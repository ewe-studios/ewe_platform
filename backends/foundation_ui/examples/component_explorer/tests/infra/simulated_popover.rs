//! Drive named Popover controls on the simulated desktop.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{Bounds, Pixels};

pub(crate) fn bounds(app: &HeadlessDesktop, name: &str) -> Bounds<Pixels> {
    app.named_bounds(name)
        .unwrap_or_else(|| panic!("Measure {name}"))
}

pub(crate) fn redraw(app: &mut HeadlessDesktop) {
    app.redraw();
    assert_eq!(app.surface_error(), None);
}

pub(crate) fn enter(app: &mut HeadlessDesktop, name: &str) -> bool {
    let accepted = app.enter_named(name);
    if accepted {
        redraw(app);
    }
    accepted
}

pub(crate) fn activate(app: &mut HeadlessDesktop, name: &str) {
    assert!(enter(app, name), "Activate {name}");
}

pub(crate) fn click(app: &mut HeadlessDesktop, name: &str) {
    let point = bounds(app, name).center();
    app.pointer_press(point);
    app.pointer_release(point);
    redraw(app);
}

pub(crate) async fn panel(server: bool) -> HeadlessDesktop {
    let mut app = crate::explorer(server).await;
    activate(&mut app, "Popover");
    app.press_key("escape");
    redraw(&mut app);
    app
}

pub(crate) fn resize(app: &mut HeadlessDesktop, width: f32, height: f32) {
    app.resize(size(px(width), px(height)));
}

pub(crate) fn scroll_list_to_end(app: &mut HeadlessDesktop) {
    app.scroll_to_offset("popover-rows", px(-480.));
    redraw(app);
}
