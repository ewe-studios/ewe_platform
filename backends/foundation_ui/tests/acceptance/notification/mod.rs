//! Verify `Notification`, `NotificationItem`, `NotificationKind`, and Explorer flows.

use foundation_ui::components::{
    overlays::{
        Notification, NotificationIcons, NotificationItem, NotificationKind, NotificationPlacement,
    },
    Button,
};
use foundation_ui_traits::{Html, HtmlTag};

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_by_id(child, id))
}

fn has_class(node: &Html, expected: &str) -> bool {
    attr(node, "class").is_some_and(|classes| classes.split_whitespace().any(|c| c == expected))
}

fn collect_text(node: &Html, out: &mut String) {
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        collect_text(child, out);
    }
}

fn text_by_id(root: &Html, id: &str) -> String {
    let node = find_by_id(root, id).unwrap_or_else(|| panic!("Missing node with id {id:?}"));
    let mut out = String::new();
    collect_text(node, &mut out);
    out
}

#[test]
fn notification_kinds_icons_titles_messages_actions_and_close_controls_render() {
    assert_eq!(NotificationKind::default(), NotificationKind::Plain);
    let default_icons = NotificationIcons::default();
    assert_eq!(default_icons.info.as_ref(), "/explorer-media/info.svg");
    assert_eq!(
        default_icons.success.as_ref(),
        "/explorer-media/circle-check.svg"
    );
    assert_eq!(
        default_icons.warning.as_ref(),
        "/explorer-media/triangle-alert.svg"
    );
    assert_eq!(default_icons.error.as_ref(), "/explorer-media/circle-x.svg");
    assert_eq!(default_icons.close.as_ref(), "/explorer-media/close.svg");

    let custom_icons = NotificationIcons::from_root("/assets/icons/");
    assert_eq!(custom_icons.info.as_ref(), "/assets/icons/info.svg");
    assert_eq!(custom_icons.close.as_ref(), "/assets/icons/close.svg");

    let mut stack = Notification::new("notice-group");
    assert_eq!(stack.placement(), NotificationPlacement::TopRight);
    assert_eq!(stack.max_items(), 10);

    // Plain notice renders no leading icon.
    let plain = NotificationItem::new("plain-1", NotificationKind::Plain)
        .with_message("Plain update")
        .with_close_action("host:dismiss", "plain-1");
    assert_eq!(plain.key(), "plain-1");
    assert_eq!(plain.kind(), NotificationKind::Plain);
    stack.upsert_item(plain);

    let plain_tree = stack.render_stacks();
    let plain_card = find_by_id(&plain_tree, "plain-1").expect("Plain card renders");
    assert!(has_class(plain_card, "notification-plain"));
    assert!(has_class(plain_card, "notification-depth-0"));
    assert!(has_class(plain_card, "toast-auto-ms-5000"));
    assert!(find_by_id(plain_card, "plain-1-icon").is_none());
    assert_eq!(text_by_id(plain_card, "plain-1-message"), "Plain update");
    assert!(find_by_id(plain_card, "plain-1-close").is_some());
    assert!(find_by_id(plain_card, "plain-1-expire").is_some());
    assert!(stack.dismiss("plain-1"));

    // All four semantic kinds mount matching classes and icons.
    let cases = [
        (
            "info-1",
            NotificationKind::Info,
            "notification-info",
            "notification-icon-info",
            "/assets/icons/info.svg",
            "Info Title",
            "Info detail",
        ),
        (
            "success-1",
            NotificationKind::Success,
            "notification-success",
            "notification-icon-success",
            "/assets/icons/circle-check.svg",
            "Success Title",
            "Success detail",
        ),
        (
            "warning-1",
            NotificationKind::Warning,
            "notification-warning",
            "notification-icon-warning",
            "/assets/icons/triangle-alert.svg",
            "Warning Title",
            "Warning detail",
        ),
        (
            "error-1",
            NotificationKind::Error,
            "notification-error",
            "notification-icon-error",
            "/assets/icons/circle-x.svg",
            "Error Title",
            "Error detail",
        ),
    ];

    for (key, kind, card_class, icon_class, icon_src, title, msg) in cases {
        let mut single = Notification::new("kind-group");
        let retry = Button::new(format!("{key}-retry"), "Retry", "host:retry")
            .with_value(key)
            .with_action_state();
        let item = NotificationItem::new(key, kind)
            .with_title(title)
            .with_message(msg)
            .with_icons(custom_icons.clone())
            .with_action(retry)
            .with_click_action("host:body", format!("body:{key}"))
            .with_close_action("host:close", format!("close:{key}"));
        single.upsert_item(item);

        let tree = single.render_stacks();
        let card = find_by_id(&tree, key).expect("Semantic card renders");
        assert!(has_class(card, "notification-card"));
        assert!(has_class(card, card_class));
        assert!(has_class(card, "pressable"));
        assert!(has_class(card, "notification-clickable"));
        assert_eq!(attr(card, "ewe:on:tap"), Some("host:body"));
        assert_eq!(attr(card, "value"), Some(format!("body:{key}").as_str()));

        let icon = find_by_id(card, &format!("{key}-icon")).expect("Semantic icon renders");
        assert!(has_class(icon, icon_class));
        assert_eq!(attr(icon, "source"), Some(icon_src));
        assert_eq!(attr(icon, "width"), Some("16"));
        assert_eq!(attr(icon, "height"), Some("16"));

        assert_eq!(text_by_id(card, &format!("{key}-title")), title);
        assert_eq!(text_by_id(card, &format!("{key}-message")), msg);

        let inline_action =
            find_by_id(card, &format!("{key}-retry")).expect("Inline action button renders");
        assert!(has_class(inline_action, "notification-inline-action"));
        assert_eq!(attr(inline_action, "ewe:on:tap"), Some("host:retry"));

        let close_btn = find_by_id(card, &format!("{key}-close")).expect("Close button renders");
        assert!(has_class(close_btn, "notification-close"));
        assert!(has_class(close_btn, "hover-only"));
        assert_eq!(attr(close_btn, "ewe:on:tap"), Some("host:close"));
        assert_eq!(
            attr(close_btn, "value"),
            Some(format!("close:{key}").as_str())
        );
        let close_icon =
            find_by_id(card, &format!("{key}-close-icon")).expect("Close icon renders");
        assert_eq!(attr(close_icon, "source"), Some("/assets/icons/close.svg"));
    }

    // Custom content replaces title and message and omits the leading icon.
    let custom_node = Html::view_element(
        "Text",
        vec![("id".into(), "custom-body-text".into())],
        false,
    );
    let mut custom_stack = Notification::new("custom-group");
    custom_stack.upsert_item(
        NotificationItem::new("custom-1", NotificationKind::Info)
            .with_title("Ignored")
            .with_message("Ignored")
            .with_custom_content(custom_node),
    );
    let custom_tree = custom_stack.render_stacks();
    assert!(find_by_id(&custom_tree, "custom-1-icon").is_none());
    assert!(find_by_id(&custom_tree, "custom-1-title").is_none());
    assert!(find_by_id(&custom_tree, "custom-1-message").is_none());
    assert!(find_by_id(&custom_tree, "custom-body-text").is_some());
}

