//! Open the Badge route and read desktop tree names for either suite.

use foundation_ui_native::desktop::HeadlessDesktop;

pub(crate) async fn open(server: bool) -> HeadlessDesktop {
    let mut app = crate::explorer(server).await;
    assert!(app.enter_named("catalog-components"), "Open Components");
    crate::type_into(&mut app, "component-search", "badge");
    assert!(app.enter_named("Badge"), "Open the Badge example");
    app.redraw();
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
