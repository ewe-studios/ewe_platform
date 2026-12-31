//! Verify `Clipboard`, `CLIPBOARD_VALUE_CLASS`, and Explorer `Clipboard` flows without a host.

use foundation_ui::components::messages::{Clipboard, CLIPBOARD_VALUE_CLASS};
use foundation_ui::components::visuals::Icon;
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

#[test]
fn clipboard_render_variants_and_copy_callback_preserve_exact_values() {
    let clipboard = Clipboard::new("copy-token", "Copy token", "host:copy_token");
    let button = clipboard.render("masked :false");
    assert_eq!(button.tag, Some(HtmlTag::from_name("Button")));
    assert_eq!(attr(&button, "id"), Some("copy-token"));
    assert_eq!(attr(&button, "a11y_label"), Some("Copy token"));
    assert_eq!(attr(&button, "enabled"), Some("true"));
    assert_eq!(attr(&button, "value"), Some("masked :false"));
    assert_eq!(attr(&button, "ewe:on:tap"), Some("host:copy_token"));
    assert!(has_class(&button, CLIPBOARD_VALUE_CLASS));

    let icon = Icon::new("copy-token-icon", "")
        .with_utility_classes("clip-ink")
        .render("/explorer-media/copy.svg");
    let custom = clipboard.render_with_content("  Résumé 42  ", icon, "clip-action clip-fixed");
    assert_eq!(custom.tag, Some(HtmlTag::from_name("Stack")));
    assert!(has_class(&custom, "button-with-content"));
    let trigger = find_by_id(&custom, "copy-token").expect("Find button trigger inside wrapper");
    assert_eq!(trigger.tag, Some(HtmlTag::from_name("Button")));
    assert!(has_class(trigger, "button-with-content-trigger"));
    assert!(has_class(trigger, CLIPBOARD_VALUE_CLASS));
    assert!(has_class(trigger, "clip-action"));
    assert!(has_class(trigger, "clip-fixed"));
    assert_eq!(attr(trigger, "value"), Some("  Résumé 42  "));
    assert_eq!(attr(trigger, "ewe:on:tap"), Some("host:copy_token"));
    let glyph = find_by_id(&custom, "copy-token-icon").expect("Find icon face inside wrapper");
    assert_eq!(attr(glyph, "source"), Some("/explorer-media/copy.svg"));

    for sample in ["masked :false", "https://github.com", "  Résumé 42  ", ""] {
        let mut written = String::new();
        clipboard.copy(sample, |value| written.push_str(value));
        assert_eq!(written, sample);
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
    use foundation_ui::components::messages::CLIPBOARD_VALUE_CLASS;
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

        fn has_class(&self, id: &str, expected: &str) -> bool {
            self.prop(id, PropId::UTILITY_CLASSES)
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
            self.try_tap(id)
                .unwrap_or_else(|err| panic!("Tap {id:?} failed: {err}"));
        }

        fn try_tap(&mut self, id: &str) -> Result<(), String> {
            let node_id = self
                .find_id(id)
                .ok_or_else(|| format!("Missing node {id:?}"))?;
            let action = self.nodes[&node_id]
                .actions
                .get("TAP")
                .cloned()
                .ok_or_else(|| format!("Node {id:?} lacks TAP action"))?;
            let input_value = self.nodes[&node_id]
                .props
                .get(&PropId::VALUE)
                .cloned()
                .map_or(RawInput::Missing, RawInput::Text);
            let state = self.state_for_node(node_id);
            self.try_run_request(&action, node_id, "tap".to_owned(), input_value, state)
        }

        fn try_tap_with_value(&mut self, id: &str, value: &str) -> Result<(), String> {
            let node_id = self
                .find_id(id)
                .ok_or_else(|| format!("Missing node {id:?}"))?;
            let action = self.nodes[&node_id]
                .actions
                .get("TAP")
                .cloned()
                .ok_or_else(|| format!("Node {id:?} lacks TAP action"))?;
            let state = self.state_for_node(node_id);
            self.try_run_request(
                &action,
                node_id,
                "tap".to_owned(),
                RawInput::Text(value.to_owned()),
                state,
            )
        }

        fn change_text(&mut self, id: &str, value: &str) {
            self.edit_event(id, "change", value);
        }

        fn input_text(&mut self, id: &str, value: &str) {
            self.edit_event(id, "input", value);
        }

        fn edit_event(&mut self, id: &str, event_name: &str, value: &str) {
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing Explorer node with id {id:?}"));
            let action = self.nodes[&node_id]
                .actions
                .get("CHANGE")
                .cloned()
                .unwrap_or_else(|| panic!("Node {id:?} lacks CHANGE action"));
            let state = self.state_for_node(node_id);
            self.run_request(
                &action,
                node_id,
                event_name.to_owned(),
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
            self.try_run_request(action, root_node, event_name, input_value, state)
                .unwrap_or_else(|err| panic!("Action {action} failed: {err}"));
        }

        fn try_run_request(
            &mut self,
            action: &str,
            root_node: u32,
            event_name: String,
            input_value: RawInput,
            state: Option<Vec<u8>>,
        ) -> Result<(), String> {
            let parsed =
                ActionRef::parse(action).map_err(|err| format!("Parse {action}: {err}"))?;
            let entry = self
                .registry
                .get(parsed.origin, parsed.name, Surface::Native)
                .map_err(|err| format!("Lookup {action}: {err}"))?;
            let state_body = if entry.requires_state() {
                state
                    .as_deref()
                    .map(|signed| verify_state(&self.ctx, signed))
                    .transpose()
                    .map_err(|err| err.to_string())?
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
            block_on_future_scoped(entry.call_raw(&call, event)).map_err(|err| err.to_string())?;
            let items = call.into_receiver().drain();
            let messages = prepare_messages(&self.ctx, items).map_err(|err| err.to_string())?;
            for message in messages {
                self.apply_message(message);
            }
            Ok(())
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

        fn open_clipboard_detail(&mut self) {
            self.tap("Clipboard");
        }
    }

    fn prop_value_text(value: &PropValueT) -> Option<String> {
        match value {
            PropValueT::Text(v) => v.v.clone(),
            PropValueT::Bool(v) => Some(v.v.to_string()),
            _ => None,
        }
    }

    fn verify_clipboard_detail<const SERVER: bool>() {
        let mut h = ExplorerHarness::new::<SERVER>();
        h.open_clipboard_detail();

        assert_eq!(h.text("panel-title"), "Clipboard");
        assert_eq!(
            h.text("panel-description"),
            "Copy text or generated values to the clipboard."
        );
        assert_eq!(h.text("clipboard-default-title"), "Default");
        assert_eq!(
            h.text("clipboard-default-description"),
            "Copies a value supplied by the application."
        );
        assert_eq!(h.text("clipboard-input-title"), "With Input");
        assert_eq!(
            h.text("clipboard-input-description"),
            "Copies the field's current value."
        );
        assert_eq!(h.node("clipboard-default-copy").kind, NodeKind::BUTTON);
        assert_eq!(
            h.prop("clipboard-default-copy", PropId::VALUE),
            Some("masked :false")
        );
        assert!(h.has_class("clipboard-default-copy", CLIPBOARD_VALUE_CLASS));
        assert_eq!(
            h.prop("clipboard-default-icon", PropId::SOURCE),
            Some("/explorer-media/copy.svg")
        );
        assert_eq!(h.node("clipboard-input").kind, NodeKind::TEXT_INPUT);
        assert_eq!(
            h.prop("clipboard-input", PropId::VALUE),
            Some("https://github.com")
        );
        assert_eq!(h.node("clipboard-copy").kind, NodeKind::BUTTON);
        assert_eq!(
            h.prop("clipboard-copy", PropId::VALUE),
            Some("https://github.com")
        );
        assert!(h.has_class("clipboard-copy", CLIPBOARD_VALUE_CLASS));
        assert_eq!(
            h.prop("clipboard-suffix-icon", PropId::SOURCE),
            Some("/explorer-media/copy.svg")
        );
        assert_eq!(h.prop("clipboard-notice", PropId::HIDDEN), Some("true"));

        h.tap("clipboard-default-copy");
        assert_ne!(h.prop("clipboard-notice", PropId::HIDDEN), Some("true"));
        assert_eq!(
            h.text("clipboard-confirmation"),
            "Copied value: masked :false"
        );

        h.change_text("clipboard-input", "  Résumé 42  ");
        assert_eq!(
            h.prop("clipboard-input", PropId::VALUE),
            Some("  Résumé 42  ")
        );
        assert_eq!(
            h.prop("clipboard-copy", PropId::VALUE),
            Some("  Résumé 42  ")
        );
        assert_eq!(
            h.text("clipboard-confirmation"),
            "Copied value: masked :false"
        );

        h.tap("clipboard-copy");
        assert_eq!(
            h.text("clipboard-confirmation"),
            "Copied value:   Résumé 42  "
        );

        h.input_text("clipboard-input", "");
        assert_eq!(h.prop("clipboard-copy", PropId::VALUE), Some(""));
        h.tap("clipboard-copy");
        assert_eq!(h.text("clipboard-confirmation"), "Copied value: ");

        let rejected = h.try_tap_with_value("clipboard-copy", "stale value");
        assert!(rejected.is_err(), "Reject mismatched copy value");
        assert_eq!(h.text("clipboard-confirmation"), "Copied value: ");
    }

    fn verify_clipboard_preview<const SERVER: bool>() {
        let mut h = ExplorerHarness::new::<SERVER>();
        h.change_text("component-search", "clipboard");
        assert_eq!(
            h.prop("gallery-clipboard-input", PropId::VALUE),
            Some("Project brief.pdf")
        );
        assert_eq!(
            h.prop("gallery-clipboard-copy", PropId::VALUE),
            Some("Project brief.pdf")
        );
        assert!(h.has_class("gallery-clipboard-copy", CLIPBOARD_VALUE_CLASS));
        assert_eq!(h.text("gallery-clipboard-confirmation"), "Ready to copy");

        h.input_text("gallery-clipboard-input", "Project brief.pdfsample");
        assert_eq!(
            h.prop("gallery-clipboard-copy", PropId::VALUE),
            Some("Project brief.pdfsample")
        );
        assert_eq!(h.text("gallery-clipboard-confirmation"), "Ready to copy");

        h.tap("gallery-clipboard-copy");
        assert_eq!(
            h.text("gallery-clipboard-confirmation"),
            "Copied: Project brief.pdfsample"
        );

        h.tap("gallery-clipboard-reset");
        assert_eq!(h.text("gallery-clipboard-confirmation"), "Ready to copy");
    }

    #[test]
    fn explorer_clipboard_detail_and_preview_work_in_local_and_server_modes() {
        verify_clipboard_detail::<false>();
        verify_clipboard_detail::<true>();
        verify_clipboard_preview::<false>();
        verify_clipboard_preview::<true>();
    }
}
