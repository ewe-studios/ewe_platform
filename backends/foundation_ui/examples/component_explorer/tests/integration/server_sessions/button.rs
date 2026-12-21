//! Exercise the gallery controls through a signed desktop session.
use super::{named, Panel};
use foundation_core::valtron::valtron_test;

#[valtron_test]
async fn signed_button_keeps_the_chosen_size_when_loading_changes() {
    let mut panel = Panel::open("Button").await;
    assert_eq!(named(&panel.view, "story-size")["text"], "Size: Medium");
    panel.tap("story-size").await;
    panel.tap("button-size-large").await;
    for loading in [true, false] {
        panel.tap("button-options").await;
        panel.tap("button-option-loading").await;
        assert_eq!(named(&panel.view, "story-size")["text"], "Size: Large");
        let snapshot: serde_json::Value =
            serde_json::from_str(&panel.view.snapshot_json()).unwrap();
        let nodes = snapshot["nodes"].as_array().unwrap();
        let gallery = named(&panel.view, "button-demo-gallery");
        let has = |id| contains(nodes, &gallery, id);
        assert!(!has("gallery-button-save"));
        assert!(!has("gallery-button-finish"));
        assert_eq!(has("icon-button-secondary-busy"), loading);
        assert_eq!(has("icon-button-secondary-glyph"), !loading);
        assert_eq!(named(&panel.view, "panel-title")["text"], "Button");
    }
}

fn contains(nodes: &[serde_json::Value], node: &serde_json::Value, name: &str) -> bool {
    node["props"]["ID"] == name
        || node["children"].as_array().unwrap().iter().any(|id| {
            let child = nodes.iter().find(|n| &n["id"] == id).unwrap();
            contains(nodes, child, name)
        })
}
