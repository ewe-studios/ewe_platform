//! Verify `Checkbox`, `CheckboxSize`, and `CheckState` contracts, variants, groups, and flows.

use foundation_ui::{
    components::{Checkbox, CheckboxSize},
    shared::ui_base::CheckState,
};
use foundation_ui_traits::{Html, HtmlTag, Part};

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn has_class(node: &Html, expected: &str) -> bool {
    attr(node, "class").is_some_and(|classes| classes.split_whitespace().any(|c| c == expected))
}

fn text_content(node: &Html) -> Option<&str> {
    node.children
        .iter()
        .find_map(|child| child.text.as_deref())
        .or(node.text.as_deref())
}

#[test]
fn checkbox_states_sizes_labels_disabled_and_action_bindings() {
    assert_eq!(CheckState::default(), CheckState::Unchecked);
    assert_eq!(CheckboxSize::default(), CheckboxSize::Medium);

    // Verify CheckState activation transitions across all three states.
    assert_eq!(CheckState::Unchecked.activate(), CheckState::Checked);
    assert_eq!(CheckState::Checked.activate(), CheckState::Unchecked);
    assert_eq!(CheckState::Indeterminate.activate(), CheckState::Checked);

    // Verify group state derivation for empty, partial, full, and unknown keys.
    let group = ["readme", "cargo", "main"];
    assert_eq!(CheckState::for_group(&[], &group), CheckState::Unchecked);
    assert_eq!(
        CheckState::for_group(&["readme"], &group),
        CheckState::Indeterminate
    );
    assert_eq!(
        CheckState::for_group(&["readme", "cargo"], &group),
        CheckState::Indeterminate
    );
    assert_eq!(
        CheckState::for_group(&["readme", "cargo", "main"], &group),
        CheckState::Checked
    );
    assert_eq!(
        CheckState::for_group(&["extra"], &group),
        CheckState::Indeterminate
    );
    assert_eq!(
        CheckState::for_group(&["extra", "readme", "cargo", "main"], &group),
        CheckState::Checked
    );

    // Verify every CheckboxSize variant and omitted size with utility classes.
    let sizes = [
        (None, None),
        (Some(CheckboxSize::XSmall), Some("checkbox-xsmall")),
        (Some(CheckboxSize::Small), Some("checkbox-small")),
        (Some(CheckboxSize::Medium), Some("checkbox-medium")),
        (Some(CheckboxSize::Large), Some("checkbox-large")),
    ];
    for (size, expected_class) in sizes {
        let mut checkbox = Checkbox::new("opt-size", "Sized option", "host:toggle")
            .with_utility_classes("kit-checkbox");
        if let Some(size) = size {
            checkbox = checkbox.with_size(size);
        }
        let view = checkbox.render(CheckState::Unchecked, true);
        assert_eq!(view.tag, Some(HtmlTag::from_name("Checkbox")));
        assert_eq!(attr(&view, "id"), Some("opt-size"));
        assert_eq!(attr(&view, "a11y_label"), Some("Sized option"));
        assert_eq!(attr(&view, "checked"), Some("false"));
        assert_eq!(attr(&view, "indeterminate"), Some("false"));
        assert_eq!(attr(&view, "enabled"), Some("true"));
        assert_eq!(attr(&view, "ewe:on:change"), Some("host:toggle"));
        assert!(has_class(&view, "kit-checkbox"));
        if let Some(class) = expected_class {
            assert!(has_class(&view, class));
        } else {
            assert_eq!(attr(&view, "class"), Some("kit-checkbox"));
        }
        assert!(view.children.is_empty());
    }

    // Verify empty utility classes are omitted when no size is configured.
    let plain = Checkbox::new("opt-plain", "Plain", "host:toggle")
        .with_utility_classes("")
        .render(CheckState::Checked, true);
    assert_eq!(attr(&plain, "class"), None);
    assert_eq!(attr(&plain, "checked"), Some("true"));
    assert_eq!(attr(&plain, "indeterminate"), Some("false"));

    // Verify visible label, action state marker, and indeterminate rendering when enabled.
    let labeled = Checkbox::new("opt-mixed", "All files", "server:toggle")
        .with_size(CheckboxSize::Medium)
        .with_visible_label()
        .with_action_state()
        .render(CheckState::Indeterminate, true);
    assert_eq!(attr(&labeled, "checked"), Some("false"));
    assert_eq!(attr(&labeled, "indeterminate"), Some("true"));
    assert_eq!(attr(&labeled, "enabled"), Some("true"));
    assert_eq!(attr(&labeled, "ewe:on:change"), Some("server:toggle"));
    assert_eq!(labeled.parts, [Part::state_marker(0)]);
    assert_eq!(text_content(&labeled), Some("All files"));

    // Verify disabled checkboxes keep visible states and omit change bindings and state markers.
    for (state, expected_checked, expected_indeterminate) in [
        (CheckState::Checked, "true", "false"),
        (CheckState::Unchecked, "false", "false"),
        (CheckState::Indeterminate, "false", "true"),
    ] {
        let disabled = Checkbox::new("opt-locked", "Locked option", "server:locked")
            .with_visible_label()
            .with_action_state()
            .render(state, false);
        assert_eq!(attr(&disabled, "checked"), Some(expected_checked));
        assert_eq!(
            attr(&disabled, "indeterminate"),
            Some(expected_indeterminate)
        );
        assert_eq!(attr(&disabled, "enabled"), Some("false"));
        assert_eq!(attr(&disabled, "ewe:on:change"), None);
        assert!(disabled.parts.is_empty());
        assert_eq!(text_content(&disabled), Some("Locked option"));
    }
}

