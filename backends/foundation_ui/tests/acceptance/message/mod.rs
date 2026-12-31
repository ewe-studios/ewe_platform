//! Verify `Message`, `Bubble`, `MessageStyle`, `BubbleGroupPosition`, and `Clipboard` contracts.

use foundation_ui::components::{
    messages::{
        Bubble, BubbleAlignment, BubbleGroupPosition, BubbleReactionEdge, Clipboard, Message,
        MessageStyle, CLIPBOARD_VALUE_CLASS,
    },
    Button,
};
use foundation_ui_traits::Html;

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    let matches_id = node
        .attributes
        .iter()
        .any(|(key, value)| key.name() == Some("id") && value.as_ref() == id);
    if matches_id {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_by_id(child, id))
}

fn has_class(node: &Html, expected: &str) -> bool {
    node.attributes.iter().any(|(key, value)| {
        key.name() == Some("class") && value.as_ref().split_whitespace().any(|c| c == expected)
    })
}

fn attr_value<'a>(node: &'a Html, name: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(key, _)| key.name() == Some(name))
        .map(|(_, value)| value.as_ref())
}

fn collect_text(node: &Html, out: &mut String) {
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        collect_text(child, out);
    }
}

#[test]
fn message_styles_apply_expected_container_and_bubble_tokens() {
    let cases = [
        (
            MessageStyle::Standard,
            BubbleAlignment::Incoming,
            BubbleGroupPosition::Single,
            None,
            None,
            None,
        ),
        (
            MessageStyle::Standard,
            BubbleAlignment::Outgoing,
            BubbleGroupPosition::Last,
            None,
            None,
            None,
        ),
        (
            MessageStyle::IMessage,
            BubbleAlignment::Incoming,
            BubbleGroupPosition::First,
            Some("msg-style-imessage"),
            Some("bubble-imessage-in"),
            Some("bubble-imessage-in-first"),
        ),
        (
            MessageStyle::IMessage,
            BubbleAlignment::Incoming,
            BubbleGroupPosition::Middle,
            Some("msg-style-imessage"),
            Some("bubble-imessage-in"),
            Some("bubble-imessage-in-middle"),
        ),
        (
            MessageStyle::IMessage,
            BubbleAlignment::Incoming,
            BubbleGroupPosition::Last,
            Some("msg-style-imessage"),
            Some("bubble-imessage-in"),
            Some("bubble-imessage-in-last"),
        ),
        (
            MessageStyle::IMessage,
            BubbleAlignment::Outgoing,
            BubbleGroupPosition::Single,
            Some("msg-style-imessage"),
            Some("bubble-imessage-out"),
            Some("bubble-imessage-out-single"),
        ),
        (
            MessageStyle::IMessage,
            BubbleAlignment::Outgoing,
            BubbleGroupPosition::Last,
            Some("msg-style-imessage"),
            Some("bubble-imessage-out"),
            Some("bubble-imessage-out-last"),
        ),
        (
            MessageStyle::AndroidMessages,
            BubbleAlignment::Incoming,
            BubbleGroupPosition::First,
            Some("msg-style-m3"),
            Some("bubble-m3-in"),
            Some("bubble-m3-in-first"),
        ),
        (
            MessageStyle::AndroidMessages,
            BubbleAlignment::Incoming,
            BubbleGroupPosition::Middle,
            Some("msg-style-m3"),
            Some("bubble-m3-in"),
            Some("bubble-m3-in-middle"),
        ),
        (
            MessageStyle::AndroidMessages,
            BubbleAlignment::Incoming,
            BubbleGroupPosition::Last,
            Some("msg-style-m3"),
            Some("bubble-m3-in"),
            Some("bubble-m3-in-last"),
        ),
        (
            MessageStyle::AndroidMessages,
            BubbleAlignment::Outgoing,
            BubbleGroupPosition::Single,
            Some("msg-style-m3"),
            Some("bubble-m3-out"),
            Some("bubble-m3-out-single"),
        ),
        (
            MessageStyle::AndroidMessages,
            BubbleAlignment::Outgoing,
            BubbleGroupPosition::Middle,
            Some("msg-style-m3"),
            Some("bubble-m3-out"),
            Some("bubble-m3-out-middle"),
        ),
    ];

    for (idx, (style, alignment, position, msg_class, bubble_class, corner_class)) in
        cases.into_iter().enumerate()
    {
        let bubble = Bubble::new(format!("b-{idx}"), "Hello")
            .with_alignment(alignment)
            .with_style(style)
            .with_group_position(position)
            .render();
        let rendered = Message::new(format!("m-{idx}"), "Sender")
            .with_alignment(alignment)
            .with_style(style)
            .with_bubble(bubble)
            .render();

        let expected_align = match alignment {
            BubbleAlignment::Incoming => "start",
            BubbleAlignment::Outgoing => "end",
        };
        assert_eq!(attr_value(&rendered, "align"), Some(expected_align));
        if let Some(expected) = msg_class {
            assert!(has_class(&rendered, expected), "Missing {expected}");
        }

        let bubble_node = find_by_id(&rendered, &format!("b-{idx}")).expect("Bubble must exist");
        assert_eq!(
            has_class(bubble_node, "bubble-out"),
            alignment == BubbleAlignment::Outgoing
        );
        if let Some(expected) = bubble_class {
            assert!(
                has_class(bubble_node, "bubble-surface"),
                "Styled bubble must include bubble-surface"
            );
            assert!(has_class(bubble_node, expected), "Missing {expected}");
        }
        if let Some(expected) = corner_class {
            assert!(has_class(bubble_node, expected), "Missing {expected}");
        }
    }
}

