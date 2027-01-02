//! Verify every Explorer story renders cleanly and handles its primary workflow
//! in both local (`SERVER = false`) and server (`SERVER = true`) modes.

use std::{
    collections::BTreeMap,
    io::{self, Write},
    sync::{Arc, Mutex},
};

use foundation_context::{
    env::{EntropySourceExt, Env},
    Ctx,
};
use foundation_core::valtron::block_on_future_scoped;
use foundation_ui::stories::explorer::{
    self,
    table_export::{Destination, Snapshot, TableExport, TITLES},
};
use foundation_ui_runtime::{
    action::{
        prepare_messages, ActionRef, ActionRegistry, Context, RawInput, RawInteraction, Surface,
    },
    state::{install_state_signer, verify_state, HmacStateSigner, StateConfig},
};
use foundation_ui_wire::{
    MessageT, MountSurface, PlacementKind, Platform, PropId, PropValueT, SelectorKind, UiOperationT,
};

#[derive(Default)]
struct Node {
    text: Option<String>,
    props: BTreeMap<PropId, String>,
    actions: BTreeMap<String, String>,
    children: Vec<u32>,
    parent: Option<u32>,
    state: Option<Vec<u8>>,
}

struct StoryHarness {
    ctx: Ctx,
    registry: ActionRegistry,
    nodes: BTreeMap<u32, Node>,
    platform: Platform,
}

impl StoryHarness {
    fn new<const SERVER: bool>() -> Self {
        let mut harness = Self::new_catalog::<SERVER>(Platform::Desktop);
        harness.tap("catalog-stories");
        harness
    }

    fn new_catalog<const SERVER: bool>(platform: Platform) -> Self {
        let ctx = foundation_core::env::host();
        if SERVER {
            let key = ctx
                .get::<Env>()
                .expect("Host environment")
                .entropy()
                .fill_new()
                .expect("Generate state key");
            let signer =
                HmacStateSigner::new(key, StateConfig::default()).expect("Create state signer");
            install_state_signer(&ctx, Arc::new(signer));
            explorer::document::install_server(&ctx);
        } else {
            explorer::install(&ctx);
        }
        let registry = explorer::registry::<SERVER>().expect("Build Explorer action registry");
        let mut nodes = BTreeMap::new();
        nodes.insert(1, Node::default());
        let mut harness = Self {
            ctx,
            registry,
            nodes,
            platform,
        };
        let catalog_action = if SERVER {
            "server:component_catalog"
        } else {
            "host:component_catalog"
        };
        harness.run_request(
            catalog_action,
            1,
            String::new(),
            RawInput::Text(String::new()),
            None,
        );
        harness
    }

    fn find_id(&self, id: &str) -> Option<u32> {
        self.nodes.iter().find_map(|(&node_id, node)| {
            (node.props.get(&PropId::ID).map(String::as_str) == Some(id)).then_some(node_id)
        })
    }

    fn node(&self, id: &str) -> &Node {
        let node_id = self
            .find_id(id)
            .unwrap_or_else(|| panic!("Missing Explorer node with id {id:?}"));
        &self.nodes[&node_id]
    }

    fn prop(&self, id: &str, prop: PropId) -> Option<&str> {
        self.node(id).props.get(&prop).map(String::as_str)
    }

    fn is_hidden(&self, id: &str) -> bool {
        self.prop(id, PropId::HIDDEN) == Some("true")
    }

    fn is_enabled(&self, id: &str) -> bool {
        self.prop(id, PropId::ENABLED) != Some("false")
    }

    fn text(&self, id: &str) -> String {
        let node_id = self
            .find_id(id)
            .unwrap_or_else(|| panic!("Missing Explorer node with id {id:?}"));
        let mut out = String::new();
        self.collect_text(node_id, &mut out);
        out
    }

    fn collect_text(&self, node_id: u32, out: &mut String) {
        let Some(node) = self.nodes.get(&node_id) else {
            return;
        };
        if let Some(text) = &node.text {
            out.push_str(text);
        }
        for &child in &node.children {
            self.collect_text(child, out);
        }
    }

    fn state_for_node(&self, mut node_id: u32) -> Option<Vec<u8>> {
        loop {
            let node = self.nodes.get(&node_id)?;
            if let Some(state) = &node.state {
                return Some(state.clone());
            }
            node_id = node.parent?;
        }
    }

