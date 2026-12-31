//! Verify stateless signed server sessions independently for Textarea, `InputGroup`, `OtpInput`, and Form.

use std::collections::BTreeMap;

use super::{named, signed_action, Panel};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::EventInput;
use foundation_ui_wire::{read_frame, WireLimits};
use serde_json::Value;

struct Session {
    panel: Panel,
    frames: Vec<Vec<u8>>,
}

impl Session {
    async fn open(name: &str) -> Self {
        let panel = Panel::open(name).await;
        let frames = vec![panel.frame.clone()];
        Self { panel, frames }
    }

    fn signed_input(&self, id: &str) -> EventInput {
        let control = named(&self.panel.view, id);
        let target_id = u32::try_from(control["id"].as_u64().unwrap()).unwrap();
        let snapshot: Value = serde_json::from_str(&self.panel.view.snapshot_json()).unwrap();
        let mut parent_of = BTreeMap::new();
        for node in snapshot["nodes"].as_array().unwrap() {
            let pid = u32::try_from(node["id"].as_u64().unwrap()).unwrap();
            if let Some(children) = node["children"].as_array() {
                for child in children {
                    if let Some(cid) = child.as_u64().and_then(|v| u32::try_from(v).ok()) {
                        parent_of.insert(cid, pid);
                    }
                }
            }
        }
        let mut candidates = vec![target_id];
        let mut current = target_id;
        while let Some(&parent) = parent_of.get(&current) {
            candidates.push(parent);
            current = parent;
        }
        for frame_bytes in self.frames.iter().rev() {
            let frame = read_frame(frame_bytes, &WireLimits::default()).unwrap();
            let messages = frame.kind_as_frame_message().unwrap().messages().unwrap();
            for &candidate in &candidates {
                if let Some(state) = messages
                    .iter()
                    .filter_map(|message| message.operation()?.ui_as_place()?.operations())
                    .flat_map(|operations| operations.iter())
                    .filter_map(|operation| operation.ui_as_attach_state())
                    .find(|state| state.root_node() == candidate)
                {
                    let mut event = EventInput::receiving_view();
                    event.node_id = target_id;
                    event.state = state.state().unwrap().bytes().to_vec();
                    return event;
                }
            }
        }
        panic!("Attach the signed document to {id} or an ancestor");
    }

