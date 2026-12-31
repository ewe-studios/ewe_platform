//! Verify stateless signed server sessions independently for Wave C2 navigation controls.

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
async fn signed_reveal_tab_focus_preserves_independent_drafts() {
    let mut first = Session::open("RevealTabFocus").await;
    let second = Session::open("RevealTabFocus").await;

    assert_eq!(
        named(&first.panel.view, "reveal-tab-focus-field-10")["props"]["VALUE"],
        ""
    );
    first
        .send("reveal-tab-focus-field-10", "change", "Focused note")
        .await;
    assert_eq!(
        named(&first.panel.view, "reveal-tab-focus-field-10")["props"]["VALUE"],
        "Focused note"
    );
    assert_eq!(
        named(&second.panel.view, "reveal-tab-focus-field-10")["props"]["VALUE"],
        ""
    );
    assert_eq!(
        named(&second.panel.view, "reveal-tab-focus-field-5")["props"]["VALUE"],
        ""
    );
}

#[valtron_test]
async fn signed_separator_delivers_static_variants_without_interactive_actions() {
    let first = Session::open("Separator").await;
    let second = Session::open("Separator").await;

    for (id, expected_label) in [
        ("separator-h-label-label", "With Label"),
        ("separator-h-dashed-label-label", "Dashed With Label"),
        ("separator-v-label-label", "Solid"),
        ("separator-v-dashed-label-label", "Dashed"),
    ] {
        assert_eq!(named(&first.panel.view, id)["text"], expected_label);
        assert_eq!(named(&second.panel.view, id)["text"], expected_label);
    }
    for rule_id in [
        "separator-h-solid",
        "separator-h-label",
        "separator-h-dashed",
        "separator-h-dashed-label",
        "separator-v-solid",
        "separator-v-label",
        "separator-v-dashed",
        "separator-v-dashed-label",
        "separator-context-h",
        "separator-context-v1",
        "separator-context-v2",
    ] {
        let node = named(&first.panel.view, rule_id);
        assert!(
            node["actions"]["TAP"].is_null(),
            "{rule_id} has no tap action"
        );
        assert!(
            node["actions"]["CHANGE"].is_null(),
            "{rule_id} has no change action"
        );
    }
}

#[valtron_test]
async fn signed_status_bar_triggers_independent_notifications_and_dismisses() {
    let mut first = Session::open("StatusBar").await;
    let second = Session::open("StatusBar").await;

    first.tap("status-bar-branch").await;
    assert_eq!(
        named(&first.panel.view, "status-bar-notice-title")["text"],
        "Switch branch"
    );
    assert!(!has_node(&second.panel.view, "status-bar-notice-title"));

    first.tap("status-bar-language").await;
    assert_eq!(
        named(&first.panel.view, "status-bar-notice-title")["text"],
        "Select language"
    );

    first.tap("status-bar-notifications").await;
    assert_eq!(
        named(&first.panel.view, "status-bar-notice-title")["text"],
        "3 notifications"
    );

    first.tap("status-bar-notice-close").await;
    assert!(!has_node(&first.panel.view, "status-bar-notice-title"));
    assert!(!has_node(&second.panel.view, "status-bar-notice-title"));
}

#[valtron_test]
async fn signed_welcome_inspects_links_independently_across_sessions() {
    use foundation_ui::components::navigation::{Welcome, WELCOME_LINKS};

    let first = Session::open("Separator").await;
    assert!(!has_node(&first.panel.view, "gallery-card-Welcome"));

    let html = Welcome::new("welcome-sample", "welcome-scroll")
        .with_utility_classes("kit-welcome-page")
        .with_scroll_classes("kit-welcome-scroll")
        .render_introduction(
            "server:inspect_explorer_welcome_link",
            true,
            Some("https://gpui-kit.com"),
        );
    let rendered = format!("{html:?}");
    for spec in WELCOME_LINKS {
        assert!(rendered.contains(spec.href), "Expect link {}", spec.href);
    }
    assert!(rendered.contains("welcome-link-destination"));
    assert!(rendered.contains("Link destination: https://gpui-kit.com"));
}

#[valtron_test]
async fn signed_shell_updates_quotes_watches_summary_and_motion_independently() {
    let mut first = Session::open("Shell").await;
    let second = Session::open("Shell").await;

    first.tap("shell-rust-row-0").await;
    assert_eq!(
        named(&first.panel.view, "shell-rust-watched-count")["text"],
        "1 / 10 watched"
    );
    assert_eq!(
        named(&first.panel.view, "shell-js-watched-count")["text"],
        "1 / 10 watched"
    );
    assert_eq!(
        named(&second.panel.view, "shell-rust-watched-count")["text"],
        "0 / 10 watched"
    );

    first.tap("shell-rust-pause").await;
    assert_eq!(
        named(&first.panel.view, "shell-rust-pause")["text"],
        "Resume"
    );
    assert_eq!(
        named(&second.panel.view, "shell-rust-pause")["text"],
        "Pause"
    );

    first.tap("shell-feed-timer-step").await;
    assert_eq!(
        named(&first.panel.view, "shell-rust-tick")["text"],
        "tick 0"
    );
    assert_eq!(named(&first.panel.view, "shell-js-tick")["text"], "tick 1");
    assert_eq!(
        named(&first.panel.view, "shell-js-row-0-last")["text"],
        "214.46"
    );
    assert_eq!(named(&second.panel.view, "shell-js-tick")["text"], "tick 0");

    first.tap("shell-feed-off").await;
    assert_eq!(
        named(&first.panel.view, "shell-metric-feed-detail")["text"],
        "nothing is driving the board"
    );

    first.tap("shell-js-summary").await;
    assert_eq!(
        named(&first.panel.view, "shell-js-footer-status")["text"],
        "Reading the session…"
    );
    first.tap("shell-summary-timer-step").await;
    assert_eq!(
        named(&first.panel.view, "shell-js-footer-status")["text"],
        "MSFT.US +0.08% · TSLA.US -0.11% · avg +0.02%"
    );

    first.tap("shell-motion-spring").await;
    assert_eq!(
        named(&first.panel.view, "shell-motion-spring")["text"],
        "Spring ✓"
    );
    first.tap("shell-motion-run").await;
    assert_eq!(
        named(&first.panel.view, "shell-motion-run")["text"],
        "Send back"
    );

    assert_eq!(
        named(&second.panel.view, "shell-motion-transition")["text"],
        "Transition ✓"
    );
    assert_eq!(
        named(&second.panel.view, "shell-motion-run")["text"],
        "Run motion"
    );
}
