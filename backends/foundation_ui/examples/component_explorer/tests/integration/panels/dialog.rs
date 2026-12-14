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

// WHY: The practice share flow must keep its saved state separate from its open form.
// WHAT: Cancel one access change, confirm the next, and keep the note in the local result.
#[valtron_test]
async fn share_sample_changes_access_only_after_confirmation() {
    let ctx = foundation_core::env::host();
    component_explorer::install(&ctx);
    let core = NativeCore::builder(
        NativePlatform::Desktop,
        ctx,
        component_explorer::registry::<false>().unwrap(),
    )
    .build();
    let mut store = RefStore::new();
    let full = core
        .trigger(
            "host:component_catalog".into(),
            EventInput::receiving_view(),
        )
        .await
        .unwrap()
        .unwrap();
    assert!(store.receive(&full));
    tap(&core, &mut store, "Dialog").await;

    tap(&core, &mut store, "dialog-share-open").await;
    assert_eq!(
        named(&store, "dialog-share-modal")["props"]["A11Y_LABEL"],
        "Share a file"
    );
    assert_eq!(
        named(&store, "dialog-share-file")["text"],
        "Project brief.pdf"
    );
    assert_eq!(
        named(&store, "dialog-share-recipient")["text"],
        "Morgan Lee"
    );
    assert_eq!(named(&store, "dialog-share-access")["text"], "Can view");
    tap(&core, &mut store, "dialog-share-access").await;
    tap(&core, &mut store, "dialog-share-edit").await;
    tap(&core, &mut store, "dialog-share-cancel").await;

    tap(&core, &mut store, "dialog-share-open").await;
    assert_eq!(named(&store, "dialog-share-access")["text"], "Can view");
    tap(&core, &mut store, "dialog-share-access").await;
    tap(&core, &mut store, "dialog-share-edit").await;
    let note = named(&store, "dialog-share-note");
    let mut input = EventInput::receiving_view();
    input.node_id = note["id"].as_u64().unwrap().try_into().unwrap();
    input.event_name = "submit".into();
    input.value = "Please review the sample.".into();
    let action = note["actions"]["SUBMIT"].as_str().unwrap();
    let reply = core.trigger(action.into(), input).await.unwrap().unwrap();
    assert!(store.receive(&reply));
    tap(&core, &mut store, "dialog-share-confirm").await;

    assert_eq!(
        named(&store, "dialog-share-confirmed")["text"],
        "Sample access: Can edit"
    );
    assert_eq!(
        named(&store, "dialog-share-saved-note")["text"],
        "Please review the sample."
    );
    tap(&core, &mut store, "dialog-share-open").await;
    assert_eq!(named(&store, "dialog-share-access")["text"], "Can edit");
}
