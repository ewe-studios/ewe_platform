use foundation_core::valtron::valtron_test;
use serde_json::Value;

use super::{
    super::{named, tap},
    open,
};

// WHY: Message commands must update the named sample without replacing the conversation.
// WHAT: Exercise retry and remove, reaction, diff navigation, and streaming.
#[valtron_test]
async fn message_details_use_named_document_and_conversation_actions() {
    let (core, mut attachment) = open("Attachment").await;
    tap(&core, &mut attachment, "attachment-file-retry").await;
    tap(&core, &mut attachment, "attachment-file-remove").await;
    tap(&core, &mut attachment, "attachment-complete-retry").await;
    let snapshot: Value = serde_json::from_str(&attachment.snapshot_json()).unwrap();
    assert!(!snapshot["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|node| node["props"]["ID"] == "attachment-file"));

    let (core, mut bubble) = open("Bubble").await;
    tap(&core, &mut bubble, "bubble-react").await;
    assert_eq!(named(&bubble, "bubble-react")["props"]["CHECKED"], "true");

    let (core, mut diff) = open("Diff").await;
    tap(&core, &mut diff, "diff-next").await;
    assert_eq!(
        named(&diff, "diff-line-1")["props"]["UTILITY_CLASSES"],
        "diff-line diff-removed diff-current"
    );
    tap(&core, &mut diff, "diff-unchanged").await;
    assert_eq!(named(&diff, "diff-next")["props"]["ENABLED"], "false");

    let (core, mut stream) = open("MessageScroller").await;
    tap(&core, &mut stream, "message-scroller-start").await;
    tap(&core, &mut stream, "message-scroller-continue").await;
    assert_eq!(
        named(&stream, "message-scroller-reply")["text"],
        "The sample response is ready."
    );
}
