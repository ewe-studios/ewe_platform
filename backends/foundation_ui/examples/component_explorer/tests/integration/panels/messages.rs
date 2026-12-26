use foundation_core::valtron::valtron_test;
use serde_json::Value;

use super::{
    super::{named, tap},
    open,
};

// WHY: Message commands must update the named sample without replacing the conversation.
// WHAT: Exercise gallery actions, reaction, diff navigation, and streaming.
#[valtron_test]
async fn message_details_use_named_document_and_conversation_actions() {
    let (core, mut attachment) = open("Attachment").await;
    tap(
        &core,
        &mut attachment,
        "attachment-composer-image-failed-retry",
    )
    .await;
    assert_eq!(
        named(&attachment, "attachment-notification")["text"],
        "Retrying photo.png…"
    );
    tap(
        &core,
        &mut attachment,
        "attachment-composer-file-failed-retry-link",
    )
    .await;
    assert_eq!(
        named(&attachment, "attachment-notification")["text"],
        "Retrying Q3 statement.pdf…"
    );

    let (core, mut bubble) = open("Bubble").await;
    assert_eq!(named(&bubble, "bubble-toggle-details")["text"], "Show more");
    tap(&core, &mut bubble, "bubble-toggle-details").await;
    assert_eq!(named(&bubble, "bubble-toggle-details")["text"], "Show less");
    assert_eq!(
        named(&bubble, "bubble-menu-advice")["text"],
        "Update the menu focus token separately from its pointer hover state."
    );
    tap(&core, &mut bubble, "bubble-toggle-details").await;
    assert_eq!(named(&bubble, "bubble-toggle-details")["text"], "Show more");
    assert_eq!(
        named(&bubble, "bubble-review")["text"],
        "The accessibility review found two focus states that need more contrast."
    );

    let (core, mut diff) = open("Diff").await;
    tap(&core, &mut diff, "diff-next").await;
    assert_eq!(
        named(&diff, "diff-line-1")["props"]["UTILITY_CLASSES"],
        "diff-line diff-removed diff-current editor-diff-code"
    );
    tap(&core, &mut diff, "diff-unchanged").await;
    assert_eq!(named(&diff, "diff-next")["props"]["ENABLED"], "false");

    let (core, mut stream) = open("MessageScroller").await;
    tap(&core, &mut stream, "message-scroller-stream-start").await;
    assert_eq!(
        named(&stream, "ms-stream-reply-1-text")["text"],
        "Preparing response…"
    );
    tap(&core, &mut stream, "message-scroller-stream-step").await;
    assert_eq!(named(&stream, "ms-stream-reply-1-text")["text"], "The");
}

#[valtron_test]
async fn removed_draft_attachment_rejects_late_completion_and_resets() {
    let (core, mut attachment) = open("gallery-category").await;
    tap(&core, &mut attachment, "category-messages").await;
    tap(&core, &mut attachment, "gallery-attachment-file-retry").await;
    tap(&core, &mut attachment, "gallery-attachment-file-remove").await;
    tap(&core, &mut attachment, "gallery-attachment-complete-retry").await;
    let snapshot: Value = serde_json::from_str(&attachment.snapshot_json()).unwrap();
    assert!(!snapshot["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|node| node["props"]["ID"] == "gallery-attachment-file"));

    tap(&core, &mut attachment, "gallery-attachment-reset").await;
    assert!(named(&attachment, "gallery-attachment-file-retry")["actions"]["TAP"].is_string());
}
