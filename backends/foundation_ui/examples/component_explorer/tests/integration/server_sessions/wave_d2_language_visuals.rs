//! Verify stateless signed server sessions independently for Wave D2 language and visuals controls.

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
async fn signed_label_highlights_masks_and_reveals_independently() {
    let mut first = Session::open("Label").await;
    let second = Session::open("Label").await;

    assert_eq!(
        named(&first.panel.view, "label-masked-balance")["text"],
        "$9,182.10"
    );
    first.send("label-query", "change", "中文").await;
    assert!(
        named(&first.panel.view, "label-highlight-cjk")["props"]["UTILITY_CLASSES"]
            .as_str()
            .unwrap_or_default()
            .contains("label-highlighted")
    );
    assert!(
        !named(&second.panel.view, "label-highlight-cjk")["props"]["UTILITY_CLASSES"]
            .as_str()
            .unwrap_or_default()
            .contains("label-highlighted")
    );

    first.tap("label-masked-toggle").await;
    assert_eq!(
        named(&first.panel.view, "label-masked-balance")["text"],
        "•••••••••"
    );
    assert_eq!(
        named(&second.panel.view, "label-masked-balance")["text"],
        "$9,182.10"
    );
}

#[valtron_test]
async fn signed_live_region_announces_without_affecting_sibling_session() {
    let mut first = Session::open("LiveRegion").await;
    let second = Session::open("LiveRegion").await;

    assert_eq!(
        named(&first.panel.view, "live-region-save-status")["text"],
        "Not saved"
    );
    first.tap("live-region-save").await;
    assert_eq!(
        named(&first.panel.view, "live-region-save-status")["text"],
        "Saved 1 time"
    );
    assert_eq!(
        named(&second.panel.view, "live-region-save-status")["text"],
        "Not saved"
    );

    first.tap("live-region-fail").await;
    assert_eq!(
        named(&first.panel.view, "live-region-error-status")["text"],
        "Could not save: disk full"
    );
    assert_eq!(
        named(&second.panel.view, "live-region-error-status")["text"],
        ""
    );

    first.tap("live-region-save").await;
    assert_eq!(
        named(&first.panel.view, "live-region-save-status")["text"],
        "Saved 2 times"
    );
    assert_eq!(
        named(&first.panel.view, "live-region-error-status")["text"],
        ""
    );
}

#[valtron_test]
async fn signed_layout_direction_toggles_arabic_form_independently() {
    let mut first = Session::open("LayoutDirection").await;
    let second = Session::open("LayoutDirection").await;

    assert_eq!(
        named(&first.panel.view, "layout-direction-status")["text"],
        "Left to right"
    );
    first.tap("layout-direction-flip").await;
    assert_eq!(
        named(&first.panel.view, "layout-direction-status")["text"],
        "Right to left"
    );
    assert_eq!(
        named(&first.panel.view, "layout-direction-flip")["text"],
        "Switch to Left to Right"
    );
    assert_eq!(
        named(&second.panel.view, "layout-direction-status")["text"],
        "Left to right"
    );

    assert_eq!(
        named(&first.panel.view, "layout-direction-form-root")["props"]["DIR"],
        "rtl"
    );
    assert_eq!(
        named(&second.panel.view, "layout-direction-form-root")["props"]["DIR"],
        "ltr"
    );
    first
        .send("layout-direction-search", "change", "كتاب")
        .await;
    first
        .send("layout-direction-remember", "change", "true")
        .await;
    assert_eq!(
        named(&first.panel.view, "layout-direction-remember")["props"]["CHECKED"],
        "true"
    );
    assert_eq!(
        named(&second.panel.view, "layout-direction-remember")["props"]["CHECKED"],
        "false"
    );
    let snapshot: Value = serde_json::from_str(&first.panel.view.snapshot_json()).unwrap();
    assert_eq!(snapshot["errors"].as_array().unwrap().len(), 0);
}

#[valtron_test]
async fn signed_theme_colors_previews_filters_and_copies_independently() {
    let mut first = Session::open("ThemeColors").await;
    let second = Session::open("ThemeColors").await;

    first.tap("theme-colors-selector").await;
    first.tap("theme-colors-theme-default-dark").await;
    assert_eq!(
        named(&first.panel.view, "theme-colors-hex-global-background")["text"],
        "#0a0a0a"
    );
    assert_eq!(
        named(&second.panel.view, "theme-colors-hex-global-background")["text"],
        "#ffffff"
    );

    first.tap("theme-colors-options").await;
    first.tap("theme-colors-option-inherited").await;
    first.send("theme-colors-search", "change", "switch").await;
    assert!(has_node(
        &first.panel.view,
        "theme-colors-name-switch-thumb"
    ));
    assert!(has_node(&second.panel.view, "theme-colors-group-primary"));

    first.send("theme-colors-search", "change", "").await;
    first.tap("theme-colors-copy-global-overlay").await;
    assert_eq!(
        named(&first.panel.view, "theme-colors-notice")["text"],
        "Copied #ffffff0d to clipboard"
    );
    assert!(!has_node(&second.panel.view, "theme-colors-notice"));
}

#[valtron_test]
async fn signed_icon_reports_button_and_menu_selections_independently() {
    let mut first = Session::open("Icon").await;
    let second = Session::open("Icon").await;

    first.tap("icon-search").await;
    assert_eq!(
        named(&first.panel.view, "icon-result")["text"],
        "Search selected from the button."
    );
    assert_eq!(
        named(&second.panel.view, "icon-result")["text"],
        "Choose a button or menu item to try the icon slots."
    );

    first.tap("icon-actions").await;
    assert!(has_node(&first.panel.view, "icon-actions-search"));
    first.tap("icon-actions-search").await;
    assert_eq!(
        named(&first.panel.view, "icon-result")["text"],
        "Search selected from the menu."
    );
    assert!(!has_node(&first.panel.view, "icon-actions-popup"));
    assert_eq!(
        named(&second.panel.view, "icon-result")["text"],
        "Choose a button or menu item to try the icon slots."
    );
}

#[valtron_test]
async fn signed_marker_delivers_links_buttons_and_shimmer_classes_independently() {
    let mut first = Session::open("Marker").await;
    let second = Session::open("Marker").await;

    assert!(
        named(&first.panel.view, "marker-loading-thinking-text")["props"]["UTILITY_CLASSES"]
            .as_str()
            .unwrap_or_default()
            .contains("shimmer-running")
    );
    assert!(
        named(&first.panel.view, "marker-shimmer-once-text")["props"]["UTILITY_CLASSES"]
            .as_str()
            .unwrap_or_default()
            .contains("shimmer-once")
    );
    assert!(
        named(&first.panel.view, "marker-shimmer-disabled-text")["props"]["UTILITY_CLASSES"]
            .as_str()
            .unwrap_or_default()
            .contains("shimmer-static")
    );

    first.tap("marker-retry-send").await;
    first.tap("marker-open-draft").await;
    first.tap("marker-documentation-link").await;

    assert_eq!(
        named(&second.panel.view, "marker-align-failed-text")["text"],
        "The message could not be sent."
    );
    assert_eq!(
        named(&second.panel.view, "marker-links-draft-text")["text"],
        "A saved draft is ready"
    );
}
