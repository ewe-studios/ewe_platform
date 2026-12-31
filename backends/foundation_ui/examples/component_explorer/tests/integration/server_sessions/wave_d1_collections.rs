//! Verify stateless signed server sessions independently for Wave D1 collections controls.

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
        } else if event_name == "viewport" {
            control["actions"]["SCROLL_VIEWPORT"]
                .as_str()
                .unwrap()
                .to_owned()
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
async fn signed_empty_isolates_project_and_search_sessions() {
    let mut first = Session::open("Empty").await;
    let second = Session::open("Empty").await;

    first.tap("empty-create-project").await;
    assert_eq!(
        named(&first.panel.view, "empty-default-project")["text"],
        "Untitled project"
    );
    assert!(!has_node(&second.panel.view, "empty-default-project"));
    assert_eq!(
        named(&second.panel.view, "empty-default-title")["text"],
        "No projects yet"
    );

    first.send("empty-page-search", "change", "guide").await;
    assert_eq!(
        named(&first.panel.view, "empty-page-search")["props"]["VALUE"],
        "guide"
    );
    assert_eq!(
        named(&second.panel.view, "empty-page-search")["props"]["VALUE"],
        ""
    );
}

#[valtron_test]
async fn signed_virtual_list_isolates_dataset_and_jump_sessions() {
    let mut first = Session::open("VirtualList").await;
    let second = Session::open("VirtualList").await;

    assert_eq!(
        named(&first.panel.view, "virtual-list-visible-range")["text"],
        "Visible: 0..0"
    );
    first.send("virtual-list-rows", "viewport", "0:34").await;
    assert_eq!(
        named(&first.panel.view, "virtual-list-visible-range")["text"],
        "Visible: 0..34"
    );
    first.tap("virtual-list-dataset").await;
    first.tap("virtual-list-dataset-wide").await;
    assert_eq!(
        named(&first.panel.view, "virtual-list-dataset")["text"],
        "Dataset: Wide"
    );
    assert_eq!(
        named(&second.panel.view, "virtual-list-dataset")["text"],
        "Dataset: Standard"
    );
}

#[valtron_test]
async fn signed_scrollbar_isolates_placement_and_dataset_sessions() {
    let mut first = Session::open("Scrollbar").await;
    let second = Session::open("Scrollbar").await;

    first.tap("scrollbar-options").await;
    first.tap("scrollbar-opt-placement").await;
    first.tap("scrollbar-placement-top-left").await;
    assert!(
        named(&first.panel.view, "scrollbar-rows")["props"]["UTILITY_CLASSES"]
            .as_str()
            .unwrap()
            .contains("scrollbar-top")
    );
    assert!(
        !named(&second.panel.view, "scrollbar-rows")["props"]["UTILITY_CLASSES"]
            .as_str()
            .unwrap()
            .contains("scrollbar-top")
    );
}

#[valtron_test]
async fn signed_list_isolates_search_selection_and_options() {
    let mut first = Session::open("List").await;
    let second = Session::open("List").await;

    first.send("list-search", "change", "  vEuM  ").await;
    assert_eq!(
        named(&first.panel.view, "list-section-1-footer")["text"],
        "Total 1 items in section."
    );
    assert_eq!(
        named(&second.panel.view, "list-section-1-footer")["text"],
        "Total 2 items in section."
    );
    first.tap("list-refresh-step").await;
    first.tap("list-options").await;
    first.tap("list-opt-draggable").await;
    assert_eq!(
        named(&first.panel.view, "list-row-company-2")["props"]["CHECKED"],
        "true"
    );
    assert_eq!(
        named(&second.panel.view, "list-row-company-1")["props"]["CHECKED"],
        "false"
    );
    assert!(
        named(&first.panel.view, "list-row-company-2")["props"]["UTILITY_CLASSES"]
            .as_str()
            .unwrap()
            .contains("list-row-draggable")
    );
    assert!(
        !named(&second.panel.view, "list-row-company-1")["props"]["UTILITY_CLASSES"]
            .as_str()
            .unwrap()
            .contains("list-row-draggable")
    );
}