#[test]
fn message_structured_slots_preserve_avatar_header_bubbles_actions_and_footer() {
    let avatar = Html::view_element("Stack", vec![("id".into(), "av-1".into())], false);
    let header = Html::view_element("Text", vec![("id".into(), "hdr-1".into())], false);
    let action = Button::passive("act-copy", "Copy").render(true);
    let footer = Html::view_element("Text", vec![("id".into(), "ftr-1".into())], false);

    let msg = Message::new("msg-full", "Alice")
        .with_alignment(BubbleAlignment::Incoming)
        .with_avatar(avatar)
        .with_header(header)
        .with_bubble_gap("16")
        .with_bubble(Bubble::new("b-1", "First").class("bubble-surface").render())
        .with_bubble(
            Bubble::new("b-2", "Second")
                .class("bubble-surface")
                .render(),
        )
        .with_action(action)
        .with_footer(footer)
        .render();

    assert!(has_class(&msg, "msg-row"));
    assert!(has_class(&msg, "msg-in"));
    assert!(find_by_id(&msg, "av-1").is_some());
    assert!(find_by_id(&msg, "hdr-1").is_some());
    assert!(find_by_id(&msg, "b-1-text").is_some());
    assert!(find_by_id(&msg, "b-2-text").is_some());
    assert!(find_by_id(&msg, "act-copy").is_some());
    assert!(find_by_id(&msg, "ftr-1").is_some());

    let spacer_msg = Message::new("msg-spacer", "")
        .with_alignment(BubbleAlignment::Incoming)
        .with_empty_avatar("av-spacer", "msg-avatar-spacer")
        .without_header()
        .with_bubble(Bubble::new("b-3", "Follow-up").render())
        .render();
    let spacer = find_by_id(&spacer_msg, "av-spacer").expect("Empty avatar spacer must exist");
    assert!(has_class(spacer, "msg-avatar-spacer"));

    let grouped = Message::group("grp-1", "4", [msg, spacer_msg]);
    assert!(has_class(&grouped, "msg-group"));
    assert_eq!(attr_value(&grouped, "spacing"), Some("4"));
    assert_eq!(grouped.children.len(), 2);
}

