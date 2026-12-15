//! Share simulated desktop input between the Radio test suites.

use foundation_ui_native::desktop::HeadlessDesktop;

pub(crate) async fn open(server: bool) -> HeadlessDesktop {
    crate::explorer(server).await
}

pub(crate) fn click(app: &mut HeadlessDesktop, name: &str) {
    let point = app
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Find {name}"))
        .center();
    app.pointer_press(point);
    app.pointer_release(point);
    app.redraw();
}
