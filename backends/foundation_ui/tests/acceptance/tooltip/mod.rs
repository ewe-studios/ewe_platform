//! Verify `Tooltip`, `TooltipPlacement`, and Explorer `Tooltip` flows without a platform host.

use foundation_ui::components::{
    overlays::{Tooltip, TooltipPlacement, DESKTOP_OVERLAY_TRIGGER_CLASS},
    Button, Checkbox,
};
use foundation_ui::shared::ui_base::CheckState;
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
fn tooltip_placements_reveal_hide_delays_disabled_trigger_and_shortcuts_render() {
    assert_eq!(TooltipPlacement::default(), TooltipPlacement::TopCenter);

    let placements = [
        (TooltipPlacement::TopLeft, "popup-top-left"),
        (TooltipPlacement::TopCenter, "popup-top-center"),
        (TooltipPlacement::TopRight, "popup-top-right"),
        (TooltipPlacement::BottomLeft, "popup-bottom-left"),
        (TooltipPlacement::BottomCenter, "popup-bottom-center"),
        (TooltipPlacement::BottomRight, "popup-bottom-right"),
        (TooltipPlacement::LeftCenter, "popup-left-center"),
        (TooltipPlacement::RightCenter, "popup-right-center"),
    ];

    for (placement, placement_class) in placements {
        let trigger = Button::new("place-btn", "Trigger", "host:place").render(true);
        let mut tip = Tooltip::new("place-tip", "Placement hint").with_placement(placement);

        // A programmatic tooltip stays absent until `show` enables it.
        let hidden = tip.render(Some(trigger.clone()));
        assert!(find_by_id(&hidden, "place-btn").is_some());
        assert!(find_by_id(&hidden, "place-tip").is_none());

        assert!(tip.show());
        assert!(!tip.show());
        let shown = tip.render(Some(trigger.clone()));
        let hint = find_by_id(&shown, "place-tip").expect("Shown tooltip renders");
        assert_eq!(hint.tag, Some(HtmlTag::from_name("Text")));
        assert!(has_class(hint, "tooltip"));
        assert!(!has_class(hint, DESKTOP_OVERLAY_TRIGGER_CLASS));
        assert!(has_class(hint, "popup-anchor-place-btn"));
        assert!(has_class(hint, placement_class));
        assert_eq!(attr(hint, "a11y_label"), Some("Placement hint"));
        assert_eq!(text_by_id(&shown, "place-tip"), "Placement hint");

        tip.hide();
        let hidden_again = tip.render(Some(trigger));
        assert!(find_by_id(&hidden_again, "place-tip").is_none());
    }

    // Desktop hover and focus triggers mount immediately with configurable delays and shortcuts.
    for delay_ms in [0_u64, 500, 1000] {
        let trigger = Button::new("delay-btn", "Info", "host:info").render(true);
        let shortcut_text =
            "This is a tooltip with Action for display keybinding.  Control+Shift+Delete";
        let rendered = Tooltip::new("delay-tip", shortcut_text)
            .with_desktop_trigger()
            .with_placement(TooltipPlacement::TopCenter)
            .with_delay_ms(delay_ms)
            .render(Some(trigger));
        let hint = find_by_id(&rendered, "delay-tip").expect("Desktop trigger hint renders");
        assert!(has_class(hint, "tooltip"));
        assert!(has_class(hint, DESKTOP_OVERLAY_TRIGGER_CLASS));
        assert!(has_class(hint, "popup-anchor-delay-btn"));
        assert!(has_class(hint, "popup-top-center"));
        assert!(has_class(hint, &format!("tooltip-delay-{delay_ms}")));
        assert_eq!(text_by_id(&rendered, "delay-tip"), shortcut_text);
    }

    // A disabled trigger keeps its anchor id and still mounts its tooltip metadata.
    let disabled_trigger = Button::new("disabled-btn", "Locked", "host:locked").render(false);
    assert_eq!(attr(&disabled_trigger, "enabled"), Some("false"));
    assert_eq!(attr(&disabled_trigger, "ewe:on:tap"), None);
    let disabled_group = Tooltip::new("disabled-tip", "Unavailable until saved")
        .with_desktop_trigger()
        .with_placement(TooltipPlacement::BottomCenter)
        .render(Some(disabled_trigger));
    let disabled_hint =
        find_by_id(&disabled_group, "disabled-tip").expect("Disabled trigger hint renders");
    assert!(has_class(disabled_hint, "popup-anchor-disabled-btn"));
    assert!(has_class(disabled_hint, "popup-bottom-center"));
    assert_eq!(
        text_by_id(&disabled_group, "disabled-tip"),
        "Unavailable until saved"
    );

    // Nested child trigger identifiers resolve through the wrapper container.
    let checkbox = Checkbox::new("nested-check", "Remember me", "host:check")
        .with_visible_label()
        .render(CheckState::Checked, true);
    let nested_group = Tooltip::new("nested-check-tip", "Keep this option active")
        .with_desktop_trigger()
        .render(Some(checkbox));
    let nested_hint =
        find_by_id(&nested_group, "nested-check-tip").expect("Nested trigger hint renders");
    assert!(has_class(nested_hint, "popup-anchor-nested-check"));

    // Rendering without a trigger yields an empty stack with no orphan hint.
    let missing_trigger = Tooltip::new("orphan-tip", "Unused")
        .with_desktop_trigger()
        .render(None);
    assert!(missing_trigger.children.is_empty());
}

