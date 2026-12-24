use foundation_core::valtron::valtron_test;
use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_wire::reference::RefStore;

use super::super::{named, tap};

#[valtron_test]
async fn button_preview_rejects_another_save_until_finish() {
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

    let save = "gallery-button-save";
    let finish = "gallery-button-finish";
    let cancel = "gallery-button-cancel";
    assert_eq!(named(&store, save)["text"], "Save changes");
    assert_eq!(named(&store, finish)["props"]["ENABLED"], "false");
    assert!(named(&store, finish)["actions"]["TAP"].is_null());
    assert_eq!(named(&store, cancel)["props"]["CHECKED"], "false");

    tap(&core, &mut store, save).await;
    assert_eq!(named(&store, save)["text"], "Saving changes");
    assert_eq!(named(&store, save)["props"]["ENABLED"], "false");
    assert!(named(&store, save)["actions"]["TAP"].is_null());
    assert_eq!(named(&store, finish)["text"], "Finish save");
    assert_eq!(named(&store, finish)["props"]["ENABLED"], "true");

    tap(&core, &mut store, finish).await;
    assert_eq!(named(&store, save)["text"], "Save changes");
    assert_eq!(named(&store, save)["props"]["ENABLED"], "true");
    assert!(named(&store, finish)["actions"]["TAP"].is_null());
    tap(&core, &mut store, cancel).await;
    assert_eq!(named(&store, cancel)["props"]["CHECKED"], "true");
}
