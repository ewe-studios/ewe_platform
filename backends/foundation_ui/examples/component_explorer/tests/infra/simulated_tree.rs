//! Open the File tree example and dispatch named pointer inputs.

use foundation_ui_native::desktop::HeadlessDesktop;

pub(crate) async fn open(server: bool) -> HeadlessDesktop {
    crate::explorer(server).await
}

pub(crate) fn click(app: &mut HeadlessDesktop, name: &str) {
    let point = center(app, name);
    app.pointer_press(point);
    app.pointer_release(point);
    app.redraw();
}

pub(crate) fn secondary_click(app: &mut HeadlessDesktop, name: &str) {
    app.pointer_secondary_click(center(app, name));
    app.redraw();
}

pub(crate) fn drag_away_from_folder(app: &mut HeadlessDesktop) {
    let folder = center(app, "tree-select-src");
    let away = center(app, "tree-select-item");
    app.pointer_press(folder);
    app.pointer_drag(away);
    app.pointer_release(away);
}

fn center(app: &HeadlessDesktop, name: &str) -> gpui::Point<gpui::Pixels> {
    app.named_bounds(name)
        .unwrap_or_else(|| panic!("Find {name}"))
        .center()
}
