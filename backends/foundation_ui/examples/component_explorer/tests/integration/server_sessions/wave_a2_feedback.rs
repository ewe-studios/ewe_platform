//! Verify stateless signed server sessions independently for Sheet, Shimmer, Skeleton, and Spinner.

use super::{named, signed_action, signed_field_input, Panel};
use foundation_core::valtron::valtron_test;
use serde_json::Value;

fn has_node(view: &foundation_ui_wire::reference::RefStore, name: &str) -> bool {
    let snapshot: Value = serde_json::from_str(&view.snapshot_json()).unwrap();
    snapshot["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|node| node["props"]["ID"] == name)
}

#[valtron_test]
async fn signed_sheet_keeps_sessions_independent_and_preserves_food_selection() {
    let mut first = Panel::open("Sheet").await;
    let second = Panel::open("Sheet").await;

    first.tap("sheet-options").await;
    assert!(has_node(&first.view, "sheet-option-overlay-check"));
    assert!(has_node(&first.view, "sheet-option-overlay-closable-check"));

    first.tap("sheet-open-right").await;
    assert!(has_node(&first.view, "sheet-panel"));
    assert!(!has_node(&second.view, "sheet-panel"));

    let mut search = signed_field_input(&first.frame, &first.view, "sheet-food-search");
    search.event_name = "change".into();
    search.value = "Sushi".into();
    first.frame = first
        .server
        .dispatch_request(
            &first.connection,
            signed_action("server:explorer_sheet_action", search),
        )
        .await;
    assert!(first.view.receive(&first.frame));
    assert!(has_node(&first.view, "sheet-food-row-43"));
    assert!(!has_node(&first.view, "sheet-food-row-0"));

    first.tap("sheet-food-row-43").await;
    assert_eq!(
        named(&first.view, "sheet-selected-food")["text"],
        "Sushi (Japan)"
    );

    first.tap("sheet-open-confirm-dialog").await;
    assert_eq!(
        named(&first.view, "sheet-confirm-message")["text"],
        "Confirm dialog opened from sheet."
    );
    first.tap("sheet-confirm-ok").await;
    assert_eq!(
        named(&first.view, "sheet-notice-1")["text"],
        "You have pressed ok."
    );

    first.tap("sheet-cancel").await;
    assert!(!has_node(&first.view, "sheet-panel"));
    assert!(!has_node(&second.view, "sheet-selection-report"));
}

#[valtron_test]
async fn signed_shimmer_replays_one_shot_sweep_without_affecting_sibling_session() {
    let mut first = Panel::open("Shimmer").await;
    let second = Panel::open("Shimmer").await;

    assert!(
        named(&first.view, "shimmer-play-once-label")["props"]["UTILITY_CLASSES"]
            .as_str()
            .unwrap()
            .contains("shimmer-static")
    );
    first.tap("shimmer-replay").await;
    let label = named(&first.view, "shimmer-play-once-label");
    let classes = label["props"]["UTILITY_CLASSES"].as_str().unwrap();
    assert!(classes.contains("shimmer-running"));
    assert!(classes.contains("shimmer-gen-1"));

    assert!(
        named(&second.view, "shimmer-play-once-label")["props"]["UTILITY_CLASSES"]
            .as_str()
            .unwrap()
            .contains("shimmer-static")
    );
}

#[valtron_test]
async fn signed_skeleton_renders_text_and_card_loading_shapes() {
    let panel = Panel::open("Skeleton").await;
    for id in [
        "skeleton-avatar",
        "skeleton-text-first",
        "skeleton-text-second",
        "skeleton-media",
        "skeleton-card-first",
        "skeleton-card-second",
    ] {
        assert!(has_node(&panel.view, id), "Expect {id} in Skeleton view");
    }
    assert!(
        named(&panel.view, "skeleton-media")["props"]["UTILITY_CLASSES"]
            .as_str()
            .unwrap()
            .contains("kit-skeleton-media")
    );
    assert_eq!(
        named(&panel.view, "skeleton-media")["props"]["HEIGHT"],
        "180pt"
    );
    assert_eq!(
        named(&panel.view, "skeleton-card-second")["props"]["WIDTH"],
        "200pt"
    );
    assert_eq!(
        named(&panel.view, "skeleton-card-second")["props"]["HEIGHT"],
        "16pt"
    );
}

#[valtron_test]
async fn signed_spinner_updates_size_independently_across_sessions() {
    let mut first = Panel::open("Spinner").await;
    let second = Panel::open("Spinner").await;

    assert_eq!(named(&first.view, "spinner-size")["text"], "Size: Medium");
    assert_eq!(
        named(&first.view, "spinner-default-0")["props"]["WIDTH"],
        "16pt"
    );

    first.tap("spinner-size").await;
    first.tap("spinner-size-large").await;

    assert_eq!(named(&first.view, "spinner-size")["text"], "Size: Large");
    assert_eq!(
        named(&first.view, "spinner-default-0")["props"]["WIDTH"],
        "24pt"
    );
    assert_eq!(
        named(&first.view, "spinner-custom-0")["props"]["WIDTH"],
        "64pt"
    );

    assert_eq!(named(&second.view, "spinner-size")["text"], "Size: Medium");
    assert_eq!(
        named(&second.view, "spinner-default-0")["props"]["WIDTH"],
        "16pt"
    );
}
