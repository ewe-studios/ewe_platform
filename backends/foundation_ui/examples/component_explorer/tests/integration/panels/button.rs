use foundation_core::valtron::valtron_test;
use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_wire::reference::RefStore;

use super::super::{named, tap};

#[valtron_test]
async fn button_activation_tracks_loading_and_rejects_locked_controls() {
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
    tap(&core, &mut store, "Button").await;
    assert_eq!(named(&store, "button-save")["kind"], "BUTTON");
    assert_eq!(named(&store, "button-locked")["props"]["ENABLED"], "false");
    assert!(named(&store, "button-locked")["actions"]["TAP"].is_null());
    assert_eq!(named(&store, "button-cancel")["props"]["CHECKED"], "false");

    tap(&core, &mut store, "button-save").await;
    assert_eq!(named(&store, "button-save")["props"]["ENABLED"], "false");
    assert_eq!(
        named(&store, "button-status")["text"],
        "Save in progress. Activate Finish save to complete."
    );
    assert_eq!(
        named(&store, "button-activation-count")["text"],
        "Accepted activations: 1"
    );

    tap(&core, &mut store, "button-finish").await;
    assert_eq!(named(&store, "button-save")["props"]["ENABLED"], "true");
    assert_eq!(
        named(&store, "button-activation-count")["text"],
        "Accepted activations: 2"
    );

    tap(&core, &mut store, "button-cancel").await;
    assert_eq!(named(&store, "button-cancel")["props"]["CHECKED"], "true");
    assert_eq!(
        named(&store, "button-selected-status")["text"],
        "Cancel is selected"
    );
}
