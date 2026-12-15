//! Share the Input routes and accessible frame reader on the simulated desktop.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use serde_json::{Map, Value};

pub(crate) const REVIEW_VIEWPORTS: [(f32, f32); 2] = [(640., 760.), (1320., 1000.)];

pub(crate) async fn open_input(server: bool, viewport: Option<(f32, f32)>) -> HeadlessDesktop {
    let mut app = crate::explorer(server).await;
    if let Some((width, height)) = viewport {
        app.resize(size(px(width), px(height)));
    }
    assert!(app.enter_named("catalog-components"), "Open Components");
    assert!(app.enter_named("Input"), "Open Input");
    app
}

pub(crate) async fn open_quantity_correction(server: bool) -> HeadlessDesktop {
    let mut app = crate::explorer(server).await;
    assert!(app.enter_named("catalog-stories"), "Open Stories");
    assert!(
        app.enter_named("quantity-correction"),
        "Open quantity correction"
    );
    app
}

pub(crate) fn accessibility_tree(app: &HeadlessDesktop) -> String {
    app.current_accessibility_tree()
        .expect("Read the current accessibility frame")
}

pub(crate) fn accessibility_nodes(app: &HeadlessDesktop) -> Map<String, Value> {
    let mut tree: Value =
        serde_json::from_str(&accessibility_tree(app)).expect("Parse the accessibility frame");
    let Value::Object(nodes) = tree["nodes"].take() else {
        panic!("Read the accessibility nodes");
    };
    nodes
}
