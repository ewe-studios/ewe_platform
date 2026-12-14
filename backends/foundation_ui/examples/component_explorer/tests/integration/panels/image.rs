use foundation_core::valtron::valtron_test;
use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_wire::reference::RefStore;

use super::super::{named, tap};

#[valtron_test]
async fn picture_exposes_its_source_and_text_alternative() {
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
    tap(&core, &mut store, "Image").await;

    let image = named(&store, "image-sample");
    assert_eq!(image["kind"], "IMAGE");
    assert_eq!(image["props"]["SOURCE"], "/explorer-media/visits.png");
    assert_eq!(
        image["props"]["A11Y_LABEL"],
        "Visits by day. Monday 4, Tuesday 7, Wednesday 5."
    );
    assert_eq!(
        named(&store, "image-description")["text"],
        image["props"]["A11Y_LABEL"]
    );
}
