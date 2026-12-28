//! Open the Image panel and reach its controls on the simulated desktop.

use foundation_ui_native::desktop::HeadlessDesktop;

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
