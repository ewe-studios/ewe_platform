//! Open `NumberInput` routes and read their draft state.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

pub(crate) async fn open_catalog(server: bool) -> HeadlessDesktop {
    let mut app = crate::explorer(server).await;
    assert!(app.enter_named("catalog-components"), "Open Components");
    app
}

pub(crate) async fn open_detail(server: bool) -> HeadlessDesktop {
    let mut app = open_catalog(server).await;
    assert!(app.enter_named("NumberInput"), "Open NumberInput");
    app
}

pub(crate) async fn open_preview(server: bool) -> HeadlessDesktop {
    let mut app = open_catalog(server).await;
    crate::type_into(&mut app, "component-search", "numberinput");
    app
}

pub(crate) fn observe_draft(app: &HeadlessDesktop, name: &str) -> (Option<String>, Option<String>) {
    let draft = app.draft_value(name);
    (draft, app.surface_error())
}

pub(crate) fn resize(app: &mut HeadlessDesktop, width: f32, height: f32) {
    app.resize(size(px(width), px(height)));
    app.redraw();
}
