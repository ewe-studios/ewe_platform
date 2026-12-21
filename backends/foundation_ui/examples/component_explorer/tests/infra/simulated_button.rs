//! Open and operate Button on the simulated desktop.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

pub(crate) async fn open(server: bool, width: f32) -> HeadlessDesktop {
    let mut desktop = open_gallery(server).await;
    desktop.resize(size(px(width), px(760.)));
    desktop
}

pub(crate) async fn open_gallery(server: bool) -> HeadlessDesktop {
    let mut catalog = crate::simulated_owned_outcomes::FrameCatalog::setup(server).await;
    catalog.tap("catalog-components").await;
    catalog.tap("Button").await;
    let (view, core) = catalog.into_view();
    let desktop = HeadlessDesktop::open_with_launch(
        view,
        Some(core),
        size(px(1320.), px(900.)),
        crate::native_theme().unwrap(),
        &crate::launch_assets(),
        !server,
    );
    assert_eq!(desktop.surface_error(), None);
    desktop
}

pub(crate) fn click(desktop: &mut HeadlessDesktop, control: &str) {
    let point = desktop
        .named_bounds(control)
        .unwrap_or_else(|| panic!("Measure {control}"))
        .center();
    desktop.pointer_press(point);
    desktop.pointer_release(point);
    desktop.redraw();
}
