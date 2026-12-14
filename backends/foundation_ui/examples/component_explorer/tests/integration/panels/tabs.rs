use foundation_core::valtron::valtron_test;
use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_wire::reference::RefStore;

use super::super::{named, tap};

#[valtron_test]
async fn tabs_select_one_named_page_and_ignore_duplicate_selection() {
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
    tap(&core, &mut store, "Tabs").await;
    assert_eq!(named(&store, "tabs-overview")["props"]["CHECKED"], "true");
    assert_eq!(named(&store, "tabs-details")["props"]["CHECKED"], "false");

    select(&core, &mut store, "tabs-details", "details").await;
    assert_eq!(
        named(&store, "tabs-selected")["text"],
        "Details is selected"
    );
    assert_eq!(
        named(&store, "tabs-selection-count")["text"],
        "Tab changes: 1"
    );

    select(&core, &mut store, "tabs-details", "details").await;
    assert_eq!(
        named(&store, "tabs-selection-count")["text"],
        "Tab changes: 1"
    );
}

async fn select(core: &NativeCore, store: &mut RefStore, name: &str, value: &str) {
    let control = named(store, name);
    let mut event = EventInput::receiving_view();
    event.node_id = u32::try_from(control["id"].as_u64().unwrap()).unwrap();
    event.event_name = "tap".into();
    event.value = value.into();
    let action = control["actions"]["TAP"].as_str().unwrap();
    let frame = core
        .trigger(action.into(), event)
        .await
        .unwrap()
        .expect("Receive the tab selection");
    assert!(store.receive(&frame));
}
