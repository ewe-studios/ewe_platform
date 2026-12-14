use foundation_core::valtron::valtron_test;
use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_wire::reference::RefStore;

use super::super::{named, tap};

#[valtron_test]
async fn switch_updates_are_boolean_idempotent_and_disabled_switches_do_not_change() {
    let ctx = foundation_core::env::host();
    component_explorer::install(&ctx);
    let registry = component_explorer::registry::<false>().unwrap();
    let core = NativeCore::builder(NativePlatform::Desktop, ctx, registry).build();
    let mut store = RefStore::new();
    let full = core
        .trigger(
            "host:component_catalog".into(),
            EventInput::receiving_view(),
        )
        .await
        .unwrap()
        .expect("Receive the catalog");
    assert!(store.receive(&full));

    tap(&core, &mut store, "catalog-components").await;
    tap(&core, &mut store, "Switch").await;
    let enabled = named(&store, "switch-enabled");
    assert_eq!(enabled["props"]["CHECKED"], "false");
    assert_eq!(enabled["props"]["A11Y_LABEL"], "Product updates");
    let snapshot: serde_json::Value = serde_json::from_str(&store.snapshot_json()).unwrap();
    let nodes = snapshot["nodes"].as_array().unwrap();
    let sample = named(&store, "switch-sample");
    assert!(!has_visible_text(nodes, &sample, "Product updates"));

    assert_eq!(named(&store, "switch-locked")["props"]["ENABLED"], "false");
    assert!(named(&store, "switch-locked")["actions"]["CHANGE"].is_null());
    assert_eq!(
        named(&store, "switch-long-label")["props"]["A11Y_LABEL"],
        "Send a weekly summary when a product update is ready for review"
    );
    assert!(named(&store, "switch-long-label")["actions"]["CHANGE"].is_null());

    change(&core, &mut store, true).await;
    assert_eq!(named(&store, "switch-enabled")["props"]["CHECKED"], "true");
    assert_eq!(
        named(&store, "switch-status")["text"],
        "Product updates are on"
    );
    assert_eq!(
        named(&store, "switch-activation-count")["text"],
        "Accepted changes: 1"
    );

    change(&core, &mut store, true).await;
    assert_eq!(
        named(&store, "switch-activation-count")["text"],
        "Accepted changes: 1"
    );
}

fn has_visible_text(nodes: &[serde_json::Value], node: &serde_json::Value, text: &str) -> bool {
    node["text"] == text
        || node["children"].as_array().unwrap().iter().any(|id| {
            let child = nodes.iter().find(|child| &child["id"] == id).unwrap();
            has_visible_text(nodes, child, text)
        })
}

async fn change(core: &NativeCore, store: &mut RefStore, checked: bool) {
    let control = named(store, "switch-enabled");
    let mut event = EventInput::receiving_view();
    event.node_id = u32::try_from(control["id"].as_u64().unwrap()).unwrap();
    event.event_name = "change".into();
    event.value = checked.to_string();
    event.checked = checked;
    let action = control["actions"]["CHANGE"].as_str().unwrap();
    let frame = core
        .trigger(action.into(), event)
        .await
        .unwrap()
        .expect("Receive the switch update");
    assert!(store.receive(&frame));
}
