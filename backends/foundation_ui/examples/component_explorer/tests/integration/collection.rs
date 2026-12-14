use foundation_core::valtron::valtron_test;
use foundation_ui_native::{EventInput, NativeCore, NativePlatform};
use foundation_ui_wire::{read_frame, reference::RefStore, ErrorCode, WireLimits};
use serde_json::Value;

use super::{named, tap};

fn rows(view: &RefStore) -> usize {
    let snapshot: Value = serde_json::from_str(&view.snapshot_json()).unwrap();
    snapshot["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|node| {
            node["props"]["ID"]
                .as_str()
                .is_some_and(|name| name.starts_with("collection-row-"))
        })
        .count()
}

#[valtron_test]
async fn a_collection_keeps_row_identity_across_page_changes_and_insertion() {
    for platform in [
        NativePlatform::Desktop,
        NativePlatform::Ios,
        NativePlatform::Android,
    ] {
        let ctx = foundation_core::env::host();
        component_explorer::install(&ctx);
        let core = NativeCore::builder(
            platform,
            ctx,
            component_explorer::registry::<false>().unwrap(),
        )
        .build();
        let frame = core
            .trigger(
                "host:component_catalog".into(),
                EventInput::receiving_view(),
            )
            .await
            .unwrap()
            .unwrap();
        let mut view = RefStore::new();
        assert!(view.receive(&frame));
        tap(&core, &mut view, "collection-long").await;
        tap(&core, &mut view, "collection-row-50").await;
        assert_eq!(
            named(&view, "collection-selection")["text"],
            "Selected: Row 50"
        );
        let row = named(&view, "collection-row-50");
        let mut stale = EventInput::receiving_view();
        stale.node_id = u32::try_from(row["id"].as_u64().unwrap()).unwrap();
        stale.event_name = "tap".into();
        stale.value = "row-50".into();
        tap(&core, &mut view, "collection-first").await;
        assert_eq!(rows(&view), 10);
        assert_eq!(
            named(&view, "collection-selection")["text"],
            "Selected: Row 50"
        );
        tap(&core, &mut view, "collection-reveal").await;
        assert_eq!(
            named(&view, "collection-row-50")["props"]["CHECKED"],
            "true"
        );
        let reply = core
            .trigger("host:select_collection_row".into(), stale)
            .await
            .unwrap()
            .unwrap();
        let frame = read_frame(&reply, &WireLimits::default()).unwrap();
        let messages = frame.kind_as_frame_message().unwrap().messages().unwrap();
        assert_eq!(
            messages.get(0).control().unwrap().error().unwrap().code(),
            ErrorCode::InvalidInput
        );
        tap(&core, &mut view, "collection-move").await;
        assert_eq!(
            named(&view, "collection-row-51")["props"]["CHECKED"],
            "true"
        );
        tap(&core, &mut view, "show-catalog").await;
        tap(&core, &mut view, "collection-empty").await;
        assert_eq!(named(&view, "collection-empty-message")["text"], "No rows");
        assert_eq!(
            named(&view, "collection-selection")["text"],
            "No row selected"
        );
        assert_eq!(rows(&view), 0);
        tap(&core, &mut view, "show-catalog").await;
        tap(&core, &mut view, "collection-insert").await;
        tap(&core, &mut view, "collection-row-50").await;
        tap(&core, &mut view, "collection-first").await;
        tap(&core, &mut view, "collection-insert-row").await;
        assert_eq!(named(&view, "collection-inserted")["text"], "Inserted row");
        tap(&core, &mut view, "collection-reveal").await;
        assert_eq!(
            named(&view, "collection-row-50")["props"]["CHECKED"],
            "true"
        );
        tap(&core, &mut view, "collection-move").await;
        assert_eq!(
            named(&view, "collection-row-51")["props"]["CHECKED"],
            "true"
        );
    }
}
