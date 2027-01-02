//! Verify `HoverCard`, `TooltipPlacement`, and Explorer `HoverCard` flows without a platform host.

use foundation_ui::components::overlays::{
    HoverCard, TooltipPlacement, DESKTOP_OVERLAY_TRIGGER_CLASS,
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
fn hover_card_programmatic_lifecycle_tracks_trigger_content_and_dismiss() {
    let body = || {
        foundation_ui_runtime::html! {
            <Text id="card-body">{"Account preview"}</Text>
        }
    };

    let mut card = HoverCard::new("account-card", "Account preview").with_anchor("account-trigger");
    assert!(card.render(body()).is_none());

    card.open();
    let opened = card
        .render(body())
        .expect("Opened HoverCard must render its surface");
    assert_eq!(opened.tag, Some(HtmlTag::from_name("Stack")));
    assert_eq!(attr(&opened, "id"), Some("account-card"));
    assert_eq!(attr(&opened, "a11y_label"), Some("Account preview"));
    assert!(has_class(&opened, "hover-card"));
    assert!(has_class(&opened, "popup-anchor-account-trigger"));
    assert!(!has_class(&opened, DESKTOP_OVERLAY_TRIGGER_CLASS));
    assert_eq!(text_by_id(&opened, "card-body"), "Account preview");

    // Moving the pointer into the card keeps it open after leaving the trigger.
    card.enter_content();
    card.leave_trigger();
    assert!(card.render(body()).is_some());

    // Leaving the card body closes it when the trigger no longer holds the pointer.
    card.leave_content();
    assert!(card.render(body()).is_none());

    // Leaving the trigger directly without entering content closes the card.
    card.open();
    assert!(card.render(body()).is_some());
    card.leave_trigger();
    assert!(card.render(body()).is_none());

    // Dismiss closes the card even when both trigger and content hold the pointer.
    card.open();
    card.enter_content();
    card.dismiss();
    assert!(card.render(body()).is_none());
}

#[test]
fn hover_card_desktop_trigger_placements_delays_and_utility_classes_render() {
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
        let card = HoverCard::new("placed-card", "Placed preview")
            .with_desktop_trigger("placed-trigger")
            .with_placement(placement)
            .with_utility_classes("custom-surface");
        let rendered = card
            .render(foundation_ui_runtime::html! {
                <Text id="placed-text">{"Placed content"}</Text>
            })
            .expect("Desktop trigger HoverCard mounts immediately");

        assert_eq!(rendered.tag, Some(HtmlTag::from_name("Stack")));
        assert!(has_class(&rendered, "hover-card"));
        assert!(has_class(&rendered, DESKTOP_OVERLAY_TRIGGER_CLASS));
        assert!(has_class(&rendered, "popup-anchor-placed-trigger"));
        assert!(has_class(&rendered, "tooltip-delay-600"));
        assert!(has_class(&rendered, "hover-close-delay-300"));
        assert!(has_class(&rendered, "popup-gap-4"));
        assert!(has_class(&rendered, placement_class));
        assert!(has_class(&rendered, "custom-surface"));
        assert_eq!(text_by_id(&rendered, "placed-text"), "Placed content");
    }

    // Explicit open and close delays override the 600ms/300ms defaults.
    let fast = HoverCard::new("fast-card", "Fast preview")
        .with_desktop_trigger("fast-trigger")
        .with_open_delay_ms(200)
        .with_close_delay_ms(100)
        .render(foundation_ui_runtime::html! {
            <Text id="fast-text">{"Fast"}</Text>
        })
        .expect("Fast HoverCard renders");
    assert!(has_class(&fast, "tooltip-delay-200"));
    assert!(has_class(&fast, "hover-close-delay-100"));
    assert!(has_class(&fast, "popup-gap-4"));

    // Programmatic card with explicit delays and placement stays closed until opened.
    let mut manual = HoverCard::new("manual-card", "Manual preview")
        .with_anchor("manual-trigger")
        .with_placement(TooltipPlacement::BottomRight)
        .with_open_delay_ms(150)
        .with_close_delay_ms(75)
        .with_utility_classes("manual-extra");
    let hidden_body = foundation_ui_runtime::html! { <Text>{"Hidden"}</Text> };
    assert!(manual.render(hidden_body).is_none());
    manual.open();
    let shown = manual
        .render(foundation_ui_runtime::html! { <Text id="manual-text">{"Shown"}</Text> })
        .expect("Opened manual HoverCard renders");
    assert!(has_class(&shown, "hover-card"));
    assert!(!has_class(&shown, DESKTOP_OVERLAY_TRIGGER_CLASS));
    assert!(has_class(&shown, "popup-anchor-manual-trigger"));
    assert!(has_class(&shown, "tooltip-delay-150"));
    assert!(has_class(&shown, "hover-close-delay-75"));
    assert!(has_class(&shown, "popup-bottom-right"));
    assert!(has_class(&shown, "manual-extra"));
    assert_eq!(text_by_id(&shown, "manual-text"), "Shown");
}