#[test]
fn bubble_reactions_disclosure_and_clipboard_contracts() {
    let like = Button::passive("react-like", "Like")
        .with_face("👍 2")
        .render(true);
    let top_pill = Bubble::reaction_pill(BubbleReactionEdge::Top, like.clone());
    assert!(has_class(&top_pill, "bubble-pill"));
    assert!(has_class(&top_pill, "bubble-top"));

    let bottom_tip = Bubble::reaction_tooltip(
        "react-pill",
        "react-tip",
        "Like this response",
        BubbleReactionEdge::Bottom,
        like,
    );
    assert!(has_class(&bottom_tip, "bubble-bottom"));
    assert!(find_by_id(&bottom_tip, "react-pill").is_some());

    let bar = Bubble::reaction_bar("react-bar", "8", [top_pill]);
    assert!(has_class(&bar, "bubble-reactions"));
    assert_eq!(attr_value(&bar, "axis"), Some("horizontal"));

    let collapsed = Bubble::disclosure(
        "disc-1",
        "disc-panel",
        Html::text("Summary"),
        Button::new("disc-toggle", "Show details", "toggle-disc"),
        Html::text("Show details"),
        vec![Html::text("Hidden detail")],
        false,
    )
    .render();
    let mut collapsed_text = String::new();
    collect_text(&collapsed, &mut collapsed_text);
    assert!(collapsed_text.contains("Summary"));

    let clipboard = Clipboard::new("copy-msg", "Copy message", "copy-action");
    let copy_btn = clipboard.render("Exact copied body");
    assert!(has_class(&copy_btn, CLIPBOARD_VALUE_CLASS));
    assert_eq!(attr_value(&copy_btn, "value"), Some("Exact copied body"));
    let mut captured = String::new();
    clipboard.copy("Exact copied body", |value| captured.push_str(value));
    assert_eq!(captured, "Exact copied body");
}

#[cfg(feature = "stories")]
mod explorer_retry {
    use std::collections::BTreeMap;
    use std::sync::Arc;

    use foundation_context::{
        env::{EntropySourceExt, Env},
        Ctx,
    };
    use foundation_core::valtron::block_on_future_scoped;
    use foundation_ui::{components::Button, stories::explorer};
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
        kind: NodeKind,
        text: Option<String>,
        props: BTreeMap<PropId, String>,
        actions: BTreeMap<String, String>,
        children: Vec<u32>,
        parent: Option<u32>,
        state: Option<Vec<u8>>,
    }

    struct MessageExplorerHarness {
        ctx: Ctx,
        registry: ActionRegistry,
        nodes: BTreeMap<u32, Node>,
    }

    impl MessageExplorerHarness {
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

        fn has_class(&self, id: &str, expected: &str) -> bool {
            self.node(id)
                .props
                .get(&PropId::UTILITY_CLASSES)
                .is_some_and(|classes| classes.split_whitespace().any(|class| class == expected))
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

    fn prop_value_text(value: &PropValueT) -> Option<String> {
        match value {
            PropValueT::Text(v) => v.v.clone(),
            PropValueT::Bool(v) => Some(v.v.to_string()),
            _ => None,
        }
    }

    fn verify_message_retry<const SERVER: bool>() {
        let mut harness = MessageExplorerHarness::new::<SERVER>();
        harness.tap("Message");

        assert_eq!(harness.text("msg-failed-status"), "Failed to send");
        assert_eq!(harness.text("msg-action-retry"), "Retry");
        assert_eq!(harness.node("msg-action-retry").kind, NodeKind::BUTTON);
        assert!(
            harness.node("msg-action-retry").actions.contains_key("TAP"),
            "msg-action-retry must bind a TAP action"
        );
        assert!(
            !harness.has_class("msg-action-retry", Button::PASSIVE_CLASS),
            "msg-action-retry must not be a passive button"
        );
        assert!(harness.has_class("msg-actions-failed-bubble", "bubble-error"));

        harness.tap("msg-action-retry");

        assert_eq!(harness.text("msg-failed-status"), "Delivered");
        assert_eq!(
            harness.text("msg-actions-failed-bubble-text"),
            "The response was sent."
        );
        assert!(harness.has_class("msg-actions-failed-bubble", "bubble-dark"));
        assert!(
            harness.find_id("msg-action-retry").is_none(),
            "Retry button must disappear after retry succeeds"
        );
    }

    #[test]
    fn message_retry_button_is_interactive_and_recovers_failed_message_local() {
        verify_message_retry::<false>();
    }

    #[test]
    fn message_retry_button_is_interactive_and_recovers_failed_message_server() {
        verify_message_retry::<true>();
    }
}
