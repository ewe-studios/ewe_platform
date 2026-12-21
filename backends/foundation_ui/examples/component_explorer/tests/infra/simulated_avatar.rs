//! Open the shared Avatar panel on the simulated desktop.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

pub(crate) async fn open(server: bool) -> HeadlessDesktop {
    open_at_width(server, 1141.).await
}

pub(crate) async fn open_at_width(server: bool, width: f32) -> HeadlessDesktop {
    // Open the registered route before the first paint, without a resize or theme change.
    let mut catalog = crate::simulated_owned_outcomes::FrameCatalog::setup(server).await;
    catalog.tap("gallery-category").await;
    catalog.tap("category-visuals").await;
    catalog.tap("Avatar").await;
    let (view, core) = catalog.into_view();
    let app = HeadlessDesktop::open_with_launch(
        view,
        Some(core),
        size(px(width), px(1399.)),
        crate::native_theme().expect("Load the Explorer theme"),
        &crate::launch_assets(),
        !server,
    );
    assert_eq!(app.surface_error(), None);
    app
}
