//! Verify the shared explorer switch through the native frame and action contract.

use std::sync::Arc;

use foundation_core::valtron::valtron_test;
use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_wire::{read_frame, reference::RefStore, ErrorCode, WireLimits};

use super::{named, tap};

const PRODUCT: &str = "product-updates-switch";
const COUNT: &str = "accepted-setting-changes";
const PLATFORMS: [NativePlatform; 3] = [
    NativePlatform::Desktop,
    NativePlatform::Ios,
    NativePlatform::Android,
];

async fn catalog(platform: NativePlatform) -> (Arc<NativeCore>, RefStore) {
    let ctx = foundation_core::env::host();
    component_explorer::install(&ctx);
    let actions = component_explorer::registry::<false>().unwrap();
    let core = NativeCore::builder(platform, ctx, actions).build();
    let reply = core
        .trigger(
            "host:component_catalog".into(),
            EventInput::receiving_view(),
        )
        .await
        .unwrap()
        .unwrap();
    let mut store = RefStore::new();
    assert!(store.receive(&reply));
    (core, store)
}

fn request(store: &RefStore, value: &str) -> EventInput {
    let control = named(store, PRODUCT);
    let mut event = EventInput::receiving_view();
    event.node_id = u32::try_from(control["id"].as_u64().unwrap()).unwrap();
    event.event_name = "change".into();
    event.value = value.into();
    event.checked = value == "true";
    event
}

async fn change(core: &NativeCore, event: EventInput) -> Vec<u8> {
    core.trigger("host:product_updates".into(), event)
        .await
        .unwrap()
        .unwrap()
}

fn assert_setting(store: &RefStore, checked: bool, enabled: bool, count: usize) {
    let node = named(store, PRODUCT);
    assert_eq!(node["kind"], "TOGGLE");
    assert_eq!(node["props"]["A11Y_LABEL"], "Product updates");
    assert_eq!(node["props"]["CHECKED"], checked.to_string());
    assert_eq!(node["props"]["ENABLED"], enabled.to_string());
    assert_eq!(
        node["actions"]["CHANGE"].as_str(),
        enabled.then_some("host:product_updates")
    );
    assert_eq!(
        named(store, COUNT)["text"],
        format!("Accepted changes: {count}")
    );
}

fn assert_invalid_action(reply: &[u8]) {
    let frame = read_frame(reply, &WireLimits::default()).unwrap();
    let messages = frame.kind_as_frame_message().unwrap().messages().unwrap();
    assert_eq!(
        messages.get(0).control().unwrap().error().unwrap().code(),
        ErrorCode::InvalidInput
    );
}

#[valtron_test]
async fn switch_commits_once_and_retains_its_identity_until_reset() {
    for platform in PLATFORMS {
        let (core, mut store) = catalog(platform).await;
        tap(&core, &mut store, "product-updates").await;
        assert_setting(&store, false, true, 0);
        let locked = named(&store, "locked-preference");
        let original = named(&store, PRODUCT);
        assert_ne!(original["id"], locked["id"]);
        assert_eq!(locked["props"]["CHECKED"], "true");
        assert_eq!(locked["props"]["ENABLED"], "false");
        assert!(locked["actions"]["CHANGE"].is_null());
        let invalid = change(&core, request(&store, "maybe")).await;
        assert_invalid_action(&invalid);
        let accepted = request(&store, "true");
        assert!(store.receive(&change(&core, accepted.clone()).await));
        assert_setting(&store, true, true, 1);
        assert!(store.receive(&change(&core, accepted).await));
        assert_setting(&store, true, true, 1);
        assert_eq!(named(&store, PRODUCT)["id"], original["id"]);
        assert_eq!(named(&store, "locked-preference"), locked);
        tap(&core, &mut store, "reset-settings").await;
        assert_setting(&store, false, true, 0);
        assert_eq!(named(&store, PRODUCT)["id"], original["id"]);
    }
}

#[valtron_test]
async fn locked_settings_remain_unchanged_on_and_off() {
    for platform in PLATFORMS {
        let (core, mut store) = catalog(platform).await;
        for (case, checked) in [("locked-updates-off", false), ("locked-updates-on", true)] {
            tap(&core, &mut store, case).await;
            assert_setting(&store, checked, false, 0);
            let attempted = change(
                &core,
                request(&store, if checked { "false" } else { "true" }),
            )
            .await;
            assert!(store.receive(&attempted));
            assert_setting(&store, checked, false, 0);
            tap(&core, &mut store, "reset-settings").await;
            assert_setting(&store, checked, false, 0);
            tap(&core, &mut store, "show-catalog").await;
        }
    }
}

#[valtron_test]
async fn a_change_from_a_closed_case_does_not_reach_the_reopened_switch() {
    let (core, mut store) = catalog(NativePlatform::Desktop).await;
    tap(&core, &mut store, "product-updates").await;
    let old = request(&store, "true");
    tap(&core, &mut store, "show-catalog").await;
    assert_invalid_action(&change(&core, old.clone()).await);
    tap(&core, &mut store, "product-updates").await;
    assert_ne!(request(&store, "true").node_id, old.node_id);
    assert_invalid_action(&change(&core, old).await);
    assert_setting(&store, false, true, 0);
}