#[test]
fn notification_timeout_config_manual_dismiss_stacking_queueing_and_placements() {
    // Clamping zero max_items keeps at least one visible slot.
    let mut stack = Notification::new("queue-group")
        .with_placement(NotificationPlacement::TopRight)
        .with_max_items(0);
    assert_eq!(stack.max_items(), 1);
    stack.set_max_items(0);
    assert_eq!(stack.max_items(), 1);
    stack.set_max_items(3);
    assert_eq!(stack.max_items(), 3);

    // Custom timeout emits matching class and synthetic expire button; None omits both.
    stack.upsert_item(
        NotificationItem::new("timed-1", NotificationKind::Info)
            .with_auto_dismiss_ms(Some(2_500))
            .with_close_action("host:dismiss", "timed-1"),
    );
    stack.upsert_item(
        NotificationItem::new("persistent-1", NotificationKind::Warning)
            .with_auto_dismiss_ms(None)
            .with_close_action("host:dismiss", "persistent-1"),
    );
    stack.upsert_item(
        NotificationItem::new("manual-1", NotificationKind::Error)
            .with_auto_dismiss_ms(Some(3_000))
            .with_manual(true)
            .with_close_action("host:dismiss", "manual-1"),
    );
    stack.upsert_item(
        NotificationItem::new("fourth-1", NotificationKind::Success)
            .with_explicit_key(true)
            .with_close_action("host:dismiss", "fourth-1"),
    );

    // Visible items return newest first and drop oldest beyond max_items (timed-1).
    let visible: Vec<&str> = stack
        .visible_items()
        .into_iter()
        .map(NotificationItem::key)
        .collect();
    assert_eq!(visible, ["fourth-1", "manual-1", "persistent-1"]);

    let tree = stack.render_stacks();
    assert!(find_by_id(&tree, "timed-1").is_none());
    let depth0 = find_by_id(&tree, "fourth-1").expect("Newest item renders");
    let depth1 = find_by_id(&tree, "manual-1").expect("Second item renders");
    let depth2 = find_by_id(&tree, "persistent-1").expect("Third item renders");
    assert!(has_class(depth0, "notification-depth-0"));
    assert!(has_class(depth1, "notification-depth-1"));
    assert!(has_class(depth2, "notification-depth-2"));

    // Manual item suppresses auto-dismiss even if timeout was set prior to with_manual(true).
    assert!(find_by_id(depth1, "manual-1-expire").is_none());
    assert!(find_by_id(depth2, "persistent-1-expire").is_none());
    assert!(find_by_id(depth0, "fourth-1-expire").is_some());
    assert!(has_class(depth0, "toast-auto-ms-5000"));

    // Explicit-key Success survives replace_by_kind for unkeyed Success.
    assert!(!stack.replace_by_kind(
        NotificationItem::new("unkeyed-success", NotificationKind::Success).with_message("Unkeyed"),
    ));
    assert!(stack.has_item("fourth-1"));
    assert!(stack.has_item("unkeyed-success"));

    // Repeating replace_by_kind replaces only unkeyed Success.
    assert!(stack.replace_by_kind(
        NotificationItem::new("unkeyed-success-2", NotificationKind::Success)
            .with_message("Replaced"),
    ));
    assert!(stack.has_item("fourth-1"));
    assert!(!stack.has_item("unkeyed-success"));
    assert!(stack.has_item("unkeyed-success-2"));

    // Repeating upsert_item returns true and moves the item to newest.
    assert!(stack.upsert_item(
        NotificationItem::new("persistent-1", NotificationKind::Warning)
            .with_auto_dismiss_ms(None)
            .with_close_action("host:dismiss", "persistent-1"),
    ));
    assert_eq!(stack.visible_items()[0].key(), "persistent-1");

    // dismiss_manual clears only manual items and leaves persistent items untouched.
    assert_eq!(stack.dismiss_manual(), 1);
    assert!(!stack.has_item("manual-1"));
    assert!(stack.has_item("persistent-1"));

    // All eight placements map to matching stack container ids and classes.
    let placements = [
        (NotificationPlacement::TopLeft, "top-left", "toast-top-left"),
        (
            NotificationPlacement::TopCenter,
            "top-center",
            "toast-top-center",
        ),
        (
            NotificationPlacement::TopRight,
            "top-right",
            "toast-top-right",
        ),
        (
            NotificationPlacement::LeftCenter,
            "left-center",
            "toast-left-center",
        ),
        (
            NotificationPlacement::RightCenter,
            "right-center",
            "toast-right-center",
        ),
        (
            NotificationPlacement::BottomLeft,
            "bottom-left",
            "toast-bottom-left",
        ),
        (
            NotificationPlacement::BottomCenter,
            "bottom-center",
            "toast-bottom-center",
        ),
        (
            NotificationPlacement::BottomRight,
            "bottom-right",
            "toast-bottom-right",
        ),
    ];
    let mut placement_stack = Notification::new("edge-group");
    for (edge, token, _) in placements {
        placement_stack.upsert_item(
            NotificationItem::new(format!("edge-{token}"), NotificationKind::Info)
                .with_placement(edge),
        );
    }
    let placement_tree = placement_stack.render_stacks();
    for (_, token, class) in placements {
        let edge_container = find_by_id(&placement_tree, &format!("edge-group-{token}"))
            .expect("Placement stack renders");
        assert!(has_class(edge_container, class));
    }
    placement_stack.set_placement(NotificationPlacement::BottomLeft);
    assert_eq!(
        placement_stack.placement(),
        NotificationPlacement::BottomLeft
    );

    // Simple push/render/dismiss group prevents duplicate keys and removes on dismiss.
    let mut simple = Notification::new("simple-group");
    assert!(simple.push("sync", "Syncing"));
    assert!(!simple.push("sync", "Syncing"));
    let simple_tree = simple.render();
    assert_eq!(simple_tree.tag, Some(HtmlTag::from_name("Stack")));
    assert!(find_by_id(&simple_tree, "sync").is_some());
    assert!(simple.dismiss("sync"));
    assert!(!simple.dismiss("sync"));
    assert!(find_by_id(&simple.render(), "sync").is_none());
}