    fn tap(&mut self, id: &str) {
        let node_id = self
            .find_id(id)
            .unwrap_or_else(|| panic!("Missing node {id:?}"));
        let action = self.nodes[&node_id]
            .actions
            .get("TAP")
            .cloned()
            .unwrap_or_else(|| panic!("Node {id:?} lacks TAP action"));
        let input_value = self.nodes[&node_id]
            .props
            .get(&PropId::VALUE)
            .cloned()
            .map_or(RawInput::Missing, RawInput::Text);
        let state = self.state_for_node(node_id);
        self.run_request(&action, node_id, "tap".to_owned(), input_value, state);
    }

    fn change(&mut self, id: &str, value: &str) {
        let node_id = self
            .find_id(id)
            .unwrap_or_else(|| panic!("Missing node {id:?}"));
        let action = self.nodes[&node_id]
            .actions
            .get("CHANGE")
            .cloned()
            .unwrap_or_else(|| panic!("Node {id:?} lacks CHANGE action"));
        let state = self.state_for_node(node_id);
        self.run_request(
            &action,
            node_id,
            "change".to_owned(),
            RawInput::Text(value.to_owned()),
            state,
        );
    }

    fn submit(&mut self, id: &str, value: &str) {
        let node_id = self
            .find_id(id)
            .unwrap_or_else(|| panic!("Missing node {id:?}"));
        let action = self.nodes[&node_id]
            .actions
            .get("SUBMIT")
            .cloned()
            .unwrap_or_else(|| panic!("Node {id:?} lacks SUBMIT action"));
        let state = self.state_for_node(node_id);
        self.run_request(
            &action,
            node_id,
            "submit".to_owned(),
            RawInput::Text(value.to_owned()),
            state,
        );
    }

    fn run_request(
        &mut self,
        action: &str,
        root_node: u32,
        event_name: String,
        input_value: RawInput,
        state: Option<Vec<u8>>,
    ) {
        let parsed = ActionRef::parse(action).expect("Parse action reference");
        let entry = self
            .registry
            .get(parsed.origin, parsed.name, Surface::Native)
            .expect("Lookup action");
        let state_body = if entry.requires_state() {
            state
                .as_deref()
                .map(|signed| verify_state(&self.ctx, signed).expect("Verify state"))
        } else {
            None
        };
        let call = Context::for_action_on_platform(
            self.ctx.clone(),
            MountSurface::Native,
            self.platform,
            Some(root_node),
        );
        let event = RawInteraction {
            node_id: root_node,
            event_name,
            input_value,
            state_body,
        };
        block_on_future_scoped(entry.call_raw(&call, event))
            .unwrap_or_else(|err| panic!("Action {action} failed: {err}"));
        let items = call.into_receiver().drain();
        let messages = prepare_messages(&self.ctx, items).expect("Prepare wire messages");
        for message in messages {
            self.apply_message(message);
        }
    }

    fn apply_message(&mut self, message: MessageT) {
        if let Some(op) = message.operation {
            self.apply_ui_op(op.ui);
        }
    }

    fn insert_child(&mut self, parent_id: u32, child_id: u32, before_id: Option<u32>) {
        if child_id == 0 || !self.nodes.contains_key(&child_id) {
            return;
        }
        if let Some(child) = self.nodes.get_mut(&child_id) {
            child.parent = Some(parent_id);
        }
        if let Some(parent) = self.nodes.get_mut(&parent_id) {
            if !parent.children.contains(&child_id) {
                let pos = before_id
                    .and_then(|target| parent.children.iter().position(|&c| c == target))
                    .unwrap_or(parent.children.len());
                parent.children.insert(pos, child_id);
            }
        }
    }

    fn remove_subtree(&mut self, node_id: u32) {
        if let Some(node) = self.nodes.remove(&node_id) {
            if let Some(parent) = node.parent.and_then(|pid| self.nodes.get_mut(&pid)) {
                parent.children.retain(|&child| child != node_id);
            }
            for child in node.children {
                self.remove_subtree(child);
            }
        }
    }