#[cfg(feature = "web")]
mod web_hover_card_tests {
    use std::{cell::RefCell, rc::Rc};

    use foundation_ui::web::{preview_card, PopoverSlots};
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
    fn web_preview_card_wires_hover_delays_and_rich_content() {
        let (app, sent) = App::mock();
        let (ctx, rcv) = app.context();
        let (open, set_open) = ctx.signal(false);

        let view = preview_card(
            &ctx,
            &rcv,
            &open,
            set_open.clone(),
            PopoverSlots {
                trigger: vec![Html::text("@huacnlee").into()],
                children: vec![
                    Slot::lazy(|ctx, rcv| {
                        html! { ctx, rcv, <strong id="preview-name">{"Jason Lee"}</strong> }
                    }),
                    Slot::lazy(|ctx, rcv| {
                        html! { ctx, rcv, <span id="preview-bio">{"The author of GPUI Component."}</span> }
                    }),
                ],
                arrow: None,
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
        assert_eq!(
            attr_for(&ops, trigger_id, "data-hover-delay").as_deref(),
            Some("600")
        );
        assert_eq!(
            attr_for(&ops, trigger_id, "data-hover-close-delay").as_deref(),
            Some("300")
        );

        let popup_id = node_with_attr(&ops, "data-hover-popup", "true").expect("Popup exists");
        assert_eq!(
            attr_for(&ops, popup_id, "class").as_deref(),
            Some("preview-card")
        );
        assert_eq!(attr_for(&ops, popup_id, "data-closed").as_deref(), Some(""));
        assert_eq!(attr_for(&ops, popup_id, "data-open"), None);
        assert!(node_with_attr(&ops, "id", "preview-name").is_some());
        assert!(node_with_attr(&ops, "id", "preview-bio").is_some());
        assert!(has_text(&ops, "Jason Lee"));
        assert!(has_text(&ops, "The author of GPUI Component."));

        let hover_open_id =
            node_with_attr(&ops, "data-hover-open", "true").expect("Hover open action exists");
        assert!(has_listener(&ops, hover_open_id, "click"));
        assert!(attr_for(&ops, hover_open_id, "primal:setter").is_some());

        set_open.set(true);
        app.stabilize().unwrap();
        let opened_ops = all_ops(&sent);
        assert_eq!(
            attr_for(&opened_ops, popup_id, "data-open").as_deref(),
            Some("")
        );
        assert_eq!(attr_for(&opened_ops, popup_id, "data-closed"), None);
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
            harness.tap("gallery-side-HoverCard");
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
            self.run_request(
                &action,
                node_id,
                "tap".to_owned(),
                input_value,
                state.as_deref(),
            );
        }

        fn run_request(
            &mut self,
            action: &str,
            root_node: u32,
            event_name: String,
            input_value: RawInput,
            state: Option<&[u8]>,
        ) {
            let parsed =
                ActionRef::parse(action).unwrap_or_else(|err| panic!("Parse {action}: {err}"));
            let entry = self
                .registry
                .get(parsed.origin, parsed.name, Surface::Native)
                .unwrap_or_else(|err| panic!("Lookup {action}: {err}"));
            let state_body = if entry.requires_state() {
                state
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

        #[allow(clippy::too_many_lines)]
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
                        .map_or_else(Vec::new, |n| std::mem::take(&mut n.children));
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
                            .map_or_else(Vec::new, |n| std::mem::take(&mut n.children));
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
    #[allow(clippy::too_many_lines)]
    fn explorer_hover_card_covers_all_five_sections_and_cards_in_both_modes() {
        for server in [false, true] {
            let app = if server {
                ExplorerHarness::new::<true>()
            } else {
                ExplorerHarness::new::<false>()
            };

            assert_eq!(app.text("panel-title"), Some("HoverCard"));
            assert_eq!(
                app.text("panel-description"),
                Some("A hover card displays content when hovering over a trigger element, with configurable delays.")
            );

            let sections = [
                (
                    1,
                    "Default",
                    "Shows supporting information without changing the current view.",
                ),
                (
                    2,
                    "Rich Content",
                    "Cards can contain avatars, typography, and structured details.",
                ),
                (
                    3,
                    "Long Content",
                    "Bound the body and give the overflow one scroll owner, so a long card keeps its footprint.",
                ),
                (
                    4,
                    "Timing",
                    "Open and close delays can match the interaction context.",
                ),
                (
                    5,
                    "Position",
                    "Content can anchor to each side of its trigger.",
                ),
            ];
            for (index, heading, caption) in sections {
                assert_eq!(
                    app.text(&format!("hover-card-heading-{index}")),
                    Some(heading)
                );
                assert_eq!(
                    app.text(&format!("hover-card-caption-{index}")),
                    Some(caption)
                );
                assert!(app.has(&format!("hover-card-frame-{index}")));
            }

            // Default, rich, and long cards mount with expected anchor, delay, and content.
            assert!(app.has_class("hc-default-card", "hover-card"));
            assert!(app.has_class("hc-default-card", "desktop-overlay-trigger"));
            assert!(app.has_class("hc-default-card", "popup-anchor-hc-default-trigger"));
            assert!(app.has_class("hc-default-card", "popup-top-center"));
            assert!(app.has_class("hc-default-card", "tooltip-delay-600"));
            assert!(app.has_class("hc-default-card", "hover-close-delay-300"));
            assert!(app.has_class("hc-default-card", "popup-gap-4"));
            assert_eq!(app.text("hc-default-title"), Some("This is a hover card"));

            assert!(app.has("hc-rich-avatar"));
            assert_eq!(app.text("hc-rich-name"), Some("Jason Lee"));
            assert_eq!(app.text("hc-rich-handle"), Some("@huacnlee"));
            assert_eq!(
                app.text("hc-rich-bio"),
                Some("The author of GPUI Component.")
            );

            assert!(app.has("hover-card-scroll"));
            assert!(app.has("hc-long-sig"));
            assert!(app.has("hc-long-code"));
            assert_eq!(app.text("hover-card-api-link"), Some("API reference"));

            // Timing cards carry explicit fast and slow open/close delays.
            assert!(app.has_class("hc-fast-card", "tooltip-delay-200"));
            assert!(app.has_class("hc-fast-card", "hover-close-delay-100"));
            assert!(app.has_class("hc-slow-card", "tooltip-delay-1000"));
            assert!(app.has_class("hc-slow-card", "hover-close-delay-500"));

            // Position cards mount with all six anchor placements.
            let positions = [
                ("top-left", "popup-top-left", "Positioned at Top Left"),
                ("top-center", "popup-top-center", "Positioned at Top Center"),
                ("top-right", "popup-top-right", "Positioned at Top Right"),
                (
                    "bottom-left",
                    "popup-bottom-left",
                    "Positioned at Bottom Left",
                ),
                (
                    "bottom-center",
                    "popup-bottom-center",
                    "Positioned at Bottom Center",
                ),
                (
                    "bottom-right",
                    "popup-bottom-right",
                    "Positioned at Bottom Right",
                ),
            ];
            for (slug, placement_class, expected_text) in positions {
                let trigger_id = format!("hc-pos-{slug}");
                let card_id = format!("hc-pos-card-{slug}");
                let text_id = format!("hc-pos-text-{slug}");
                assert!(app.has(&trigger_id));
                assert!(app.has_class(&card_id, "hover-card"));
                assert!(app.has_class(&card_id, "desktop-overlay-trigger"));
                assert!(app.has_class(&card_id, &format!("popup-anchor-{trigger_id}")));
                assert!(app.has_class(&card_id, placement_class));
                assert_eq!(app.text(&text_id), Some(expected_text));
            }
        }
    }
}
