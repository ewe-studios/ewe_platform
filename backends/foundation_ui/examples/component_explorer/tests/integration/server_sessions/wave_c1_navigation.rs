//! Verify stateless signed server sessions independently for `Dock`, `GridLayout`, `GroupBox`, and `Resizable`.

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
        let reference = if event_name == "change" {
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
async fn signed_dock_isolates_saved_layouts_and_splits_per_session() {
    let mut first = Session::open("Dock").await;
    let second = Session::open("Dock").await;

    assert_eq!(
        named(&first.panel.view, "dock-restore-layout")["props"]["ENABLED"],
        "false"
    );
    first.tap("dock-tab-search").await;
    first.tap("dock-tab-problems").await;
    first.tap("dock-save-layout").await;
    assert_eq!(
        named(&first.panel.view, "dock-restore-layout")["props"]["ENABLED"],
        "true"
    );
    assert_eq!(
        named(&second.panel.view, "dock-restore-layout")["props"]["ENABLED"],
        "false"
    );

    first
        .send("dock-group-editor", "tap", "drop:center:editor:preview")
        .await;
    assert!(!has_node(&first.panel.view, "dock-group-preview"));
    assert!(has_node(&second.panel.view, "dock-group-preview"));

    first.tap("dock-restore-layout").await;
    assert!(has_node(&first.panel.view, "dock-group-preview"));
    assert_eq!(
        named(&first.panel.view, "dock-body-search-text")["text"],
        "Two panels can share one tab group."
    );
    assert_eq!(
        named(&first.panel.view, "dock-body-problems-text")["text"],
        "No problems detected."
    );
    assert!(has_node(&second.panel.view, "dock-body-explorer-text"));
    assert!(has_node(&second.panel.view, "dock-body-terminal-text"));
}

#[valtron_test]
async fn signed_grid_layout_isolates_moves_resizes_and_reset_per_session() {
    let mut first = Session::open("GridLayout").await;
    let second = Session::open("GridLayout").await;

    first.tap("grid-layout-mode-free").await;
    first
        .send("grid-dash-canvas", "change", "move:orders:6:7")
        .await;
    assert!(named(&first.panel.view, "grid-dash-report")["text"]
        .as_str()
        .unwrap()
        .contains("orders (6, 7) 3×2"));
    assert_eq!(
        named(&second.panel.view, "grid-dash-report")["text"],
        "Rearrange a tile to see the saved layout."
    );

    first
        .send("grid-dash-canvas", "change", "resize:revenue:5:4")
        .await;
    assert!(named(&first.panel.view, "grid-dash-report")["text"]
        .as_str()
        .unwrap()
        .contains("revenue (0, 0) 5×4"));

    first.tap("grid-layout-reset-layout").await;
    assert_eq!(
        named(&first.panel.view, "grid-dash-report")["text"],
        "Selected: revenue"
    );
    assert_eq!(
        named(&first.panel.view, "grid-layout-mode-free")["props"]["CHECKED"],
        "true"
    );
    assert_eq!(
        named(&second.panel.view, "grid-layout-mode-vertical")["props"]["CHECKED"],
        "true"
    );
}

#[valtron_test]
async fn signed_group_box_keeps_identical_switches_and_sessions_independent() {
    let mut first = Session::open("GroupBox").await;
    let second = Session::open("GroupBox").await;

    first
        .send("group-box-email-product", "change", "true")
        .await;
    first
        .send("group-box-without-title-private-profile", "change", "false")
        .await;
    first.tap("group-box-appearance-dark").await;

    assert_eq!(
        named(&first.panel.view, "group-box-email-product")["props"]["CHECKED"],
        "true"
    );
    assert_eq!(
        named(&first.panel.view, "group-box-filled-private-profile")["props"]["CHECKED"],
        "true"
    );
    assert_eq!(
        named(&first.panel.view, "group-box-without-title-private-profile")["props"]["CHECKED"],
        "false"
    );
    assert_eq!(
        named(&first.panel.view, "group-box-appearance-dark")["props"]["CHECKED"],
        "true"
    );

    assert_eq!(
        named(&second.panel.view, "group-box-email-product")["props"]["CHECKED"],
        "false"
    );
    assert_eq!(
        named(
            &second.panel.view,
            "group-box-without-title-private-profile"
        )["props"]["CHECKED"],
        "true"
    );
    assert_eq!(
        named(&second.panel.view, "group-box-appearance-system")["props"]["CHECKED"],
        "true"
    );
}

#[valtron_test]
async fn signed_resizable_isolates_programmatic_and_flex_state_per_session() {
    let mut first = Session::open("Resizable").await;
    let second = Session::open("Resizable").await;

    first.tap("resizable-prog-compact-left").await;
    first.tap("resizable-prog-compact-right").await;
    assert_eq!(
        named(&first.panel.view, "resizable-programmatic-left")["props"]["WIDTH"],
        "100pt"
    );
    assert_eq!(
        named(&first.panel.view, "resizable-programmatic-right")["props"]["WIDTH"],
        "100pt"
    );
    assert_eq!(
        named(&second.panel.view, "resizable-programmatic-left")["props"]["WIDTH"],
        "200pt"
    );
    assert_eq!(
        named(&second.panel.view, "resizable-programmatic-right")["props"]["WIDTH"],
        "200pt"
    );

    first.tap("resizable-prog-reset-left").await;
    first.tap("resizable-prog-reset-right").await;
    assert_eq!(
        named(&first.panel.view, "resizable-programmatic-left")["props"]["WIDTH"],
        "200pt"
    );
    assert_eq!(
        named(&first.panel.view, "resizable-programmatic-right")["props"]["WIDTH"],
        "200pt"
    );
}
