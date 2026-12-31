//! Verify stateless signed server sessions independently for Questionnaire, `TimeField`, and Speech.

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
async fn signed_questionnaire_keeps_sessions_independent_and_retains_correction() {
    let mut first = Session::open("Questionnaire").await;
    let second = Session::open("Questionnaire").await;

    first
        .tap("questionnaire-flow-direction-question_prompts")
        .await;
    first.tap("questionnaire-flow-hold-step").await;
    assert_eq!(
        named(&first.panel.view, "questionnaire-flow-title")["text"],
        "Which tools do you use?"
    );
    assert_eq!(
        named(&second.panel.view, "questionnaire-flow-title")["text"],
        "What should we prototype next?"
    );

    first.tap("questionnaire-flow-previous").await;
    assert_eq!(
        named(
            &first.panel.view,
            "questionnaire-flow-direction-question_prompts"
        )["props"]["CHECKED"],
        "true"
    );

    first.tap("questionnaire-external-fix").await;
    assert_eq!(
        named(&first.panel.view, "questionnaire-external-status")["text"],
        "External error: none"
    );
    assert_eq!(
        named(&first.panel.view, "questionnaire-external-submitted")["text"],
        "Submitted workspace: team"
    );
    assert_eq!(
        named(
            &first.panel.view,
            "questionnaire-flow-direction-question_prompts"
        )["props"]["CHECKED"],
        "true"
    );
    assert_eq!(
        named(&second.panel.view, "questionnaire-external-status")["text"],
        "External error: This workspace is not available."
    );
}

#[valtron_test]
async fn signed_time_field_updates_segments_and_period_without_cross_session_leak() {
    let mut first = Session::open("TimeField").await;
    let second = Session::open("TimeField").await;

    first
        .send("time-field-default-minute", "time-step", "minute:up")
        .await;
    assert_eq!(
        named(&first.panel.view, "time-field-default-minute")["text"],
        "31"
    );
    assert_eq!(
        named(&first.panel.view, "time-field-default-value")["text"],
        "Value: 09:31:00"
    );

    first
        .send("time-field-seconds-second", "time-digit", "second:45")
        .await;
    assert_eq!(
        named(&first.panel.view, "time-field-seconds-second")["text"],
        "45"
    );
    assert_eq!(
        named(&first.panel.view, "time-field-default-value")["text"],
        "Value: 09:31:00"
    );

    first
        .send("time-field-twelve-period", "time-digit", "period:pm")
        .await;
    assert_eq!(
        named(&first.panel.view, "time-field-twelve-period")["text"],
        "PM"
    );
    assert_eq!(
        named(&first.panel.view, "time-field-twelve-minute")["text"],
        "30"
    );

    assert_eq!(
        named(&second.panel.view, "time-field-default-minute")["text"],
        "30"
    );
    assert_eq!(
        named(&second.panel.view, "time-field-twelve-period")["text"],
        "AM"
    );
}

#[valtron_test]
async fn signed_speech_dictates_cancels_and_reports_errors_independently() {
    let mut first = Session::open("Speech").await;
    let second = Session::open("Speech").await;

    first.send("speech-custom-input", "change", "Plan").await;
    first.tap("speech-custom-mic").await;
    assert!(has_node(&first.panel.view, "speech-custom-suffix-wave"));
    assert!(has_node(&first.panel.view, "speech-custom-liquid-wave"));

    first.tap("speech-custom-tick").await;
    first.tap("speech-custom-tick").await;
    assert_eq!(
        named(&first.panel.view, "speech-custom-transcript")["text"],
        "Speech input"
    );

    // Cancel discards partial text and preserves "Plan".
    first.send("speech-custom-mic", "tap", "cancel").await;
    assert!(!has_node(&first.panel.view, "speech-custom-transcript"));
    assert_eq!(
        named(&first.panel.view, "speech-custom-input")["props"]["VALUE"],
        "Plan"
    );

    // Start, advance 2 words, and stop commits once.
    first.tap("speech-custom-mic").await;
    first.tap("speech-custom-tick").await;
    first.tap("speech-custom-tick").await;
    first.tap("speech-custom-mic").await;
    assert_eq!(
        named(&first.panel.view, "speech-custom-input")["props"]["VALUE"],
        "Plan Speech input"
    );

    // Failure emits notification without altering the draft.
    first.tap("speech-custom-mic").await;
    first
        .send("speech-custom-mic", "tap", "error:Microphone unavailable")
        .await;
    assert_eq!(
        named(&first.panel.view, "speech-error-notice")["text"],
        "speech recognition failed: Microphone unavailable"
    );
    assert_eq!(
        named(&first.panel.view, "speech-custom-input")["props"]["VALUE"],
        "Plan Speech input"
    );

    assert!(!has_node(&second.panel.view, "speech-custom-transcript"));
    assert!(!has_node(&second.panel.view, "speech-error-notice"));
}
