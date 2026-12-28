//! Verify stateless signed server sessions independently for Message, `MessageScroller`, `HoverCard`, and Notification.

use super::{error_code, named, named_action_at, signed_action, signed_field_input, Panel};
use foundation_core::valtron::valtron_test;
use foundation_ui_wire::ErrorCode;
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
async fn signed_message_renders_kit_gallery_and_isolates_navigation() {
    let mut first = Panel::open("Message").await;
    let second = Panel::open("Message").await;
    assert_eq!(named(&first.view, "panel-title")["text"], "Message");
    assert_eq!(
        named(&first.view, "msg-align-alice-sender")["text"],
        "Alice"
    );
    assert_eq!(
        named(&first.view, "msg-att-file-title")["text"],
        "sales-dashboard.pdf"
    );
    assert_eq!(named(&first.view, "msg-action-retry")["text"], "Retry");
    assert!(!has_node(&first.view, "message-sample-draft"));

    let catalog = named_action_at(&first.server, &first.connection, &first.view, "panel-back").await;
    assert!(first.view.receive(&catalog));
    assert!(has_node(&first.view, "Message"));
    assert_eq!(named(&second.view, "panel-title")["text"], "Message");
}

#[valtron_test]
async fn signed_message_scroller_keeps_sessions_independent_and_rejects_tampered_state() {
    let mut first = Panel::open("MessageScroller").await;
    let second = Panel::open("MessageScroller").await;

    first.tap("message-scroller-conv-append").await;
    assert_eq!(
        named(&first.view, "ms-conv-msg-9-bubble-text")["text"],
        "New message 9"
    );
    assert!(!has_node(&second.view, "ms-conv-msg-9-bubble-text"));

    let mut draft = signed_field_input(&first.frame, &first.view, "ms-conv-input");
    let submit_action = named(&first.view, "ms-conv-input")["actions"]["SUBMIT"]
        .as_str()
        .unwrap()
        .to_owned();

    let mut tampered = draft.clone();
    tampered.event_name = "submit".into();
    tampered.value = "Signed item".into();
    tampered.state[0] ^= 0xff;
    let rejected = first
        .server
        .dispatch_request(
            &first.connection,
            signed_action(&submit_action, tampered),
        )
        .await;
    assert_eq!(error_code(&rejected), ErrorCode::StateRejected);

    draft.event_name = "submit".into();
    draft.value = "Signed draft".into();
    first.frame = first
        .server
        .dispatch_request(&first.connection, signed_action(&submit_action, draft))
        .await;
    assert!(first.view.receive(&first.frame));
    assert_eq!(
        named(&first.view, "ms-conv-msg-10-bubble-text")["text"],
        "Signed draft"
    );
    assert!(!has_node(&second.view, "ms-conv-msg-10-bubble-text"));

    first.tap("message-scroller-empty-toggle").await;
    assert_eq!(
        named(&first.view, "message-scroller-empty-toggle")["text"],
        "Clear conversation"
    );
    assert_eq!(
        named(&second.view, "message-scroller-empty-toggle")["text"],
        "Add first message"
    );

    first.tap("message-scroller-custom-reveal").await;
    assert_eq!(named(&first.view, "ms-custom-status")["text"], "Visible");
    assert_eq!(named(&second.view, "ms-custom-status")["text"], "Hidden");
}

#[valtron_test]
async fn signed_hover_card_mounts_all_sections_and_link_target() {
    let mut panel = Panel::open("HoverCard").await;
    assert_eq!(named(&panel.view, "panel-title")["text"], "HoverCard");
    for id in [
        "hc-default-trigger",
        "hc-rich-trigger",
        "hc-long-trigger",
        "hc-fast-trigger",
        "hc-slow-trigger",
        "hc-pos-top-left",
        "hc-pos-bottom-right",
    ] {
        assert!(has_node(&panel.view, id), "Missing {id}");
    }
    let api_link = named(&panel.view, "hover-card-api-link");
    assert_eq!(api_link["props"]["VALUE"], "HoverCard/api-link");
    assert!(api_link["props"]["UTILITY_CLASSES"]
        .as_str()
        .unwrap()
        .contains("external-link"));

    let back = named_action_at(&panel.server, &panel.connection, &panel.view, "panel-back").await;
    assert!(panel.view.receive(&back));
    assert!(has_node(&panel.view, "HoverCard"));
}

#[valtron_test]
async fn signed_notification_isolates_stacks_and_rejects_invalid_tokens() {
    let mut first = Panel::open("Notification").await;
    let second = Panel::open("Notification").await;

    first.tap("notif-keyed-a").await;
    first.tap("notif-keyed-b").await;
    assert_eq!(
        named(&first.view, "notif-key-a-message")["text"],
        "This is A unique notification."
    );
    assert_eq!(
        named(&first.view, "notif-key-b-message")["text"],
        "This is B unique notification."
    );
    assert!(!has_node(&second.view, "notif-key-a-message"));

    let mut wrong_node = signed_field_input(&first.frame, &first.view, "notif-unique");
    let unique_action = named(&first.view, "notif-unique")["actions"]["TAP"]
        .as_str()
        .unwrap()
        .to_owned();
    wrong_node.event_name = "tap".into();
    wrong_node.value = "unique".into();
    wrong_node.node_id = u32::try_from(named(&second.view, "notif-unique")["id"].as_u64().unwrap()).unwrap();
    let invalid = first
        .server
        .dispatch_request(&first.connection, signed_action(&unique_action, wrong_node))
        .await;
    assert_eq!(error_code(&invalid), ErrorCode::InvalidInput);

    let mut altered = signed_field_input(&first.frame, &first.view, "notif-unique");
    altered.event_name = "tap".into();
    altered.value = "unique".into();
    altered.state[0] ^= 0xff;
    let rejected = first
        .server
        .dispatch_request(&first.connection, signed_action(&unique_action, altered))
        .await;
    assert_eq!(error_code(&rejected), ErrorCode::StateRejected);

    first.tap("notif-max-btn").await;
    first.tap("notif-menu-max-1").await;
    assert_eq!(named(&first.view, "notif-max-btn")["text"], "Max items: 1");
    assert!(!has_node(&first.view, "notif-key-a"));
    assert!(has_node(&first.view, "notif-key-b"));

    first.tap("notif-lifecycle").await;
    assert!(has_node(&first.view, "notif-lifecycle-card"));
    first.tap("notif-manual-show").await;
    first.tap("notif-manual-dismiss-all").await;
    assert!(has_node(&first.view, "notif-lifecycle-card"));
    assert!(!has_node(&first.view, "notif-custom-intro"));
}