    fn apply_ui_op(&mut self, op: UiOperationT) {
        match op {
            UiOperationT::CreateNode(v) => {
                self.remove_subtree(v.node_id);
                self.nodes.insert(v.node_id, Node::default());
            }
            UiOperationT::SetText(v) => {
                if let Some(node) = self.nodes.get_mut(&v.node_id) {
                    node.text = v.text;
                }
            }
            UiOperationT::SetProp(v) => {
                if let Some(node) = self.nodes.get_mut(&v.node_id) {
                    if let Some(text) = prop_value_text(&v.value) {
                        node.props.insert(v.prop, text);
                    } else {
                        node.props.remove(&v.prop);
                    }
                }
            }
            UiOperationT::AppendChild(v) => {
                self.insert_child(v.parent_id, v.child_id, None);
            }
            UiOperationT::InsertBefore(v) => {
                self.insert_child(v.parent_id, v.child_id, Some(v.before_id));
            }
            UiOperationT::Remove(v) => self.remove_subtree(v.node_id),
            UiOperationT::BindAction(v) => {
                if let Some(node) = self.nodes.get_mut(&v.node_id) {
                    if let (Some(event), Some(action)) = (v.event.variant_name(), v.action) {
                        node.actions.insert(event.to_owned(), action);
                    }
                }
            }
            UiOperationT::UnbindAction(v) => {
                if let Some(node) = self.nodes.get_mut(&v.node_id) {
                    if let Some(event) = v.event.variant_name() {
                        node.actions.remove(event);
                    }
                }
            }
            UiOperationT::AttachState(v) => {
                if let Some(node) = self.nodes.get_mut(&v.root_node) {
                    node.state = v.state;
                }
            }
            UiOperationT::ReplaceSubtree(v) => {
                let children = self
                    .nodes
                    .get_mut(&v.node_id)
                    .map(|n| std::mem::take(&mut n.children))
                    .unwrap_or_default();
                for child in children {
                    self.remove_subtree(child);
                }
                for nested in v.operations.unwrap_or_default() {
                    self.apply_ui_op(nested.ui);
                }
            }
            UiOperationT::Place(place) => {
                if place.kind == PlacementKind::FullView {
                    let children = self
                        .nodes
                        .get_mut(&1)
                        .map(|n| std::mem::take(&mut n.children))
                        .unwrap_or_default();
                    for child in children {
                        self.remove_subtree(child);
                    }
                    for nested in place.operations.unwrap_or_default() {
                        self.apply_ui_op(nested.ui);
                    }
                    self.insert_child(1, place.root_node, None);
                    return;
                }
                let target_id = match place.target.as_ref().map(|t| t.kind) {
                    Some(SelectorKind::Receiving) | None => 1,
                    Some(SelectorKind::Id | SelectorKind::TypedId) => {
                        let name = place
                            .target
                            .as_ref()
                            .and_then(|t| t.text.as_deref())
                            .unwrap_or_default();
                        self.find_id(name).unwrap_or(1)
                    }
                    Some(SelectorKind::NodeId) => place.target.as_ref().map_or(1, |t| t.node_id),
                    _ => 1,
                };
                if place.kind == PlacementKind::Remove {
                    self.remove_subtree(target_id);
                    return;
                }
                let parent = if place.kind == PlacementKind::Swap {
                    self.nodes.get(&target_id).and_then(|n| n.parent)
                } else {
                    Some(target_id)
                }
                .unwrap_or(1);
                let before = if place.kind == PlacementKind::Swap {
                    self.nodes.get(&parent).and_then(|p| {
                        p.children
                            .iter()
                            .position(|&c| c == target_id)
                            .and_then(|idx| p.children.get(idx + 1).copied())
                    })
                } else {
                    None
                };
                if place.kind == PlacementKind::Swap {
                    self.remove_subtree(target_id);
                }
                for nested in place.operations.unwrap_or_default() {
                    self.apply_ui_op(nested.ui);
                }
                self.insert_child(parent, place.root_node, before);
            }
            _ => {}
        }
    }
}

fn prop_value_text(value: &PropValueT) -> Option<String> {
    match value {
        PropValueT::Text(v) => v.v.clone(),
        PropValueT::Bool(v) => Some(v.v.to_string()),
        _ => None,
    }
}

fn verify_catalog_stories_and_filters<const SERVER: bool>() {
    let mut harness = StoryHarness::new::<SERVER>();
    assert_eq!(harness.text("catalog-section-title"), "Stories");
    for group_id in [
        "story-group-language",
        "story-group-settings",
        "story-group-forms",
        "story-group-workspaces",
        "story-group-collections",
        "story-group-visuals",
        "story-group-dialogs",
        "story-group-messages",
    ] {
        assert!(
            harness.find_id(group_id).is_some(),
            "Expected story group {group_id} to render"
        );
    }

    harness.change("story-search", "quantity");
    assert!(harness.find_id("quantity-range").is_some());
    assert!(harness.find_id("focused-command").is_none());

    harness.change("story-search", "zzz-nonexistent");
    assert_eq!(harness.text("no-matching-stories"), "No matching stories");

    harness.change("story-search", "");
    assert!(harness.find_id("focused-command").is_some());
    assert!(harness.find_id("message-held-retry").is_some());

    harness.tap("story-category");
    assert!(!harness.is_hidden("story-category-options"));
    harness.tap("story-category-forms");
    assert!(harness.find_id("story-group-forms").is_some());
    assert!(harness.find_id("story-group-settings").is_none());

    harness.tap("story-category");
    harness.tap("story-category-all");
    assert!(harness.find_id("story-group-settings").is_some());
    assert!(harness.find_id("story-group-forms").is_some());
}