#[cfg(feature = "web")]
mod web_tooltip_tests {
    use std::{cell::RefCell, rc::Rc};

    use foundation_ui::web::{tooltip, PopoverSlots};
    use foundation_ui_traits::Html;
    use foundation_ui_wire::{OperationT, UiOperationT, WebOperationT as Web};
    use foundation_wasm_ui::{html, App, Slot};

    use super::has_class;

    fn wire_name<'a>(
        id: u16,
        custom: Option<&'a str>,
        names: &'static [&'static str],
    ) -> Option<&'a str> {
        if id == 0 {
            custom
        } else {
            names.get(usize::from(id) - 1).copied()
        }
    }

    fn all_ops(sent: &Rc<RefCell<Vec<Vec<OperationT>>>>) -> Vec<OperationT> {
        sent.borrow().iter().flatten().cloned().collect()
    }

    fn node_with_attr(ops: &[OperationT], attr_name: &str, expected: &str) -> Option<u32> {
        ops.iter().find_map(|op| match op {
            OperationT {
                web: Web::WebSetAttribute(ref row),
                ..
            } if wire_name(
                row.attr_id,
                row.custom_attr.as_deref(),
                foundation_ui_traits::ATTR_NAMES,
            ) == Some(attr_name)
                && row.value.as_deref() == Some(expected) =>
            {
                Some(row.node_id)
            }
            _ => None,
        })
    }

    fn attr_for(ops: &[OperationT], node_id: u32, attr_name: &str) -> Option<String> {
        let mut current = None;
        for op in ops {
            match op {
                OperationT {
                    web: Web::WebSetAttribute(ref row),
                    ..
                } if row.node_id == node_id
                    && wire_name(
                        row.attr_id,
                        row.custom_attr.as_deref(),
                        foundation_ui_traits::ATTR_NAMES,
                    ) == Some(attr_name) =>
                {
                    current.clone_from(&row.value);
                }
                OperationT {
                    web: Web::WebRemoveAttribute(ref row),
                    ..
                } if row.node_id == node_id
                    && wire_name(
                        row.attr_id,
                        row.custom_attr.as_deref(),
                        foundation_ui_traits::ATTR_NAMES,
                    ) == Some(attr_name) =>
                {
                    current = None;
                }
                _ => {}
            }
        }
        current
    }

    fn has_listener(ops: &[OperationT], node_id: u32, event_name: &str) -> bool {
        ops.iter().any(|op| {
            matches!(
                op,
                OperationT {
                    web: Web::WebAddListener(ref row),
                    ..
                } if row.node_id == node_id
                    && wire_name(
                        row.name_id,
                        row.custom_name.as_deref(),
                        foundation_ui_traits::ATTR_NAMES,
                    ) == Some(event_name)
            )
        })
    }

    fn has_text(ops: &[OperationT], expected: &str) -> bool {
        ops.iter().any(|op| match op {
            OperationT {
                web: Web::WebText(ref row),
                ..
            } => row.content.as_deref() == Some(expected),
            OperationT {
                ui: UiOperationT::SetText(ref row),
                ..
            } => row.text.as_deref() == Some(expected),
            _ => false,
        })
    }

    #[test]
    fn web_tooltip_supports_rich_content_shortcut_hints_and_hover_focus_signals() {
        let (app, sent) = App::mock();
        let (ctx, rcv) = app.context();
        let (open, set_open) = ctx.signal(false);

        let view = tooltip(
            &ctx,
            &rcv,
            &open,
            set_open.clone(),
            PopoverSlots {
                trigger: vec![Html::text("Inspect").into()],
                children: vec![
                    Slot::lazy(|ctx, rcv| {
                        html! { ctx, rcv, <span id="rich-tip-label">{"Inspect element"}</span> }
                    }),
                    Slot::lazy(|ctx, rcv| {
                        html! { ctx, rcv, <kbd id="rich-tip-shortcut">{"Control+Shift+Delete"}</kbd> }
                    }),
                ],
                arrow: Some(Html::text("^").into()),
            },
        );
        assert!(has_class(&view, "popover-root"));
        app.stabilize().unwrap();

        let ops = all_ops(&sent);
        let trigger_id = ops
            .iter()
            .find_map(|op| match op {
                OperationT {
                    web: Web::WebElement(ref row),
                    ..
                } if row.class_name.as_deref() == Some("popover-trigger") => Some(row.node_id),
                _ => None,
            })
            .expect("Trigger exists");
        let popup_node_id = node_with_attr(&ops, "role", "tooltip").expect("Tooltip role exists");
        let popup_id = attr_for(&ops, popup_node_id, "id").expect("Tooltip id exists");
        assert_eq!(
            attr_for(&ops, trigger_id, "aria-describedby").as_deref(),
            Some(popup_id.as_str())
        );
        assert_eq!(
            attr_for(&ops, trigger_id, "data-hover-delay").as_deref(),
            Some("600")
        );
        assert_eq!(
            attr_for(&ops, trigger_id, "data-hover-close-delay").as_deref(),
            Some("0")
        );
        assert_eq!(
            attr_for(&ops, popup_node_id, "class").as_deref(),
            Some("tooltip")
        );
        assert_eq!(
            attr_for(&ops, popup_node_id, "data-closed").as_deref(),
            Some("")
        );
        assert_eq!(attr_for(&ops, popup_node_id, "data-open"), None);
        assert!(node_with_attr(&ops, "id", "rich-tip-label").is_some());
        assert!(node_with_attr(&ops, "id", "rich-tip-shortcut").is_some());
        assert!(has_text(&ops, "Inspect element"));
        assert!(has_text(&ops, "Control+Shift+Delete"));
        assert!(node_with_attr(&ops, "data-arrow", "true").is_some());

        // Hover open reveals the tooltip and dismiss hides it again.
        let hover_open_id =
            node_with_attr(&ops, "data-hover-open", "true").expect("Hover open button exists");
        assert!(has_listener(&ops, hover_open_id, "click"));
        assert!(attr_for(&ops, hover_open_id, "primal:setter").is_some());
        let dismiss_id =
            node_with_attr(&ops, "data-dismiss-action", "true").expect("Dismiss button exists");
        assert!(has_listener(&ops, dismiss_id, "click"));
        assert!(attr_for(&ops, dismiss_id, "primal:setter").is_some());

        set_open.set(true);
        app.stabilize().unwrap();
        let opened_ops = all_ops(&sent);
        assert_eq!(
            attr_for(&opened_ops, popup_node_id, "data-open").as_deref(),
            Some("")
        );
        assert_eq!(attr_for(&opened_ops, popup_node_id, "data-closed"), None);

        set_open.set(false);
        app.stabilize().unwrap();
        let closed_ops = all_ops(&sent);
        assert_eq!(
            attr_for(&closed_ops, popup_node_id, "data-closed").as_deref(),
            Some("")
        );
        assert_eq!(attr_for(&closed_ops, popup_node_id, "data-open"), None);
    }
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
            harness.tap("gallery-side-Tooltip");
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

        fn change(&mut self, id: &str, value: bool) {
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
                RawInput::Text(value.to_string()),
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
                                } else {
                                    node.props.remove(&v.prop);
                                }
                            }
                            PropValueT::Bool(b) => {
                                node.props.insert(v.prop, b.v.to_string());
                            }
                            _ => {}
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
                        if let Some(event) = v.event.variant_name() {
                            if let Some(action) = v.action {
                                node.actions.insert(event.to_owned(), action);
                            }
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
    fn explorer_tooltip_covers_all_nine_sections_and_transitions_in_both_modes() {
        for server in [false, true] {
            let mut app = if server {
                ExplorerHarness::new::<true>()
            } else {
                ExplorerHarness::new::<false>()
            };

            assert_eq!(app.text("panel-title"), Some("Tooltip"));
            assert_eq!(
                app.text("panel-description"),
                Some("Describe a control on hover.")
            );

            for section in [
                "tooltip-button",
                "tooltip-show-delay",
                "tooltip-checkbox",
                "tooltip-radio",
                "tooltip-switch",
                "tooltip-toggle",
                "tooltip-clipboard",
                "tooltip-custom-content",
                "tooltip-removed-trigger",
            ] {
                assert!(app.has(&format!("{section}-heading")));
                assert!(app.has(&format!("{section}-caption")));
                assert!(app.has(&format!("{section}-frame")));
            }

            // Button placements, shortcut hints, and show delays mount with exact classes.
            assert!(app.has_class("tooltip-search-hint", "popup-right-center"));
            assert!(app.has_class("tooltip-search-hint", "popup-anchor-tooltip-search"));
            assert!(app.has_class("tooltip-search-hint", "tooltip-delay-500"));
            assert_eq!(
                app.text("tooltip-search-hint"),
                Some("This is a search Button.")
            );

            assert!(app.has_class("tooltip-info-hint", "popup-top-center"));
            assert_eq!(
                app.text("tooltip-info-hint"),
                Some("This is a tooltip with Action for display keybinding.  Control+Shift+Delete")
            );

            assert!(app.has_class("tooltip-hover-hint", "popup-left-center"));
            assert_eq!(
                app.text("tooltip-hover-hint"),
                Some("This tooltip prefers the right side.")
            );

            assert!(app.has_class("tooltip-immediate-hint", "tooltip-delay-0"));
            assert!(app.has_class("tooltip-default-hint", "tooltip-delay-500"));
            assert!(app.has_class("tooltip-slow-hint", "tooltip-delay-1000"));

            // Selection, toggle, clipboard, and custom examples keep their tooltips after state changes.
            app.change("tooltip-checkbox", false);
            assert_eq!(app.prop("tooltip-checkbox", PropId::CHECKED), Some("false"));
            assert!(app.has("tooltip-check-hint"));

            app.change("tooltip-switch", false);
            assert_eq!(app.prop("tooltip-switch", PropId::CHECKED), Some("false"));
            assert!(app.has("tooltip-switch-hint"));

            app.change("tooltip-bold", true);
            assert_eq!(app.prop("tooltip-bold", PropId::CHECKED), Some("true"));
            assert!(app.has("tooltip-bold-hint"));

            app.change("tooltip-favorite", true);
            assert_eq!(app.prop("tooltip-favorite", PropId::CHECKED), Some("true"));
            assert!(app.has("tooltip-favorite-hint"));

            app.tap("tooltip-copy");
            assert!(app.has("tooltip-copy-hint"));

            assert!(app.has_class("tooltip-custom-hint", "popup-top-center"));
            assert_eq!(
                app.text("tooltip-custom-hint"),
                Some("This is a default tooltip style by GPUI.  Control+Shift+Delete")
            );

            // Removing the trigger dismisses its tooltip cleanly; restoring brings both back.
            assert!(app.has("tooltip-remove"));
            assert!(app.has("tooltip-shortcut"));
            assert!(!app.has("tooltip-restore"));

            app.tap("tooltip-remove");
            assert!(!app.has("tooltip-remove"));
            assert!(!app.has("tooltip-shortcut"));
            assert!(app.has("tooltip-restore"));

            app.tap("tooltip-restore");
            assert!(app.has("tooltip-remove"));
            assert!(app.has("tooltip-shortcut"));
            assert!(!app.has("tooltip-restore"));
        }
    }
}
