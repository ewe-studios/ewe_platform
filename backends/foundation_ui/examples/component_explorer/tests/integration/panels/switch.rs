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
    assert_eq!(enabled["props"]["CHECKED"], "true");
    assert_eq!(enabled["props"]["A11Y_LABEL"], "Product updates");
    assert_eq!(enabled["text"], serde_json::Value::Null);

    assert_eq!(named(&store, "switch-locked")["props"]["ENABLED"], "false");
    assert!(named(&store, "switch-locked")["actions"]["CHANGE"].is_null());
    assert_eq!(
        named(&store, "switch-download")["props"]["A11Y_LABEL"],
        "Automatically download new episodes"
    );
    assert!(named(&store, "switch-download")["actions"]["CHANGE"].is_null());

    change(&core, &mut store, false).await;
    assert_eq!(named(&store, "switch-enabled")["props"]["CHECKED"], "false");
    assert_eq!(
        named(&store, "switch-status")["text"],
        "Product updates are off"
    );
    assert_eq!(
        named(&store, "switch-activation-count")["text"],
        "Accepted changes: 1"
    );

    change(&core, &mut store, false).await;
    assert_eq!(
        named(&store, "switch-activation-count")["text"],
        "Accepted changes: 1"
    );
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
