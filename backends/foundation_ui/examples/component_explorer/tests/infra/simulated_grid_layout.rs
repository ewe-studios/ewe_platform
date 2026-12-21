//! Open and operate `GridLayout` on the simulated desktop.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

pub(crate) async fn open(server: bool) -> HeadlessDesktop {
    let mut app = crate::explorer(server).await;
    assert!(app.enter_named("catalog-components"), "Open Components");
    assert!(app.enter_named("GridLayout"), "Open GridLayout");
    app.redraw();
    app
}

pub(crate) fn resize(app: &mut HeadlessDesktop, width: f32) {
    app.resize(size(px(width), px(760.)));
}

pub(crate) fn enable_editing(app: &mut HeadlessDesktop) {
    let point = app
        .named_bounds("grid-layout-edit")
        .expect("Draw Toggle editing")
        .center();
    app.pointer_press(point);
    app.pointer_release(point);
    app.redraw();
}

pub(crate) fn drag_to_occupied_cell(app: &mut HeadlessDesktop) {
    drag_activity_to(app, "grid-layout-occupied");
}

pub(crate) fn drag_to_available_cell(app: &mut HeadlessDesktop) {
    drag_activity_to(app, "grid-layout-target");
}

fn drag_activity_to(app: &mut HeadlessDesktop, destination: &str) {
    let activity = app
        .named_bounds("grid-layout-activity")
        .expect("Draw Activity")
        .center();
    let target = app
        .named_bounds(destination)
        .expect("Draw the drop target")
        .center();
    app.pointer_press(activity);
    app.pointer_drag(gpui::point(activity.x + px(20.), activity.y));
    app.pointer_drag(target);
    app.pointer_release(target);
    app.redraw();
}
