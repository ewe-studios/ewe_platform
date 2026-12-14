use foundation_core::valtron::valtron_test;
use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_wire::reference::RefStore;
use serde_json::Value;

use super::super::{named, tap};

#[valtron_test]
async fn dialog_opens_and_closes_through_named_controls() {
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
    tap(&core, &mut store, "Dialog").await;

    let draft = named(&store, "dialog-draft");
    let mut event = EventInput::receiving_view();
    event.node_id = u32::try_from(draft["id"].as_u64().unwrap()).unwrap();
    event.event_name = "submit".into();
    event.value = "Keep this draft".into();
    let action = draft["actions"]["SUBMIT"].as_str().unwrap();
    let frame = core
        .trigger(action.into(), event)
        .await
        .unwrap()
        .expect("Receive the submitted draft");
    assert!(store.receive(&frame));
    tap(&core, &mut store, "dialog-open").await;
    assert_eq!(named(&store, "dialog-modal")["kind"], "MODAL");
    assert_eq!(
        named(&store, "dialog-modal")["props"]["A11Y_LABEL"],
        "Example dialog"
    );
    assert_eq!(named(&store, "dialog-form-input")["kind"], "TEXT_INPUT");

    let reply = named(&store, "dialog-form-input");
    let mut event = EventInput::receiving_view();
    event.node_id = u32::try_from(reply["id"].as_u64().unwrap()).unwrap();
    event.event_name = "submit".into();
    event.value = "A reply".into();
    let action = reply["actions"]["SUBMIT"].as_str().unwrap();
    let frame = core
        .trigger(action.into(), event)
        .await
        .unwrap()
        .expect("Receive the dialog form value");
    assert!(store.receive(&frame));
    assert_eq!(
        named(&store, "dialog-form-input")["props"]["VALUE"],
        "A reply"
    );

    tap(&core, &mut store, "dialog-close").await;
    assert_eq!(
        named(&store, "dialog-draft")["props"]["VALUE"],
        "Keep this draft"
    );
    assert_eq!(
        named(&store, "dialog-draft-status")["text"],
        "Draft: Keep this draft"
    );
    let snapshot: Value = serde_json::from_str(&store.snapshot_json()).unwrap();
    assert!(!snapshot["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|node| node["props"]["ID"] == "dialog-modal"));
}
