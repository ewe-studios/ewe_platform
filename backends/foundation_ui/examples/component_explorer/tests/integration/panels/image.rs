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
    let preview = named(&store, "gallery-image-sample");
    assert_eq!(preview["kind"], "IMAGE");
    assert_eq!(preview["props"]["SOURCE"], "/explorer-media/sdk.svg");
    assert_eq!(preview["props"]["A11Y_LABEL"], "Python and Rust artwork");

    tap(&core, &mut store, "Image").await;

    assert_eq!(named(&store, "image-svg-title")["text"], "Remote SVG");
    assert_eq!(
        named(&store, "image-svg-help")["text"],
        "Loads and renders an SVG from a remote URL."
    );
    let image = named(&store, "image-svg");
    assert_eq!(image["kind"], "IMAGE");
    assert_eq!(image["props"]["SOURCE"], "/explorer-media/sdk.svg");
    assert_eq!(image["props"]["A11Y_LABEL"], "Python and Rust artwork");
}