#[cfg(feature = "stories")]
mod explorer_stories {
    use std::{collections::BTreeMap, sync::Arc};

    use foundation_context::{
        env::{EntropySourceExt, Env},
        Ctx,
    };
    use foundation_core::valtron::block_on_future_scoped;
    use foundation_ui::stories::explorer;
    use foundation_ui_runtime::{
        action::{
            prepare_messages, ActionRef, ActionRegistry, Context, RawInput, RawInteraction, Surface,
        },
        state::{install_state_signer, verify_state, HmacStateSigner, StateConfig},
    };
    use foundation_ui_wire::{
        MessageT, MountSurface, NodeKind, PlacementKind, Platform, PropId, PropValueT,
        SelectorKind, UiOperationT,
    };

    #[derive(Default)]
    struct Node {
        #[allow(dead_code)]
        kind: NodeKind,
        text: Option<String>,
        props: BTreeMap<PropId, String>,
        actions: BTreeMap<String, String>,
        children: Vec<u32>,
        parent: Option<u32>,
        state: Option<Vec<u8>>,
    }

    struct ExplorerHarness {
        ctx: Ctx,
        registry: ActionRegistry,
        nodes: BTreeMap<u32, Node>,
    }

    impl ExplorerHarness {
        fn new<const SERVER: bool>() -> Self {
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
            nodes.insert(
                1,
                Node {
                    kind: NodeKind::STACK,
                    ..Node::default()
                },
            );
            let mut harness = Self {
                ctx,
                registry,
                nodes,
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
            harness.tap("gallery-side-Notification");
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

        fn has(&self, id: &str) -> bool {
            self.find_id(id).is_some()
        }

        fn prop(&self, id: &str, prop: PropId) -> Option<&str> {
            self.node(id).props.get(&prop).map(String::as_str)
        }

        fn has_class(&self, id: &str, class: &str) -> bool {
            self.prop(id, PropId::UTILITY_CLASSES)
                .is_some_and(|classes| classes.split_whitespace().any(|token| token == class))
        }

        fn text(&self, id: &str) -> Option<&str> {
            self.node(id).text.as_deref()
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
            let state = self.state_for_node(node_id);
            let input_value = self.nodes[&node_id]
                .props
                .get(&PropId::VALUE)
                .cloned()
                .map_or(RawInput::Missing, RawInput::Text);
            self.run_request(&action, node_id, "tap".to_owned(), input_value, state);
        }

        fn run_request(
            &mut self,
            action: &str,
            root_node: u32,
            event_name: String,
            input_value: RawInput,
            state: Option<Vec<u8>>,
        ) {
            let parsed =
                ActionRef::parse(action).unwrap_or_else(|err| panic!("Parse {action}: {err}"));
            let entry = self
                .registry
                .get(parsed.origin, parsed.name, Surface::Native)
                .unwrap_or_else(|err| panic!("Lookup {action}: {err}"));
            let state_body = if entry.requires_state() {
                state
                    .as_deref()
                    .map(|signed| verify_state(&self.ctx, signed))
                    .transpose()
                    .unwrap_or_else(|err| panic!("Verify state for {action}: {err}"))
            } else {
                None
            };
            let call = Context::for_action_on_platform(
                self.ctx.clone(),
                MountSurface::Native,
                Platform::Desktop,
                Some(root_node),
            );
            let event = RawInteraction {
                node_id: root_node,
                event_name,
                input_value,
                state_body,
            };
            block_on_future_scoped(entry.call_raw(&call, event))
                .unwrap_or_else(|err| panic!("Invoke {action}: {err}"));
            let items = call.into_receiver().drain();
            let messages = prepare_messages(&self.ctx, items)
                .unwrap_or_else(|err| panic!("Prepare messages for {action}: {err}"));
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
                    self.nodes.insert(
                        v.node_id,
                        Node {
                            kind: v.kind,
                            ..Node::default()
                        },
                    );
                }
                UiOperationT::SetText(v) => {
                    if let Some(node) = self.nodes.get_mut(&v.node_id) {
                        node.text = v.text;
                    }
                }
                UiOperationT::SetProp(v) => {
                    if let Some(node) = self.nodes.get_mut(&v.node_id) {
                        match &v.value {
                            PropValueT::Text(text) => {
                                if let Some(text) = &text.v {
                                    node.props.insert(v.prop, text.clone());
                                }
                            }
                            PropValueT::Bool(flag) => {
                                node.props.insert(v.prop, flag.v.to_string());
                            }
                            _ => {}
                        }
                    }
                }
                UiOperationT::AppendChild(v) => {
                    if let Some(child) = self.nodes.get_mut(&v.child_id) {
                        child.parent = Some(v.parent_id);
                    }
                    if let Some(parent) = self.nodes.get_mut(&v.parent_id) {
                        parent.children.push(v.child_id);
                    }
                }
                UiOperationT::InsertBefore(v) => {
                    if let Some(child) = self.nodes.get_mut(&v.child_id) {
                        child.parent = Some(v.parent_id);
                    }
                    if let Some(parent) = self.nodes.get_mut(&v.parent_id) {
                        let pos = parent
                            .children
                            .iter()
                            .position(|&c| c == v.before_id)
                            .unwrap_or(parent.children.len());
                        parent.children.insert(pos, v.child_id);
                    }
                }
                UiOperationT::Remove(v) => self.remove_subtree(v.node_id),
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
                        Some(SelectorKind::NodeId) => {
                            place.target.as_ref().map_or(1, |t| t.node_id)
                        }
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

    #[test]
    fn explorer_notification_covers_all_eleven_sections_and_callbacks_in_both_modes() {
        for server in [false, true] {
            let mut app = if server {
                ExplorerHarness::new::<true>()
            } else {
                ExplorerHarness::new::<false>()
            };

            assert_eq!(app.text("panel-title"), Some("Notification"));
            assert_eq!(app.text("notif-placement-btn"), Some("Placement: TopRight"));
            assert_eq!(app.text("notif-max-btn"), Some("Max items: 10"));

            for index in 1..=11 {
                assert!(app.has(&format!("notif-heading-{index}")));
                assert!(app.has(&format!("notif-caption-{index}")));
                assert!(app.has(&format!("notif-frame-{index}")));
            }

            // Default and semantic types trigger cards and dismiss via close or expire callbacks.
            app.tap("notif-default");
            assert_eq!(
                app.text("notif-default-1-message"),
                Some("This is a notification.")
            );
            assert!(!app.has("notif-default-1-icon"));
            assert!(!app.has("notif-default-1-title"));
            app.tap("notif-default-1-expire");
            assert!(!app.has("notif-default-1"));

            for (btn, card_id, icon_class, msg) in [
                (
                    "notif-type-info",
                    "notif-info-2",
                    "notification-icon-info",
                    "You have been saved file successfully.",
                ),
                (
                    "notif-type-success",
                    "notif-success-3",
                    "notification-icon-success",
                    "We have received your payment successfully.",
                ),
                (
                    "notif-type-warning",
                    "notif-warning-4",
                    "notification-icon-warning",
                    "The network is not stable, please check your connection.",
                ),
                (
                    "notif-type-error",
                    "notif-error-5",
                    "notification-icon-error",
                    "There have some error occurred. Please try again later.",
                ),
            ] {
                app.tap(btn);
                assert_eq!(app.text(&format!("{card_id}-message")), Some(msg));
                assert!(app.has_class(&format!("{card_id}-icon"), icon_class));
                app.tap(&format!("{card_id}-close"));
                assert!(!app.has(card_id));
            }

            // Titled semantic cards mount title and message.
            for (btn, card_id, title) in [
                ("notif-titled-info", "notif-t-info-6", "All changes saved"),
                (
                    "notif-titled-success",
                    "notif-t-success-7",
                    "Payment received",
                ),
                (
                    "notif-titled-warning",
                    "notif-t-warning-8",
                    "Connection unstable",
                ),
                ("notif-titled-error", "notif-t-error-9", "Request failed"),
            ] {
                app.tap(btn);
                assert_eq!(app.text(&format!("{card_id}-title")), Some(title));
                app.tap(&format!("{card_id}-close"));
                assert!(!app.has(card_id));
            }

            // Unique and keyed notifications interact with max_items limit.
            app.tap("notif-unique");
            assert!(app.has("notif-unique-card"));
            app.tap("notif-keyed-a");
            app.tap("notif-keyed-b");
            assert!(app.has("notif-key-a"));
            assert!(app.has("notif-key-b"));

            app.tap("notif-max-btn");
            assert!(app.has("notif-max-menu"));
            app.tap("notif-menu-max-1");
            assert!(!app.has("notif-max-menu"));
            assert_eq!(app.text("notif-max-btn"), Some("Max items: 1"));
            assert!(app.has("notif-key-b"));
            assert!(!app.has("notif-key-a"));

            app.tap("notif-max-btn");
            app.tap("notif-menu-max-10");
            assert_eq!(app.text("notif-max-btn"), Some("Max items: 10"));
            assert!(app.has("notif-key-a"));
            assert!(app.has("notif-key-b"));
            app.tap("notif-unique-card-close");
            app.tap("notif-key-a-close");
            app.tap("notif-key-b-close");

            // Inline action and lifecycle callbacks work independently.
            app.tap("notif-action");
            assert_eq!(app.text("notif-inline-retry"), Some("Retry"));
            app.tap("notif-inline-retry");
            assert!(!app.has("notif-action-10"));

            app.tap("notif-lifecycle");
            assert_eq!(
                app.text("notif-lifecycle-card-title"),
                Some("on_click vs on_close")
            );
            assert!(!app.has("notif-lifecycle-card-expire"));
            app.tap("notif-lifecycle-card");
            assert!(!app.has("notif-lifecycle-card"));

            app.tap("notif-lifecycle");
            app.tap("notif-lifecycle-card-close");
            assert!(!app.has("notif-lifecycle-card"));

            // Toolbar placement menu and per-notification placement override work.
            app.tap("notif-override-bottom-left");
            assert!(app.has("notif-stack-root-bottom-left"));
            assert_eq!(app.text("notif-placement-btn"), Some("Placement: TopRight"));
            app.tap("notif-override-11-close");

            app.tap("notif-placement-btn");
            assert!(app.has("notif-placement-menu"));
            app.tap("notif-menu-place-bottom-center");
            assert!(!app.has("notif-placement-menu"));
            assert_eq!(
                app.text("notif-placement-btn"),
                Some("Placement: BottomCenter")
            );
            app.tap("notif-default");
            assert!(app.has("notif-stack-root-bottom-center"));
            app.tap("notif-default-12-close");

            app.tap("notif-placement-btn");
            app.tap("notif-menu-place-top-right");

            // System delivery, custom link, and manual close behave as specified.
            app.tap("notif-sys-only");
            assert!(app.has("notif-system-delivery-1"));
            assert!(!app.has("notif-stack-root-top-right"));

            app.tap("notif-sys-both");
            assert!(app.has("notif-system-delivery-2"));
            assert_eq!(app.text("notif-sys-both-13-title"), Some("Build finished"));
            app.tap("notif-sys-both-13-close");

            app.tap("notif-custom");
            assert_eq!(
                app.text("notif-custom-intro"),
                Some("This is a custom notification.")
            );
            assert!(!app.has("notif-custom-14-icon"));
            app.tap("notification-custom-link");
            app.tap("notif-custom-14-close");

            app.tap("notif-lifecycle");
            app.tap("notif-manual-show");
            assert!(app.has("notif-manual-15"));
            assert!(app.has("notif-lifecycle-card"));
            app.tap("notif-manual-dismiss-all");
            assert!(!app.has("notif-manual-15"));
            assert!(app.has("notif-lifecycle-card"));
            app.tap("notif-lifecycle-card-close");
        }
    }
}