#[cfg(feature = "web")]
mod web_checkbox {
    use std::{cell::RefCell, rc::Rc};

    use foundation_ui::web::{
        checkbox, checkbox_group, parent_check_state, CheckState, CheckboxConfig,
        CheckboxGroupConfig, CheckboxSlots,
    };
    use foundation_ui_traits::Html;
    use foundation_ui_wire::{OperationT, WebOperationT as Web};
    use foundation_wasm_ui::{App, Slot};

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

    #[test]
    fn web_checkbox_signals_group_and_computed_parent_state() {
        assert_eq!(CheckState::Checked.aria(), "true");
        assert_eq!(CheckState::Unchecked.aria(), "false");
        assert_eq!(CheckState::Indeterminate.aria(), "mixed");

        let (app, sent) = App::mock();
        let (ctx, rcv) = app.context();

        let (selected, set_selected) = ctx.signal::<Vec<String>>(vec!["readme".to_owned()]);
        let parent_state = parent_check_state(
            &ctx,
            &selected,
            vec!["readme".to_owned(), "cargo".to_owned()],
        );
        assert_eq!(parent_state.get(), CheckState::Indeterminate);

        let (single_state, set_single) = ctx.signal(CheckState::Indeterminate);
        let group = checkbox_group(
            &ctx,
            &rcv,
            CheckboxGroupConfig {
                disabled: false,
                class: Some("custom-checkbox-group".into()),
                aria_label: Some("Project options".into()),
            },
            vec![Slot::from(checkbox(
                &ctx,
                &rcv,
                CheckboxConfig {
                    name: "updates".into(),
                    value: "yes".into(),
                    disabled: false,
                    id: Some("web-checkbox-updates".into()),
                    class: Some("custom-checkbox".into()),
                },
                &single_state,
                set_single.clone(),
                CheckboxSlots {
                    indicator: Some(Slot::from(Html::text("✓"))),
                },
            ))],
        );
        assert_eq!(group.tag.as_ref().and_then(|t| t.name()), Some("div"));
        app.stabilize().unwrap();

        let ops = all_ops(&sent);
        let has_attr = |list: &[OperationT], attr_name: &str, expected: &str| {
            list.iter().any(|op| {
                matches!(
                    op,
                    OperationT {
                        web: Web::WebSetAttribute(ref row),
                        ..
                    } if wire_name(
                        row.attr_id,
                        row.custom_attr.as_deref(),
                        foundation_ui_traits::ATTR_NAMES,
                    ) == Some(attr_name)
                        && row.value.as_deref() == Some(expected)
                )
            })
        };

        assert!(has_attr(&ops, "role", "group"));
        assert!(has_attr(&ops, "aria-label", "Project options"));
        assert!(has_attr(&ops, "aria-checked", "mixed"));
        assert!(has_attr(&ops, "data-indeterminate", ""));

        // Verify signal transition updates aria-checked from mixed to true and then false.
        set_single.set(single_state.get().activate());
        app.stabilize().unwrap();
        assert!(has_attr(&all_ops(&sent), "aria-checked", "true"));

        set_single.set(single_state.get().activate());
        app.stabilize().unwrap();
        assert!(has_attr(&all_ops(&sent), "aria-checked", "false"));

        // Verify computed parent state updates across checked, indeterminate, and unchecked child sets.
        set_selected.set(vec!["readme".to_owned(), "cargo".to_owned()]);
        app.stabilize().unwrap();
        assert_eq!(parent_state.get(), CheckState::Checked);
        set_selected.set(Vec::new());
        app.stabilize().unwrap();
        assert_eq!(parent_state.get(), CheckState::Unchecked);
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
        LengthUnit, MessageT, MountSurface, NodeKind, PlacementKind, Platform, PropId, PropValueT,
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

        fn has(&self, id: &str) -> bool {
            self.find_id(id).is_some()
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

        fn change_checked(&mut self, id: &str, checked: bool) {
            self.try_change_raw(id, if checked { "true" } else { "false" })
                .unwrap_or_else(|err| panic!("Change {id:?} failed: {err}"));
        }

        fn try_change_raw(&mut self, id: &str, raw_value: &str) -> Result<(), String> {
            let node_id = self
                .find_id(id)
                .ok_or_else(|| format!("Missing node {id:?}"))?;
            let action = self.nodes[&node_id]
                .actions
                .get("CHANGE")
                .cloned()
                .ok_or_else(|| format!("Node {id:?} lacks CHANGE action"))?;
            let state = self.state_for_node(node_id);
            self.try_run_request(
                &action,
                node_id,
                "change".to_owned(),
                RawInput::Text(raw_value.to_owned()),
                state,
            )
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

    fn prop_value_text(value: &PropValueT) -> Option<String> {
        match value {
            PropValueT::Length(v) => {
                let length = v.v.as_ref()?;
                match length.unit {
                    LengthUnit::Point => Some(format!("{}pt", length.value)),
                    LengthUnit::Percent => Some(format!("{}%", length.value)),
                    LengthUnit::Auto => Some("auto".to_owned()),
                    _ => None,
                }
            }
            PropValueT::FontToken(v) => Some(format!("font:{}", v.id)),
            PropValueT::ColorToken(v) => Some(format!("color:{}", v.id)),
            PropValueT::Alignment(v) => v.v.variant_name().map(ToOwned::to_owned),
            PropValueT::Axis(v) => v.v.variant_name().map(ToOwned::to_owned),
            PropValueT::Bool(v) => Some(v.v.to_string()),
            PropValueT::Text(v) => v.v.clone(),
            _ => None,
        }
    }

    fn assert_checkbox(
        app: &ExplorerHarness,
        id: &str,
        checked: bool,
        indeterminate: bool,
        enabled: bool,
        expected_a11y_label: &str,
    ) {
        assert_eq!(app.node(id).kind, NodeKind::CHECKBOX, "{id}");
        assert_eq!(
            app.prop(id, PropId::A11Y_LABEL),
            Some(expected_a11y_label),
            "{id}"
        );
        assert_eq!(
            app.prop(id, PropId::CHECKED),
            Some(if checked { "true" } else { "false" }),
            "{id}"
        );
        assert_eq!(
            app.prop(id, PropId::INDETERMINATE),
            Some(if indeterminate { "true" } else { "false" }),
            "{id}"
        );
        assert_eq!(
            app.prop(id, PropId::ENABLED),
            Some(if enabled { "true" } else { "false" }),
            "{id}"
        );
        assert_eq!(app.node(id).actions.contains_key("CHANGE"), enabled, "{id}");
    }

    fn verify_checkbox_explorer_flow<const SERVER: bool>() {
        let mut app = ExplorerHarness::new::<SERVER>();

        // Verify catalog preview initial selection, locked item, and group callbacks.
        assert_checkbox(
            &app,
            "gallery-checkbox-all",
            false,
            false,
            true,
            "All files",
        );
        assert_checkbox(&app, "gallery-checkbox-notes", false, false, true, "Notes");
        assert_checkbox(
            &app,
            "gallery-checkbox-photos",
            false,
            false,
            true,
            "Photos",
        );
        assert_checkbox(
            &app,
            "gallery-checkbox-locked",
            true,
            false,
            false,
            "Locked file",
        );
        assert!(app
            .try_change_raw("gallery-checkbox-locked", "false")
            .is_err());
        assert_eq!(
            app.text("gallery-checkbox-selected-count"),
            "Selected 0 of 2"
        );
        assert_eq!(
            app.text("gallery-checkbox-activation-count"),
            "Checkbox activations: 0"
        );

        app.change_checked("gallery-checkbox-notes", true);
        assert_checkbox(&app, "gallery-checkbox-all", false, true, true, "All files");
        assert_checkbox(&app, "gallery-checkbox-notes", true, false, true, "Notes");
        assert_eq!(
            app.text("gallery-checkbox-selected-count"),
            "Selected 1 of 2"
        );
        assert_eq!(
            app.text("gallery-checkbox-activation-count"),
            "Checkbox activations: 1"
        );

        app.change_checked("gallery-checkbox-all", true);
        assert_checkbox(&app, "gallery-checkbox-all", true, false, true, "All files");
        assert_checkbox(&app, "gallery-checkbox-notes", true, false, true, "Notes");
        assert_checkbox(&app, "gallery-checkbox-photos", true, false, true, "Photos");
        assert_eq!(
            app.text("gallery-checkbox-selected-count"),
            "Selected 2 of 2"
        );

        app.tap("gallery-checkbox-reset");
        assert_checkbox(
            &app,
            "gallery-checkbox-all",
            false,
            false,
            true,
            "All files",
        );
        assert_eq!(
            app.text("gallery-checkbox-selected-count"),
            "Selected 0 of 2"
        );
        assert_eq!(
            app.text("gallery-checkbox-activation-count"),
            "Checkbox activations: 0"
        );

        // Open the Checkbox detail panel and verify all section copy and initial states.
        app.tap("Checkbox");
        assert_eq!(app.text("panel-title"), "Checkbox");
        assert_eq!(app.text("checkbox-size"), "Size: Medium");
        assert!(!app.has("checkbox-size-menu-entries"));

        for (title_id, title, desc_id, desc, frame_id) in [
            (
                "checkbox-default-title",
                "Default",
                "checkbox-default-description",
                "Checked and unchecked options can be mixed freely.",
                "checkbox-default-frame",
            ),
            (
                "checkbox-unlabelled-title",
                "Without label",
                "checkbox-unlabelled-description",
                "The label can be supplied by surrounding content.",
                "checkbox-unlabelled-frame",
            ),
            (
                "checkbox-indeterminate-title",
                "Indeterminate",
                "checkbox-indeterminate-description",
                "A group checkbox shows a dash while only some items are checked.",
                "checkbox-indeterminate-frame",
            ),
            (
                "checkbox-disabled-title",
                "Disabled",
                "checkbox-disabled-description",
                "Both checked and unchecked values remain visible.",
                "checkbox-disabled-frame",
            ),
            (
                "checkbox-labels-title",
                "Labels",
                "checkbox-labels-description",
                "Labels can wrap and include supporting content.",
                "checkbox-labels-frame",
            ),
        ] {
            assert_eq!(app.text(title_id), title);
            assert_eq!(app.text(desc_id), desc);
            assert!(app.has(frame_id));
        }

        assert_checkbox(
            &app,
            "checkbox-updates",
            false,
            false,
            true,
            "Product updates",
        );
        assert_checkbox(
            &app,
            "checkbox-remember",
            true,
            false,
            true,
            "Remember this device",
        );
        assert_checkbox(
            &app,
            "checkbox-unlabelled",
            false,
            false,
            true,
            "Select item",
        );
        assert_eq!(app.text("checkbox-unlabelled"), "");
        assert_checkbox(&app, "checkbox-all", false, true, true, "All files");
        assert_checkbox(&app, "checkbox-readme", true, false, true, "README.md");
        assert_checkbox(&app, "checkbox-cargo", false, false, true, "Cargo.toml");
        assert_checkbox(&app, "checkbox-main", false, false, true, "main.rs");
        assert_checkbox(&app, "checkbox-disabled-on", true, false, false, "Checked");
        assert_checkbox(
            &app,
            "checkbox-disabled-off",
            false,
            false,
            false,
            "Unchecked",
        );
        assert_checkbox(
            &app,
            "checkbox-automatic",
            false,
            false,
            true,
            "Automatic updates",
        );
        assert_checkbox(
            &app,
            "checkbox-notify",
            false,
            false,
            true,
            "Notify me when a new device signs in to my account",
        );
        assert_checkbox(
            &app,
            "checkbox-terms",
            false,
            false,
            true,
            "Accept the terms",
        );

        // Verify disabled checkboxes reject change actions and invalid values fail cleanly.
        assert!(app.try_change_raw("checkbox-disabled-on", "false").is_err());
        assert!(app.try_change_raw("checkbox-disabled-off", "true").is_err());
        assert!(app.try_change_raw("checkbox-updates", "invalid").is_err());

        // Verify independent options toggle cleanly and preserve other options.
        app.change_checked("checkbox-updates", true);
        app.change_checked("checkbox-remember", false);
        app.change_checked("checkbox-unlabelled", true);
        app.change_checked("checkbox-notify", true);
        app.change_checked("checkbox-terms", true);
        assert_checkbox(
            &app,
            "checkbox-updates",
            true,
            false,
            true,
            "Product updates",
        );
        assert_checkbox(
            &app,
            "checkbox-remember",
            false,
            false,
            true,
            "Remember this device",
        );
        assert_checkbox(
            &app,
            "checkbox-unlabelled",
            true,
            false,
            true,
            "Select item",
        );
        assert_checkbox(
            &app,
            "checkbox-notify",
            true,
            false,
            true,
            "Notify me when a new device signs in to my account",
        );
        assert_checkbox(
            &app,
            "checkbox-terms",
            true,
            false,
            true,
            "Accept the terms",
        );

        // Verify supporting help button toggles Automatic updates and terms link keeps Terms state.
        assert!(app.has_class("checkbox-automatic-help", "skip-tab"));
        assert!(!app.has_class("checkbox-updates", "skip-tab"));
        app.tap("checkbox-automatic-help");
        assert_checkbox(
            &app,
            "checkbox-automatic",
            true,
            false,
            true,
            "Automatic updates",
        );
        app.tap("checkbox-terms-link");
        assert_checkbox(
            &app,
            "checkbox-terms",
            true,
            false,
            true,
            "Accept the terms",
        );

        // Verify indeterminate project group transitions from mixed -> checked -> unchecked -> mixed.
        app.change_checked("checkbox-cargo", true);
        assert_checkbox(&app, "checkbox-all", false, true, true, "All files");
        app.change_checked("checkbox-main", true);
        assert_checkbox(&app, "checkbox-all", true, false, true, "All files");
        app.change_checked("checkbox-all", false);
        assert_checkbox(&app, "checkbox-all", false, false, true, "All files");
        assert_checkbox(&app, "checkbox-readme", false, false, true, "README.md");
        assert_checkbox(&app, "checkbox-cargo", false, false, true, "Cargo.toml");
        assert_checkbox(&app, "checkbox-main", false, false, true, "main.rs");
        app.change_checked("checkbox-all", true);
        assert_checkbox(&app, "checkbox-all", true, false, true, "All files");
        assert_checkbox(&app, "checkbox-readme", true, false, true, "README.md");
        assert_checkbox(&app, "checkbox-cargo", true, false, true, "Cargo.toml");
        assert_checkbox(&app, "checkbox-main", true, false, true, "main.rs");
        app.change_checked("checkbox-cargo", false);
        app.change_checked("checkbox-main", false);
        assert_checkbox(&app, "checkbox-all", false, true, true, "All files");

        // Verify every size option updates size classes while preserving checked states.
        for (id, label, class) in [
            ("checkbox-size-xsmall", "Size: XSmall", "checkbox-xsmall"),
            ("checkbox-size-small", "Size: Small", "checkbox-small"),
            ("checkbox-size-medium", "Size: Medium", "checkbox-medium"),
            ("checkbox-size-large", "Size: Large", "checkbox-large"),
        ] {
            app.tap("checkbox-size");
            assert!(app.has("checkbox-size-menu-entries"));
            app.tap(id);
            assert!(!app.has("checkbox-size-menu-entries"));
            assert_eq!(app.text("checkbox-size"), label);
            for checkbox_id in [
                "checkbox-updates",
                "checkbox-remember",
                "checkbox-unlabelled",
                "checkbox-all",
                "checkbox-readme",
                "checkbox-disabled-on",
                "checkbox-disabled-off",
                "checkbox-automatic",
                "checkbox-notify",
                "checkbox-terms",
            ] {
                assert!(app.has_class(checkbox_id, class), "{checkbox_id} {class}");
            }
            assert_checkbox(
                &app,
                "checkbox-updates",
                true,
                false,
                true,
                "Product updates",
            );
            assert_checkbox(&app, "checkbox-all", false, true, true, "All files");
        }

        // Verify navigation back and re-open preserves detail selection.
        app.tap("panel-back");
        app.tap("Checkbox");
        assert_checkbox(
            &app,
            "checkbox-updates",
            true,
            false,
            true,
            "Product updates",
        );
        assert_checkbox(&app, "checkbox-all", false, true, true, "All files");
    }

    #[test]
    fn checkbox_explorer_local_and_server_flows_succeed() {
        verify_checkbox_explorer_flow::<false>();
        verify_checkbox_explorer_flow::<true>();
    }
}
