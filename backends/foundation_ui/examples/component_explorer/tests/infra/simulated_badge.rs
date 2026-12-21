//! Open the shared Badge panel on the simulated desktop.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

pub(crate) async fn open(server: bool) -> HeadlessDesktop {
    gallery(server, true).await
}

pub(crate) async fn preview(server: bool) -> HeadlessDesktop {
    gallery(server, false).await
}

async fn gallery(server: bool, detail: bool) -> HeadlessDesktop {
    // Open the registered route before the first paint, without a resize or theme change.
    let mut catalog = crate::simulated_owned_outcomes::FrameCatalog::setup(server).await;
    catalog.tap("gallery-category").await;
    catalog.tap("category-visuals").await;
    if detail {
        catalog.tap("Badge").await;
    }
    let (view, core) = catalog.into_view();
    let app = HeadlessDesktop::open_with_launch(
        view,
        Some(core),
        size(px(1141.), px(1399.)),
        crate::native_theme().expect("Load the Explorer theme"),
        &crate::launch_assets(),
        !server,
    );
    assert_eq!(app.surface_error(), None);
    app
}

pub(crate) fn accessible_names(app: &HeadlessDesktop) -> Vec<String> {
    let tree: serde_json::Value = serde_json::from_str(
        &app.current_accessibility_tree()
            .expect("Read the desktop accessibility tree"),
    )
    .expect("Decode the desktop accessibility tree");
    tree["nodes"]
        .as_object()
        .expect("Read the desktop tree nodes")
        .values()
        .filter_map(|node| node["aria"]["label"].as_str().map(str::to_owned))
        .collect()
}