fn verify_language_stories<const SERVER: bool>() {
    let mut harness = StoryHarness::new::<SERVER>();

    harness.tap("focused-command");
    assert_eq!(harness.text("file-command"), "File");
    assert!(harness.is_hidden("file-menu"));
    harness.tap("file-command");
    assert!(!harness.is_hidden("file-menu"));
    assert_eq!(harness.text("file-menu-count"), "File menu opens: 1");
    assert_eq!(harness.text("next-file"), "Notes");
    harness.tap("refresh-file-list");
    assert_eq!(harness.text("next-file"), "Archive");
    harness.tap("language-fr");
    assert_eq!(harness.text("file-command"), "Fichier");
    harness.tap("language-en");
    assert_eq!(harness.text("file-command"), "File");
    harness.tap("show-catalog");
    assert_eq!(harness.text("catalog-section-title"), "Stories");

    harness.tap("missing-command");
    harness.tap("language-fr");
    assert_eq!(harness.text("file-command"), "File");
    harness.tap("language-en");
    harness.tap("show-catalog");

    harness.tap("updated-list");
    assert_eq!(harness.text("next-file"), "Notes");
    harness.tap("refresh-file-list");
    assert_eq!(harness.text("next-file"), "Archive");
    harness.tap("show-catalog");

    harness.tap("concurrent-list");
    harness.tap("refresh-file-list");
    harness.tap("language-fr");
    assert_eq!(harness.text("file-command"), "Fichier");
    assert_eq!(harness.text("next-file"), "Archive");
    harness.tap("language-en");
    harness.tap("show-catalog");

    harness.tap("photo-order");
    assert_eq!(harness.text("photo-counter"), "Photo 2 of 5");
    harness.tap("language-ja");
    assert_eq!(harness.text("photo-counter"), "5枚中2枚目");
    harness.tap("language-en");
    harness.tap("show-catalog");

    harness.tap("private-name");
    assert_eq!(harness.text("private-file-name"), "File {draft}");
    harness.tap("language-fr");
    assert_eq!(harness.text("private-file-name"), "File {draft}");
    harness.tap("language-en");
    harness.tap("show-catalog");

    harness.tap("missing-counter");
    harness.tap("language-fr");
    assert_eq!(harness.text("photo-counter"), "Photo 2 of 5");
    harness.tap("language-en");
    harness.tap("show-catalog");
}

fn verify_settings_stories<const SERVER: bool>() {
    let mut harness = StoryHarness::new::<SERVER>();

    harness.tap("product-updates");
    assert_eq!(
        harness.text("accepted-setting-changes"),
        "Accepted changes: 0"
    );
    assert!(harness.is_enabled("product-updates-switch"));
    harness.change("product-updates-switch", "true");
    assert_eq!(
        harness.text("accepted-setting-changes"),
        "Accepted changes: 1"
    );
    harness.tap("reset-settings");
    assert_eq!(
        harness.text("accepted-setting-changes"),
        "Accepted changes: 0"
    );
    harness.tap("show-catalog");
    assert_eq!(harness.text("catalog-section-title"), "Stories");

    harness.tap("locked-updates-off");
    assert!(!harness.is_enabled("product-updates-switch"));
    assert!(
        !harness
            .node("product-updates-switch")
            .actions
            .contains_key("CHANGE"),
        "Locked off switch must not bind a CHANGE action"
    );
    assert_eq!(
        harness.text("accepted-setting-changes"),
        "Accepted changes: 0"
    );
    harness.tap("show-catalog");

    harness.tap("locked-updates-on");
    assert!(!harness.is_enabled("product-updates-switch"));
    assert!(
        !harness
            .node("product-updates-switch")
            .actions
            .contains_key("CHANGE"),
        "Locked on switch must not bind a CHANGE action"
    );
    assert_eq!(
        harness.text("accepted-setting-changes"),
        "Accepted changes: 0"
    );
    harness.tap("show-catalog");
}

