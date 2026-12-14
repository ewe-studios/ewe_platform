use foundation_core::valtron::valtron_test;
use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_wire::reference::RefStore;

use super::super::{named, tap};

#[valtron_test]
async fn text_input_submits_and_renders_the_committed_draft() {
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
    tap(&core, &mut store, "Input").await;
    assert_eq!(named(&store, "input-draft")["kind"], "TEXT_INPUT");

    let field = named(&store, "input-draft");
    let mut event = EventInput::receiving_view();
    event.node_id = u32::try_from(field["id"].as_u64().unwrap()).unwrap();
    event.event_name = "submit".into();
    event.value = "Keep this note".into();
    let action = field["actions"]["SUBMIT"].as_str().unwrap();
    let frame = core
        .trigger(action.into(), event)
        .await
        .unwrap()
        .expect("Receive the submitted draft");
    assert!(store.receive(&frame));

    assert_eq!(
        named(&store, "input-draft")["props"]["VALUE"],
        "Keep this note"
    );
    assert_eq!(
        named(&store, "input-status")["text"],
        "Last submitted text: Keep this note"
    );
    assert_eq!(
        named(&store, "input-submission-count")["text"],
        "Submissions: 1"
    );
}