    async fn tap(&mut self, id: &str) {
        let value = named(&self.panel.view, id)["props"]["VALUE"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        self.send(id, "tap", &value).await;
    }

    async fn send(&mut self, id: &str, event_name: &str, value: &str) {
        let control = named(&self.panel.view, id);
        let reference = if event_name == "submit" {
            control["actions"]["SUBMIT"]
                .as_str()
                .unwrap_or_else(|| control["actions"]["CHANGE"].as_str().unwrap())
                .to_owned()
        } else if event_name == "change" {
            control["actions"]["CHANGE"].as_str().unwrap().to_owned()
        } else {
            control["actions"]["TAP"].as_str().unwrap().to_owned()
        };
        let mut input = self.signed_input(id);
        input.event_name = event_name.into();
        input.value = value.into();
        let reply = self
            .panel
            .server
            .dispatch_request(&self.panel.connection, signed_action(&reference, input))
            .await;
        assert!(
            self.panel.view.receive(&reply),
            "Apply {event_name} on {id}"
        );
        self.frames.push(reply);
    }
}

fn has_node(view: &foundation_ui_wire::reference::RefStore, name: &str) -> bool {
    let snapshot: Value = serde_json::from_str(&view.snapshot_json()).unwrap();
    snapshot["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|node| node["props"]["ID"] == name)
}

#[valtron_test]
async fn signed_textarea_tracks_chat_attachments_and_tokens_per_session() {
    let mut first = Session::open("Textarea").await;
    let second = Session::open("Textarea").await;

    first.tap("textarea-notes-insert").await;
    assert_eq!(
        named(&first.panel.view, "textarea-notes-position")["text"],
        "0:8"
    );
    assert_eq!(
        named(&second.panel.view, "textarea-notes-position")["text"],
        "0:0"
    );

    first
        .send("textarea-chat", "submit", "  Line 1\nLine 2  ")
        .await;
    assert_eq!(named(&first.panel.view, "textarea-chat-count")["text"], "1");
    assert_eq!(
        named(&first.panel.view, "textarea-chat-msg-0-text")["text"],
        "Line 1\nLine 2"
    );
    assert_eq!(
        named(&second.panel.view, "textarea-chat-count")["text"],
        "0"
    );

    first.tap("textarea-tokens-save").await;
    first.tap("textarea-tokens-cmd").await;
    assert_eq!(
        named(&first.panel.view, "textarea-tokens-refs")["text"]
            .as_str()
            .unwrap()
            .matches("command:commit-pr")
            .count(),
        2
    );
    first.tap("textarea-tokens-restore").await;
    assert_eq!(
        named(&first.panel.view, "textarea-tokens-refs")["text"]
            .as_str()
            .unwrap()
            .matches("command:commit-pr")
            .count(),
        1
    );
    first.tap("textarea-tokens-send").await;
    let status = named(&first.panel.view, "textarea-tokens-status")["text"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(status.starts_with("Sent ") && status.contains("with 4 references"));
    assert!(!has_node(&second.panel.view, "textarea-tokens-status"));
}

#[valtron_test]
async fn signed_input_group_isolates_search_validation_menus_and_composers() {
    let mut first = Session::open("InputGroup").await;
    let second = Session::open("InputGroup").await;

    assert_eq!(
        named(&first.panel.view, "input-group-default-count")["text"],
        "12 results"
    );
    first
        .send("input-group-default-search", "change", "button")
        .await;
    assert_eq!(
        named(&first.panel.view, "input-group-default-count")["text"],
        "1 results"
    );
    assert_eq!(
        named(&second.panel.view, "input-group-default-count")["text"],
        "12 results"
    );

    first
        .send("input-group-validation-email", "change", "bad")
        .await;
    assert_eq!(
        named(&first.panel.view, "input-group-validation-email-message")["text"],
        "Enter an email address such as you@example.com."
    );
    assert_eq!(
        named(&second.panel.view, "input-group-validation-email-message")["text"],
        "Validation comes from the application's field value."
    );

    first.tap("input-group-menu-scope-trigger").await;
    first.tap("input-group-menu-scope-1").await;
    assert_eq!(
        named(&first.panel.view, "input-group-menu-scope-trigger-label")["text"],
        "Blog posts"
    );
    assert_eq!(
        named(&second.panel.view, "input-group-menu-scope-trigger-label")["text"],
        "Documentation"
    );

    first.tap("input-group-contact-save").await;
    assert_eq!(
        named(&first.panel.view, "input-group-contact-saved")["text"],
        "Saved: Ada Lovelace — ada@example.com"
    );
    assert!(!has_node(&second.panel.view, "input-group-contact-saved"));
}

#[valtron_test]
async fn signed_otp_input_keeps_entered_digits_mask_and_size_independent() {
    let mut first = Session::open("OtpInput").await;
    let second = Session::open("OtpInput").await;

    assert!(!has_node(&first.panel.view, "otp-input-completed"));
    let mut entered = String::new();
    for digit in ['0', '1', '2', '3', '4', '5'] {
        entered.push(digit);
        first.send("otp-input-code", "change", &entered).await;
    }
    assert_eq!(
        named(&first.panel.view, "otp-input-completed")["text"],
        "Value: 012345"
    );
    assert!(!has_node(&second.panel.view, "otp-input-completed"));

    first.tap("otp-input-options").await;
    first
        .send("otp-input-option-masked", "change", "false")
        .await;
    assert_eq!(
        named(&first.panel.view, "otp-input-code-cell-1-digit")["text"],
        "0"
    );
    assert_eq!(
        named(&first.panel.view, "otp-input-custom-cell-1-digit")["text"],
        "6"
    );
    assert!(has_node(&second.panel.view, "otp-input-custom-cell-1-mask"));

    first.tap("otp-input-size").await;
    first.tap("otp-input-size-large").await;
    assert_eq!(
        named(&first.panel.view, "otp-input-size")["text"],
        "Size: Large"
    );
    assert_eq!(
        named(&second.panel.view, "otp-input-size")["text"],
        "Size: Medium"
    );
}

#[valtron_test]
async fn signed_form_updates_layout_choices_color_and_drafts_per_session() {
    let mut first = Session::open("Form").await;
    let second = Session::open("Form").await;

    first.tap("form-title-select-trigger").await;
    first.tap("form-title-select-dr").await;
    let trigger = named(&first.panel.view, "form-title-select-trigger");
    assert_eq!(
        trigger["props"]["TEXT"]
            .as_str()
            .or_else(|| trigger["text"].as_str()),
        Some("Dr.")
    );

    first.send("form-email", "change", "pat@example.test").await;
    first.tap("form-options").await;
    first.send("form-option-horizontal", "change", "true").await;
    assert!(has_node(&first.panel.view, "form-email-field-label-slot"));
    assert!(!has_node(&second.panel.view, "form-email-field-label-slot"));

    first.send("form-newsletter", "change", "true").await;
    assert_eq!(
        named(&first.panel.view, "form-newsletter")["props"]["CHECKED"],
        "true"
    );
    assert_eq!(
        named(&first.panel.view, "form-future-events")["props"]["CHECKED"],
        "true"
    );
    assert_eq!(
        named(&second.panel.view, "form-newsletter")["props"]["CHECKED"],
        "false"
    );

    first.tap("form-theme-color").await;
    first.tap("form-color-shade-ef4444").await;
    assert_eq!(
        named(&first.panel.view, "form-theme-color-value")["text"],
        "#EF4444"
    );
    assert_eq!(
        named(&second.panel.view, "form-theme-color-value")["text"],
        "#6366F1"
    );
}