fn verify_order_stories<const SERVER: bool>() {
    let mut harness = StoryHarness::new::<SERVER>();

    harness.tap("quantity-range");
    assert_eq!(harness.text("order-receipt"), "No order submitted");
    assert_eq!(harness.text("accepted-order-count"), "Accepted orders: 0");
    harness.submit("order-quantity", "0");
    assert_eq!(
        harness.text("quantity-feedback"),
        "Quantity must be between 1 and 2000."
    );
    assert_eq!(harness.text("accepted-order-count"), "Accepted orders: 0");
    harness.submit("order-quantity", "12");
    assert_eq!(harness.text("order-receipt"), "Order quantity: 12");
    assert_eq!(harness.text("accepted-order-count"), "Accepted orders: 1");
    harness.tap("show-catalog");

    harness.tap("quantity-correction");
    harness.submit("order-quantity", "");
    assert_eq!(
        harness.text("quantity-feedback"),
        "Quantity must contain a whole number."
    );
    harness.submit("order-quantity", "4");
    assert_eq!(harness.text("order-receipt"), "Order quantity: 4");
    assert_eq!(harness.text("accepted-order-count"), "Accepted orders: 1");
    harness.tap("show-catalog");

    harness.tap("quantity-trailing-text");
    harness.submit("order-quantity", "4 units");
    assert_eq!(
        harness.text("quantity-feedback"),
        "Quantity must contain a whole number."
    );
    harness.submit("order-quantity", "25");
    assert_eq!(harness.text("order-receipt"), "Order quantity: 25");
    assert_eq!(harness.text("accepted-order-count"), "Accepted orders: 1");
    harness.tap("show-catalog");
}

fn verify_workspace_stories<const SERVER: bool>() {
    let mut harness = StoryHarness::new::<SERVER>();

    harness.tap("workspace-return");
    assert_eq!(harness.text("workspace-selections"), "Tab changes: 0");
    assert!(!harness.is_hidden("workspace-notes-panel"));
    assert!(harness.is_hidden("workspace-photos-panel"));
    harness.tap("workspace-tab-photos");
    assert_eq!(harness.text("workspace-selections"), "Tab changes: 1");
    assert!(harness.is_hidden("workspace-notes-panel"));
    assert!(!harness.is_hidden("workspace-photos-panel"));
    harness.tap("show-catalog");

    harness.tap("workspace-overflow");
    assert!(harness.is_hidden("workspace-menu"));
    harness.tap("workspace-more");
    assert!(!harness.is_hidden("workspace-menu"));
    harness.tap("workspace-overflow-calendar");
    assert_eq!(harness.text("workspace-other-title"), "Calendar");
    assert_eq!(harness.text("workspace-selections"), "Tab changes: 1");
    harness.tap("show-catalog");

    harness.tap("workspace-narrow");
    assert_eq!(harness.text("workspace-selections"), "Tab changes: 0");
    harness.tap("workspace-tab-photos");
    assert_eq!(harness.text("workspace-selections"), "Tab changes: 1");
    harness.tap("workspace-tab-notes");
    assert_eq!(harness.text("workspace-selections"), "Tab changes: 2");
    harness.tap("show-catalog");
}

fn verify_collection_stories<const SERVER: bool>() {
    let mut harness = StoryHarness::new::<SERVER>();

    harness.tap("collection-long");
    assert_eq!(harness.text("collection-selection"), "No row selected");
    assert!(harness.find_id("collection-row-50").is_some());
    harness.tap("collection-row-50");
    assert_eq!(harness.text("collection-selection"), "Selected: Row 50");
    harness.tap("collection-first");
    assert!(harness.find_id("collection-row-1").is_some());
    assert_eq!(harness.text("collection-selection"), "Selected: Row 50");
    harness.tap("collection-reveal");
    assert!(harness.find_id("collection-row-50").is_some());
    harness.tap("collection-move");
    assert_eq!(harness.text("collection-selection"), "Selected: Row 51");
    harness.tap("show-catalog");

    harness.tap("collection-empty");
    assert_eq!(harness.text("collection-empty-message"), "No rows");
    assert_eq!(harness.text("collection-selection"), "No row selected");
    harness.tap("show-catalog");

    harness.tap("collection-insert");
    harness.tap("collection-row-50");
    assert_eq!(harness.text("collection-selection"), "Selected: Row 50");
    harness.tap("collection-insert-row");
    harness.tap("collection-first");
    assert!(harness.find_id("collection-inserted").is_some());
    harness.tap("collection-reveal");
    assert!(harness.find_id("collection-row-50").is_some());
    assert_eq!(harness.text("collection-selection"), "Selected: Row 50");
    harness.tap("show-catalog");
}

