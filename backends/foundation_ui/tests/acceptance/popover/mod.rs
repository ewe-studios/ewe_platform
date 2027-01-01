//! Verify `Popover` variants, triggers, dismissal policies, interactive content, and Explorer flows.

use foundation_ui::components::{
    menus::{Menu, MenuCommand, MenuEntry},
    overlays::{CloseReason, Popover, PopoverPlacement},
    Button, TextInput,
};
use foundation_ui_traits::{Html, HtmlTag, Part};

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

fn body_stack(id: &str, text_id: &str, copy: &str) -> Html {
    let mut text = Html::new();
    text.text = Some(String::from(copy).into());
    let mut label = Html::view_element(
        "Text",
        vec![("id".into(), String::from(text_id).into())],
        false,
    );
    label.children.push(text);
    let mut stack =
        Html::view_element("Stack", vec![("id".into(), String::from(id).into())], false);
    stack.children.push(label);
    stack
}

#[test]
fn popover_placements_arrows_and_open_close_state_render() {
    let mut popover = Popover::new("main-popover", "Popover details")
        .with_anchor("main-trigger")
        .with_width("240")
        .with_max_width("320")
        .with_height("180")
        .with_max_height("260")
        .with_auto_focus(true)
        .with_motion_classes("fade-slide")
        .with_utility_classes("picker-popover");

    assert_eq!(popover.panel().name(), "main-popover");
    assert!(!popover.panel().is_open());
    assert!(popover.panel().is_auto_focus());
    assert!(popover
        .render(body_stack("body", "msg", "Hidden"))
        .is_none());

    // Opening returns true once and renders the surface with sizing and anchor classes.
    assert!(popover.open());
    assert!(!popover.open());
    assert!(popover.panel().is_open());

    let tree = popover
        .render(body_stack("body", "msg", "Visible content"))
        .expect("Open popover renders");
    assert_eq!(tree.tag, Some(HtmlTag::from_name("Stack")));
    assert_eq!(attr(&tree, "id"), Some("main-popover"));
    assert_eq!(attr(&tree, "a11y_label"), Some("Popover details"));
    assert_eq!(attr(&tree, "width"), Some("240"));
    assert_eq!(attr(&tree, "max_width"), Some("320"));
    assert_eq!(attr(&tree, "height"), Some("180"));
    assert_eq!(attr(&tree, "max_height"), Some("260"));
    assert!(has_class(&tree, "popover"));
    assert!(has_class(&tree, "popup-anchor-main-trigger"));
    assert!(has_class(&tree, "popup-initial-focus"));
    assert!(has_class(&tree, "fade-slide"));
    assert!(has_class(&tree, "picker-popover"));
    assert_eq!(text_by_id(&tree, "msg"), "Visible content");

    // Dismissing returns true once and hides the surface.
    assert!(popover.dismiss());
    assert!(!popover.dismiss());
    assert!(!popover.panel().is_open());
    assert!(popover
        .render(body_stack("body", "msg", "Hidden"))
        .is_none());

    // Verify all eight placements across Top, Bottom, Left, and Right, with and without arrows.
    let placements = [
        (PopoverPlacement::TopLeft, "popup-top-left", "▲"),
        (PopoverPlacement::TopCenter, "popup-top-center", "▲"),
        (PopoverPlacement::TopRight, "popup-top-right", "▲"),
        (PopoverPlacement::BottomLeft, "popup-bottom-left", "▼"),
        (PopoverPlacement::BottomCenter, "popup-bottom-center", "▼"),
        (PopoverPlacement::BottomRight, "popup-bottom-right", "▼"),
        (PopoverPlacement::LeftCenter, "popup-left-center", "◀"),
        (PopoverPlacement::RightCenter, "popup-right-center", "▶"),
    ];

    for (placement, class, glyph) in placements {
        let mut no_arrow = Popover::new("no-arrow-popover", "No arrow")
            .with_anchor("edge-trigger")
            .with_placement(placement)
            .with_arrow(false);
        assert!(no_arrow.tip().is_none());
        assert!(no_arrow.open());
        let plain_tree = no_arrow
            .render(body_stack("plain-body", "plain-msg", "Body"))
            .expect("Open no-arrow popover renders");
        assert!(has_class(&plain_tree, class));
        assert!(find_by_id(&plain_tree, "no-arrow-popover-tip").is_none());

        let mut with_arrow = Popover::new("arrow-popover", "With arrow")
            .with_anchor("edge-trigger")
            .with_placement(placement)
            .with_arrow(true)
            .with_arrow_id("custom-tip");
        assert!(with_arrow.open());
        let tip_only = with_arrow.tip().expect("Arrow tip renders");
        assert_eq!(attr(&tip_only, "id"), Some("custom-tip"));
        assert!(has_class(&tip_only, "popup-tip"));
        assert!(has_class(&tip_only, class));

        let arrow_tree = with_arrow
            .render(body_stack("arrow-body", "arrow-msg", "Body"))
            .expect("Open arrow popover renders");
        assert!(has_class(&arrow_tree, class));
        assert_eq!(text_by_id(&arrow_tree, "custom-tip"), glyph);

        // Non-Stack content wraps with the arrow tip inside a Stack.
        let text_leaf = Html::view_element("Text", vec![("id".into(), "leaf-msg".into())], false);
        let wrapped = with_arrow
            .render(text_leaf)
            .expect("Wrapped arrow popover renders");
        assert!(find_by_id(&wrapped, "custom-tip").is_some());
        assert!(find_by_id(&wrapped, "leaf-msg").is_some());
    }

    // Arrow enabled without placement emits no tip.
    let no_placement = Popover::new("unset", "Unset").with_arrow(true);
    assert!(no_placement.tip().is_none());
}

