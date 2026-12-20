//! Keep the composer order after each signed gallery action.
use super::{named, Panel, RefStore};
use foundation_core::valtron::valtron_test;
use serde_json::Value;

fn check_composer(view: &RefStore) {
    let cards = [
        "attachment-composer-image",
        "attachment-composer-image-uploading",
        "attachment-composer-image-failed",
        "attachment-composer-image-rejected",
        "attachment-composer-file",
        "attachment-composer-file-uploading",
        "attachment-composer-file-failed",
        "attachment-composer-file-rejected",
    ];
    let snapshot: Value = serde_json::from_str(&view.snapshot_json()).expect("Read gallery");
    let visible = snapshot["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|node| node["props"]["ID"].as_str())
        .filter(|id| cards.contains(id))
        .collect::<Vec<_>>();
    assert_eq!(visible, cards);
}

#[valtron_test]
async fn signed_attachment_actions_keep_the_gallery_in_order() {
    let mut panel = Panel::open("Attachment").await;
    check_composer(&panel.view);
    for (target, message) in [
        (
            "attachment-composer-image-failed-retry",
            "Retrying photo.png…",
        ),
        (
            "attachment-composer-file-failed-retry-link",
            "Retrying Q3 statement.pdf…",
        ),
        ("attachment-preview-card", "Opening sdk-preview.svg…"),
        ("attachment-preview-card-open", "Opened sdk-preview.svg"),
    ] {
        panel.tap(target).await;
        assert_eq!(
            named(&panel.view, "attachment-notification")["text"],
            message,
            "{target}"
        );
        check_composer(&panel.view);
    }
}