fn verify_visuals_stories<const SERVER: bool>() {
    let mut harness = StoryHarness::new::<SERVER>();

    harness.tap("visual-next-image");
    assert_eq!(harness.text("visual-position"), "Image 1 of 3");
    assert_eq!(
        harness.text("visual-description"),
        "Visits by day. Monday 4, Tuesday 7, Wednesday 5."
    );
    harness.tap("visual-change");
    assert_eq!(
        harness.text("visual-description"),
        "Visits by day. Monday 4, Tuesday 9, Wednesday 5."
    );
    harness.tap("visual-next");
    assert_eq!(harness.text("visual-position"), "Image 2 of 3");
    assert_eq!(
        harness.text("visual-description"),
        "A line chart that trends upward across five days."
    );
    harness.tap("visual-next");
    assert_eq!(harness.text("visual-position"), "Image 3 of 3");
    assert_eq!(
        harness.text("visual-description"),
        "Three stacked bars compare the two sources of visits."
    );
    harness.tap("visual-previous");
    assert_eq!(harness.text("visual-position"), "Image 2 of 3");
    harness.tap("show-catalog");

    harness.tap("visual-description");
    harness.tap("visual-next");
    assert_eq!(harness.text("visual-position"), "Image 2 of 3");
    assert_eq!(
        harness.text("visual-description"),
        "A line chart that trends upward across five days."
    );
    harness.tap("show-catalog");

    harness.tap("visual-recovery");
    harness.tap("visual-next");
    harness.tap("visual-next");
    assert_eq!(harness.text("visual-position"), "Image 3 of 3");
    harness.tap("show-catalog");
}

fn verify_interrupt_stories<const SERVER: bool>() {
    let mut harness = StoryHarness::new::<SERVER>();

    harness.tap("interrupt-draft");
    assert_eq!(harness.text("interrupt-status"), "Task in progress");
    assert_eq!(harness.text("interrupt-announcements"), "Task reports: 0");
    assert!(harness.find_id("interrupt-dialog").is_none());
    harness.tap("interrupt-open");
    assert!(harness.find_id("interrupt-dialog").is_some());
    harness.tap("interrupt-dismiss");
    assert!(harness.find_id("interrupt-dialog").is_none());
    assert_eq!(harness.text("interrupt-status"), "Task in progress");
    assert_eq!(harness.text("interrupt-announcements"), "Task reports: 0");
    harness.tap("show-catalog");

    harness.tap("interrupt-cancel-task");
    harness.tap("interrupt-open");
    assert!(harness.find_id("interrupt-dialog").is_some());
    harness.tap("interrupt-cancel-task");
    assert!(harness.find_id("interrupt-dialog").is_none());
    assert_eq!(harness.text("interrupt-status"), "Task cancelled");
    assert_eq!(harness.text("interrupt-announcements"), "Task reports: 1");
    harness.tap("show-catalog");

    harness.tap("interrupt-announcement");
    harness.tap("interrupt-open");
    harness.tap("interrupt-finish");
    assert_eq!(harness.text("interrupt-status"), "Task completed");
    assert_eq!(harness.text("interrupt-announcements"), "Task reports: 1");
    assert!(harness.find_id("interrupt-dialog").is_some());
    harness.tap("interrupt-dismiss");
    assert!(harness.find_id("interrupt-dialog").is_none());
    harness.tap("show-catalog");
}

fn verify_message_stories<const SERVER: bool>() {
    let mut harness = StoryHarness::new::<SERVER>();

    harness.tap("message-retry");
    assert_eq!(
        harness.text("message-attachment-status"),
        "Attachment failed"
    );
    assert_eq!(harness.text("message-retries"), "Retries accepted: 0");
    assert_eq!(
        harness.text("message-successes"),
        "Attachments completed: 0"
    );
    harness.tap("message-retry-attachment");
    assert_eq!(
        harness.text("message-attachment-status"),
        "One file attached"
    );
    assert_eq!(harness.text("message-retries"), "Retries accepted: 1");
    assert_eq!(
        harness.text("message-successes"),
        "Attachments completed: 1"
    );
    harness.submit("message-draft", "Keep my message draft");
    assert_eq!(
        harness.text("message-attachment-status"),
        "One file attached"
    );
    harness.tap("show-catalog");

    harness.tap("message-remove");
    harness.tap("message-remove-attachment");
    assert_eq!(harness.text("message-attachment-status"), "No attachment");
    assert!(harness.find_id("message-attachment").is_none());
    harness.tap("show-catalog");

    harness.tap("message-held-retry");
    harness.tap("message-retry-attachment");
    assert_eq!(
        harness.text("message-attachment-status"),
        "Retry in progress"
    );
    assert!(harness.find_id("message-complete-held").is_some());
    harness.tap("message-remove-attachment");
    assert_eq!(harness.text("message-attachment-status"), "No attachment");
    harness.tap("message-complete-held");
    assert_eq!(harness.text("message-attachment-status"), "No attachment");
    assert_eq!(
        harness.text("message-successes"),
        "Attachments completed: 0"
    );
    harness.tap("show-catalog");
}