#[test]
fn popover_outside_click_escape_disabled_trigger_and_interactive_callbacks_work() {
    // Outside-click and Escape policies block or allow CloseReason transitions.
    let mut locked = Popover::new("locked-popover", "Locked")
        .with_dismiss_on_outside_click(false)
        .with_escape_dismiss(false);
    assert!(!locked.panel().dismiss_on_outside_click());
    assert!(!locked.panel().is_escape_dismissible());
    assert!(!locked.close(CloseReason::Backdrop));
    assert!(!locked.close(CloseReason::Escape));
    assert!(locked.open());

    let locked_tree = locked
        .render(body_stack("locked-body", "locked-msg", "Pinned"))
        .expect("Open locked popover renders");
    assert!(has_class(&locked_tree, "panel-locked"));

    assert!(!locked.close(CloseReason::Backdrop));
    assert!(!locked.close(CloseReason::Escape));
    assert!(locked.panel().is_open());
    assert!(locked.close(CloseReason::Cancel));
    assert!(!locked.panel().is_open());

    let mut dismissible = Popover::new("dismiss-popover", "Dismissible")
        .with_overlay_closable(true)
        .with_escape_dismiss(true);
    assert!(dismissible.open());
    assert!(dismissible.close(CloseReason::Backdrop));
    assert!(!dismissible.panel().is_open());

    assert!(dismissible.open());
    assert!(dismissible.close(CloseReason::Escape));
    assert!(!dismissible.panel().is_open());

    assert!(dismissible.open());
    assert!(dismissible.close(CloseReason::Confirm));
    assert!(!dismissible.panel().is_open());

    // Disabled trigger emits no tap callback while enabled trigger carries callback and state.
    let enabled_trigger = Button::new("open-trigger", "Open", "server:open_popover")
        .with_value("open-trigger")
        .with_action_state()
        .render(true);
    assert_eq!(attr(&enabled_trigger, "enabled"), Some("true"));
    assert_eq!(
        attr(&enabled_trigger, "ewe:on:tap"),
        Some("server:open_popover")
    );
    assert_eq!(attr(&enabled_trigger, "value"), Some("open-trigger"));
    assert_eq!(enabled_trigger.parts, [Part::state_marker(0)]);

    let disabled_trigger = Button::new("disabled-trigger", "Disabled", "server:open_popover")
        .with_value("disabled-trigger")
        .render(false);
    assert_eq!(attr(&disabled_trigger, "enabled"), Some("false"));
    assert_eq!(attr(&disabled_trigger, "ewe:on:tap"), None);

    // Interactive form and menu callbacks inside an open popover preserve their bindings.
    let input = TextInput::new("popover-field", "Name")
        .with_change("server:draft_change")
        .with_submit("server:draft_submit")
        .with_action_state()
        .render("Alice".to_owned());
    let submit = Button::new("popover-save", "Save", "server:save_popover")
        .with_value("save")
        .with_action_state()
        .render(true);
    let menu = Menu::popup(
        "popover-menu",
        vec![MenuEntry::Command(
            MenuCommand::new("popover-copy-cmd", "Copy", "server:copy_cmd", "copy")
                .with_action_state(),
        )],
    )
    .render_popup();

    let mut form = Html::view_element(
        "Stack",
        vec![("id".into(), "interactive-body".into())],
        false,
    );
    form.children.extend([input, submit, menu]);

    let mut interactive = Popover::new("interactive-popover", "Interactive")
        .with_anchor("open-trigger")
        .with_placement(PopoverPlacement::BottomLeft);
    assert!(interactive.open());
    let rendered = interactive
        .render(form)
        .expect("Open interactive popover renders");

    let field_node =
        find_by_id(&rendered, "popover-field").expect("TextInput renders inside popover");
    assert_eq!(
        attr(field_node, "ewe:on:change"),
        Some("server:draft_change")
    );
    assert_eq!(
        attr(field_node, "ewe:on:submit"),
        Some("server:draft_submit")
    );
    assert_eq!(attr(field_node, "value"), Some("Alice"));

    let save_node =
        find_by_id(&rendered, "popover-save").expect("Submit button renders inside popover");
    assert_eq!(attr(save_node, "ewe:on:tap"), Some("server:save_popover"));
    assert_eq!(attr(save_node, "value"), Some("save"));

    let cmd_node =
        find_by_id(&rendered, "popover-copy-cmd").expect("Menu command renders inside popover");
    assert_eq!(attr(cmd_node, "ewe:on:tap"), Some("server:copy_cmd"));
    assert_eq!(attr(cmd_node, "value"), Some("copy"));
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
            harness.tap("gallery-side-Popover");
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

        fn any_text_contains(&self, needle: &str) -> bool {
            self.nodes.values().any(|node| {
                node.text
                    .as_deref()
                    .is_some_and(|text| text.contains(needle))
            })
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
            self.tap_with_value(id, None);
        }

        fn tap_with_value(&mut self, id: &str, override_value: Option<&str>) {
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing node {id:?}"));
            let action = self.nodes[&node_id]
                .actions
                .get("TAP")
                .cloned()
                .unwrap_or_else(|| panic!("Node {id:?} lacks TAP action"));
            let state = self.state_for_node(node_id);
            let input_value = match override_value {
                Some(value) => RawInput::Text(value.to_owned()),
                None => self.nodes[&node_id]
                    .props
                    .get(&PropId::VALUE)
                    .cloned()
                    .map_or(RawInput::Missing, RawInput::Text),
            };
            self.run_request(&action, node_id, "tap".to_owned(), input_value, state);
        }

        fn send_input_event(&mut self, id: &str, event_name: &str, wire_event: &str, text: &str) {
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing node {id:?}"));
            let action = self.nodes[&node_id]
                .actions
                .get(wire_event)
                .cloned()
                .unwrap_or_else(|| panic!("Node {id:?} lacks {wire_event} action"));
            let state = self.state_for_node(node_id);
            self.run_request(
                &action,
                node_id,
                event_name.to_owned(),
                RawInput::Text(text.to_owned()),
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
    fn explorer_popover_covers_all_eight_sections_placements_arrows_and_callbacks_in_both_modes() {
        for server in [false, true] {
            let mut app = if server {
                ExplorerHarness::new::<true>()
            } else {
                ExplorerHarness::new::<false>()
            };

            assert_eq!(app.text("panel-title"), Some("Popover"));
            for section in [
                "default", "form", "list", "right", "style", "async", "boundary", "anchor",
            ] {
                assert!(app.has(&format!("popover-heading-{section}")));
                assert!(app.has(&format!("popover-caption-{section}")));
                assert!(app.has(&format!("popover-frame-{section}")));
            }

            // Default popover renders open on initial entry and closes on callback.
            assert!(app.has("popover-form"));
            assert!(app.any_text_contains("This popover is open by default when first rendered."));
            assert!(app.has_class("popover-close", "popup-escape-dismiss"));
            app.tap("popover-close");
            assert!(!app.has("popover-form"));

            // Greeting popover opens and closes.
            app.tap("popover-open");
            assert_eq!(
                app.text("popover-greeting"),
                Some("Hello, this is a Popover.")
            );
            assert!(app.has("popover-divider"));
            app.tap("popover-close");
            assert!(!app.has("popover-form"));

            // Form popover preserves draft across close and dismisses on submit.
            app.tap("popover-edit");
            app.send_input_event("popover-input", "change", "CHANGE", "keep");
            app.tap("popover-close");
            assert!(!app.has("popover-form"));
            app.tap("popover-edit");
            assert_eq!(app.prop("popover-input", PropId::VALUE), Some("keep"));
            app.tap("popover-submit");
            assert!(!app.has("popover-form"));

            // List popover filters rows and closes on item tap.
            app.tap("popover-list");
            for idx in 0..=9 {
                assert!(app.has(&format!("popover-item-{idx}")));
            }
            app.send_input_event("popover-search", "change", "CHANGE", "7");
            assert!(!app.has("popover-item-6"));
            assert!(app.has("popover-item-7"));
            app.tap("popover-item-7");
            assert!(!app.has("popover-form"));

            // Right-click trigger ignores primary tap and opens on secondary context tap.
            app.tap("popover-right");
            assert!(!app.has("popover-form"));
            app.tap_with_value("popover-right", Some("context:popover-right"));
            assert_eq!(
                app.text("popover-greeting"),
                Some("Hello, this is a Popover on the Bottom Right.")
            );
            app.tap("popover-dismiss");
            assert!(!app.has("popover-form"));
            assert_eq!(
                app.text("popover-result"),
                Some("You have clicked dismiss via DismissEvent.")
            );

            // Custom style and boundary variants apply expected classes.
            app.tap("popover-style");
            assert!(app.has_class("popover-form", "popup-primary"));
            app.tap("popover-close");
            assert!(!app.has("popover-form"));

            app.tap("popover-free");
            assert!(app.has_class("popover-form", "popup-top-right"));
            assert!(!app.has_class("popover-form", "popup-bounded"));
            app.tap("popover-close");

            app.tap("popover-bounded");
            assert!(app.has_class("popover-form", "popup-bounded"));
            app.tap("popover-close");

            // Async menu handles copy, loading, loaded items, and result callbacks.
            app.tap("popover-async");
            app.tap("popover-copy");
            assert!(!app.has("popover-form"));
            assert_eq!(app.text("popover-result"), Some("You have clicked copy"));

            app.tap("popover-async");
            app.tap("popover-submenu");
            assert!(app.has("popover-loading"));
            assert!(app.has_class("popover-form", "popup-loading"));
            app.tap_with_value("popover-submenu", Some("loaded:popover-submenu"));
            assert!(!app.has("popover-loading"));
            assert!(app.has("popover-loaded-1"));
            assert!(app.has("popover-loaded-2"));
            assert!(app.has("popover-loaded-3"));
            app.tap("popover-loaded-2");
            assert!(!app.has("popover-form"));
            assert_eq!(app.text("popover-result"), Some("You have clicked info: 2"));

            // Anchor placements work with arrow disabled and enabled.
            let placements = [
                ("popover-TopLeft", "popup-top-left"),
                ("popover-TopCenter", "popup-top-center"),
                ("popover-TopRight", "popup-top-right"),
                ("popover-LeftCenter", "popup-left-center"),
                ("popover-RightCenter", "popup-right-center"),
                ("popover-BottomLeft", "popup-bottom-left"),
                ("popover-BottomCenter", "popup-bottom-center"),
                ("popover-BottomRight", "popup-bottom-right"),
            ];
            for (trigger, class) in placements {
                app.tap(trigger);
                assert!(app.has_class("popover-form", class));
                assert!(!app.has("popover-tip"));
                app.tap("popover-close");
            }

            app.send_input_event("popover-arrow", "change", "CHANGE", "true");
            for (trigger, class) in placements {
                app.tap(trigger);
                assert!(app.has_class("popover-form", class));
                assert!(app.has("popover-tip"));
                app.tap("popover-close");
            }
        }
    }

    #[test]
    fn explorer_popover_async_menu_uses_single_rich_menu_popup_without_nested_popover() {
        for server in [false, true] {
            let mut app = if server {
                ExplorerHarness::new::<true>()
            } else {
                ExplorerHarness::new::<false>()
            };

            app.tap("popover-close");
            assert!(!app.has("popover-form"));

            // Opening Async Menu must render one anchored Menu popup, never a Popover wrapping a Popover.
            app.tap("popover-async");
            assert!(app.has("popover-form"));
            assert!(app.has_class("popover-form", "popover"));
            assert!(app.has_class("popover-form", "popup-anchor-popover-async"));
            assert!(app.has_class("popover-form", "menu-entries"));
            assert!(app.has_class("popover-form", "kit-menu-popup"));
            assert!(app.has_class("popover-form", "popup-dropdown"));
            assert!(!app.has_class("popover-form", "picker-popover"));

            // Inner entries container keeps its ID without duplicating floating popover classes.
            assert!(app.has("popover-async-menu"));
            assert!(!app.has_class("popover-async-menu", "popover"));
            assert!(!app.has_class("popover-async-menu", "menu-entries"));

            // Rich menu rows carry menu-item styling and the submenu trigger shows its chevron.
            assert!(app.has_class("popover-copy", "menu-item"));
            assert!(app.has_class("popover-copy", "kit-menu-row"));
            assert!(app.has_class("popover-submenu", "menu-item"));
            assert!(app.has_class("popover-submenu", "kit-menu-row"));
            assert!(app.has_class("popover-submenu", "menu-submenu"));
            assert!(app.has_class("popover-submenu", "popup-load-trigger"));
            assert!(app.has("popover-submenu-arrow"));

            // Triggering async load keeps loading metadata on the single popup and styles loaded rows.
            app.tap("popover-submenu");
            assert!(app.has("popover-loading"));
            assert!(app.has_class("popover-form", "popup-loading"));
            assert!(app.has_class("popover-form", "popup-delay-ms-1000"));
            app.tap_with_value("popover-submenu", Some("loaded:popover-submenu"));
            for loaded_id in ["popover-loaded-1", "popover-loaded-2", "popover-loaded-3"] {
                assert!(app.has_class(loaded_id, "menu-item"));
                assert!(app.has_class(loaded_id, "kit-menu-row"));
            }
        }
    }
}