struct MemoryDestination {
    buffer: Arc<Mutex<Vec<u8>>>,
}

struct SharedWriter {
    buffer: Arc<Mutex<Vec<u8>>>,
}

impl Write for SharedWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let mut guard = self.buffer.lock().expect("Lock export buffer");
        guard.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Destination for MemoryDestination {
    fn create(&self) -> io::Result<Box<dyn Write + Send>> {
        let mut guard = self.buffer.lock().expect("Lock export buffer");
        guard.clear();
        Ok(Box::new(SharedWriter {
            buffer: Arc::clone(&self.buffer),
        }))
    }
}

#[test]
fn catalog_stories_and_filters_work_local() {
    verify_catalog_stories_and_filters::<false>();
}

#[test]
fn catalog_stories_and_filters_work_server() {
    verify_catalog_stories_and_filters::<true>();
}

#[test]
fn language_stories_work_local() {
    verify_language_stories::<false>();
}

#[test]
fn language_stories_work_server() {
    verify_language_stories::<true>();
}

#[test]
fn settings_stories_work_local() {
    verify_settings_stories::<false>();
}

#[test]
fn settings_stories_work_server() {
    verify_settings_stories::<true>();
}

#[test]
fn order_stories_work_local() {
    verify_order_stories::<false>();
}

#[test]
fn order_stories_work_server() {
    verify_order_stories::<true>();
}

#[test]
fn workspace_stories_work_local() {
    verify_workspace_stories::<false>();
}

#[test]
fn workspace_stories_work_server() {
    verify_workspace_stories::<true>();
}

#[test]
fn collection_stories_work_local() {
    verify_collection_stories::<false>();
}

#[test]
fn collection_stories_work_server() {
    verify_collection_stories::<true>();
}

#[test]
fn visuals_stories_work_local() {
    verify_visuals_stories::<false>();
}

#[test]
fn visuals_stories_work_server() {
    verify_visuals_stories::<true>();
}

#[test]
fn interrupt_stories_work_local() {
    verify_interrupt_stories::<false>();
}

#[test]
fn interrupt_stories_work_server() {
    verify_interrupt_stories::<true>();
}

#[test]
fn message_stories_work_local() {
    verify_message_stories::<false>();
}

#[test]
fn message_stories_work_server() {
    verify_message_stories::<true>();
}

#[test]
fn table_export_streams_valid_csv_and_rejects_invalid_tokens() {
    let snapshot = Snapshot {
        rows: 100,
        extra: 4,
        descending: true,
        swapped: true,
        revision: 1,
    };
    assert_eq!(snapshot.columns(), TITLES.len() + 4);
    assert_eq!(snapshot.source(1), 2);
    assert_eq!(snapshot.source(2), 1);
    assert_eq!(snapshot.key(0), 100);
    assert_eq!(snapshot.position(100), 0);
    assert_eq!(Snapshot::title(0), "ID");
    assert_eq!(Snapshot::title(45), "Column 1");

    let buffer = Arc::new(Mutex::new(Vec::new()));
    let exporter = TableExport(Arc::new(MemoryDestination {
        buffer: Arc::clone(&buffer),
    }));

    let err = block_on_future_scoped(exporter.export("bad-token".to_owned()))
        .expect_err("Invalid export token must fail");
    assert_eq!(err, "Invalid stock export settings");

    block_on_future_scoped(exporter.export(snapshot.token()))
        .expect("Valid stock export snapshot must succeed");
    let csv = String::from_utf8(buffer.lock().expect("Lock CSV buffer").clone())
        .expect("CSV output is valid UTF-8");
    let mut lines = csv.lines();
    let header = lines.next().expect("CSV header line");
    assert!(header.starts_with("ID,Name,Market,Symbol,"));
    assert_eq!(lines.count(), 100);
    assert!(
        csv.contains("\"Oak, Inc.\""),
        "Commas in company names must be CSV-quoted"
    );
}

fn verify_mobile_navigation_history<const SERVER: bool>(platform: Platform) {
    let mut harness = StoryHarness::new_catalog::<SERVER>(platform);
    assert!(
        !harness.is_hidden("component-sidebar"),
        "Catalog sidebar starts visible"
    );

    // Step 1: Catalog -> Dialog component detail.
    harness.tap("Dialog");
    assert!(
        harness.is_hidden("component-sidebar"),
        "Component detail hides the catalog sidebar"
    );
    assert!(
        harness.find_id("panel-back").is_some(),
        "Component detail exposes panel-back"
    );
    assert!(
        harness.find_id("related-interrupt-draft").is_some(),
        "Dialog detail exposes its related story link"
    );

    // Step 2: Dialog component detail -> related story (interrupt-draft).
    harness.tap("related-interrupt-draft");
    assert!(
        harness.find_id("interrupt-case").is_some(),
        "Related story screen opens"
    );
    assert!(
        harness.find_id("show-catalog").is_some(),
        "Story screen exposes show-catalog back action"
    );

    // Step 3: Back from story pops to Dialog component detail, not root catalog.
    harness.tap("show-catalog");
    assert!(
        harness.is_hidden("component-sidebar"),
        "First back returns to component detail"
    );
    assert!(
        harness.find_id("panel-back").is_some(),
        "Returned component detail keeps panel-back"
    );
    assert!(
        harness.find_id("related-interrupt-draft").is_some(),
        "Returned component detail restores Dialog"
    );

    // Step 4: Back from Dialog component detail pops to root catalog.
    harness.tap("panel-back");
    assert!(
        !harness.is_hidden("component-sidebar"),
        "Second back returns to the component catalog"
    );
    assert_eq!(harness.text("catalog-section-title"), "Components");
}

#[test]
fn android_navigation_history_pops_story_then_component_then_catalog_local() {
    verify_mobile_navigation_history::<false>(Platform::Android);
}

#[test]
fn android_navigation_history_pops_story_then_component_then_catalog_server() {
    verify_mobile_navigation_history::<true>(Platform::Android);
}

#[test]
fn ios_navigation_history_pops_story_then_component_then_catalog_local() {
    verify_mobile_navigation_history::<false>(Platform::Ios);
}

#[test]
fn ios_navigation_history_pops_story_then_component_then_catalog_server() {
    verify_mobile_navigation_history::<true>(Platform::Ios);
}

#[test]
fn desktop_navigation_history_pops_previous_component_before_catalog() {
    let mut harness = StoryHarness::new_catalog::<true>(Platform::Desktop);
    harness.tap("gallery-side-Button");
    assert_eq!(harness.text("panel-status-name"), "Button");

    harness.tap("panel-side-Dialog");
    assert_eq!(harness.text("panel-status-name"), "Dialog");

    harness.tap("panel-back");
    assert_eq!(
        harness.text("panel-status-name"),
        "Button",
        "First back pops to the previous component"
    );

    harness.tap("panel-back");
    assert!(
        !harness.is_hidden("component-sidebar"),
        "Second back returns to the root catalog"
    );
}

#[test]
fn navigation_history_respects_configured_max_depth() {
    let ctx = foundation_core::env::host();
    ctx.store(explorer::document::NavigationConfig::default().with_max_history_depth(2));
    explorer::install(&ctx);
    let registry = explorer::registry::<false>().expect("Build Explorer action registry");
    let mut nodes = BTreeMap::new();
    nodes.insert(1, Node::default());
    let mut harness = StoryHarness {
        ctx,
        registry,
        nodes,
        platform: Platform::Desktop,
    };
    harness.run_request(
        "host:component_catalog",
        1,
        String::new(),
        RawInput::Text(String::new()),
        None,
    );

    // Push 3 transitions with max_history_depth = 2:
    // Catalog -> Button -> Dialog -> Alert
    // History keeps [Button, Dialog] (Catalog evicted).
    harness.tap("gallery-side-Button");
    harness.tap("panel-side-Dialog");
    harness.tap("panel-side-Alert");
    assert_eq!(harness.text("panel-status-name"), "Alert");

    harness.tap("panel-back");
    assert_eq!(harness.text("panel-status-name"), "Dialog");

    harness.tap("panel-back");
    assert_eq!(harness.text("panel-status-name"), "Button");

    // Next back has empty history and falls back cleanly to catalog.
    harness.tap("panel-back");
    assert!(!harness.is_hidden("component-sidebar"));
}
