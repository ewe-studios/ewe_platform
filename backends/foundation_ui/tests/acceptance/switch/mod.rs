//! Verify `Switch`, `SwitchSize`, `SwitchColor`, and `SwitchState` contracts and Explorer flows.

use foundation_ui::{
    components::{Switch, SwitchColor, SwitchSize},
    shared::ui_base::SwitchState,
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

#[test]
fn switch_states_sizes_colors_labels_and_action_bindings() {
    assert_eq!(SwitchSize::default(), SwitchSize::Medium);
    assert_eq!(SwitchColor::default(), SwitchColor::Primary);

    // Verify SwitchState accepts changes only when enabled and only when the value differs.
    let mut enabled_state = SwitchState {
        checked: false,
        enabled: true,
    };
    assert!(!enabled_state.request(false));
    assert!(!enabled_state.checked);
    assert!(enabled_state.request(true));
    assert!(enabled_state.checked);
    assert!(!enabled_state.request(true));
    assert!(enabled_state.request(false));
    assert!(!enabled_state.checked);

    let mut locked_state = SwitchState {
        checked: true,
        enabled: false,
    };
    assert!(!locked_state.request(false));
    assert!(locked_state.checked);
    assert!(!locked_state.request(true));
    assert!(locked_state.checked);

    // Verify every SwitchSize variant and omitted default size.
    let sizes = [
        (None, None),
        (Some(SwitchSize::XSmall), Some("switch-xsmall")),
        (Some(SwitchSize::Small), Some("switch-small")),
        (Some(SwitchSize::Medium), Some("switch-medium")),
        (Some(SwitchSize::Large), Some("switch-large")),
    ];
    for (size, expected_class) in sizes {
        let mut control = Switch::new("opt-size", "Sized switch", "host:toggle");
        if let Some(size) = size {
            control = control.with_size(size);
        }
        let view = control.render(SwitchState {
            checked: false,
            enabled: true,
        });
        assert_eq!(view.tag, Some(HtmlTag::from_name("Toggle")));
        assert_eq!(attr(&view, "id"), Some("opt-size"));
        assert_eq!(attr(&view, "a11y_label"), Some("Sized switch"));
        assert_eq!(attr(&view, "checked"), Some("false"));
        assert_eq!(attr(&view, "enabled"), Some("true"));
        assert_eq!(attr(&view, "ewe:on:change"), Some("host:toggle"));
        assert!(view.parts.is_empty());
        assert!(view.children.is_empty());
        if let Some(class) = expected_class {
            assert_eq!(attr(&view, "class"), Some(class));
        } else {
            assert_eq!(attr(&view, "class"), None);
        }
    }

    // Verify every SwitchColor variant and Primary class omission.
    let colors = [
        (SwitchColor::Primary, None),
        (SwitchColor::Success, Some("switch-success")),
        (SwitchColor::Destructive, Some("switch-destructive")),
        (SwitchColor::Neutral, Some("switch-neutral")),
    ];
    for (color, expected_class) in colors {
        let view = Switch::new("opt-color", "Color switch", "host:toggle")
            .with_color(color)
            .render(SwitchState {
                checked: true,
                enabled: true,
            });
        assert_eq!(attr(&view, "checked"), Some("true"));
        if let Some(class) = expected_class {
            assert_eq!(attr(&view, "class"), Some(class));
        } else {
            assert_eq!(attr(&view, "class"), None);
        }
    }

    // Verify without_label, size, color, and action state compose cleanly.
    let bare = Switch::new("opt-bare", "Product updates", "server:toggle")
        .with_size(SwitchSize::Large)
        .with_color(SwitchColor::Success)
        .without_label()
        .with_action_state()
        .render(SwitchState {
            checked: true,
            enabled: true,
        });
    assert_eq!(attr(&bare, "a11y_label"), Some("Product updates"));
    assert_eq!(attr(&bare, "checked"), Some("true"));
    assert_eq!(attr(&bare, "enabled"), Some("true"));
    assert_eq!(attr(&bare, "ewe:on:change"), Some("server:toggle"));
    assert!(has_class(&bare, "switch-large"));
    assert!(has_class(&bare, "switch-success"));
    assert!(has_class(&bare, "switch-bare"));
    assert_eq!(bare.parts, [Part::state_marker(0)]);

    // Verify disabled switches keep visible checked states and omit change bindings and state markers.
    for checked in [true, false] {
        let disabled = Switch::new("opt-locked", "Locked preference", "server:locked")
            .with_size(SwitchSize::Small)
            .with_color(SwitchColor::Neutral)
            .without_label()
            .with_action_state()
            .render(SwitchState {
                checked,
                enabled: false,
            });
        assert_eq!(
            attr(&disabled, "checked"),
            Some(if checked { "true" } else { "false" })
        );
        assert_eq!(attr(&disabled, "enabled"), Some("false"));
        assert_eq!(attr(&disabled, "ewe:on:change"), None);
        assert!(disabled.parts.is_empty());
        assert!(has_class(&disabled, "switch-small"));
        assert!(has_class(&disabled, "switch-neutral"));
        assert!(has_class(&disabled, "switch-bare"));
    }
}

#[cfg(feature = "web")]
mod web_switch {
    use std::{cell::RefCell, rc::Rc};

    use foundation_ui::web::{switch, SwitchConfig};
    use foundation_ui_wire::{OperationT, WebOperationT as Web};
    use foundation_wasm_ui::App;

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
    fn web_switch_signals_and_configuration_attributes() {
        let (app, sent) = App::mock();
        let (ctx, rcv) = app.context();

        let (checked, set_checked) = ctx.signal(false);
        let root = switch(
            &ctx,
            &rcv,
            SwitchConfig {
                name: "updates".into(),
                value: "enabled".into(),
                disabled: false,
                readonly: false,
                required: true,
                class: Some("custom-switch".into()),
                id: Some("web-switch-updates".into()),
            },
            &checked,
            set_checked.clone(),
        );
        assert_eq!(root.tag.as_ref().and_then(|t| t.name()), Some("span"));
        app.stabilize().unwrap();

        let has_attr = |list: &[OperationT], attr_name: &str, expected: Option<&str>| {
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
                        && row.value.as_deref() == expected
                )
            })
        };

        let ops = all_ops(&sent);
        assert!(has_attr(&ops, "role", Some("switch")));
        assert!(has_attr(&ops, "data-unchecked", Some("")));
        assert!(has_attr(&ops, "data-required", Some("")));

        // Verify signal transition switches presence attributes from unchecked to checked.
        set_checked.set(true);
        app.stabilize().unwrap();
        let updated = all_ops(&sent);
        assert!(has_attr(&updated, "data-checked", Some("")));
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

    fn assert_switch(
        app: &ExplorerHarness,
        id: &str,
        checked: bool,
        enabled: bool,
        expected_a11y_label: &str,
        expected_color_class: Option<&str>,
    ) {
        assert_eq!(app.node(id).kind, NodeKind::TOGGLE, "{id}");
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
            app.prop(id, PropId::ENABLED),
            Some(if enabled { "true" } else { "false" }),
            "{id}"
        );
        assert_eq!(app.node(id).actions.contains_key("CHANGE"), enabled, "{id}");
        if let Some(color_class) = expected_color_class {
            assert!(app.has_class(id, "switch-bare"), "{id} bare");
            assert!(app.has_class(id, color_class), "{id} {color_class}");
        } else {
            assert!(
                app.has_class(id, "explorer-preview-switch"),
                "{id} preview class"
            );
        }
    }

    fn verify_switch_explorer_flow<const SERVER: bool>() {
        let mut app = ExplorerHarness::new::<SERVER>();

        // Verify catalog preview initial state and callback transition.
        assert_switch(
            &app,
            "gallery-switch-enabled",
            true,
            true,
            "Product updates",
            None,
        );
        app.change_checked("gallery-switch-enabled", false);
        assert_switch(
            &app,
            "gallery-switch-enabled",
            false,
            true,
            "Product updates",
            None,
        );
        app.change_checked("gallery-switch-enabled", true);
        assert_switch(
            &app,
            "gallery-switch-enabled",
            true,
            true,
            "Product updates",
            None,
        );

        // Open the Switch detail panel and verify header copy and toolbar state.
        app.tap("Switch");
        assert_eq!(app.text("panel-title"), "Switch");
        assert_eq!(
            app.text("panel-description"),
            "Turn a preference on or off."
        );
        assert_eq!(app.text("switch-status"), "Product updates are on");
        assert_eq!(app.text("switch-activation-count"), "Accepted changes: 2");
        assert_eq!(app.text("switch-size"), "Size: Medium");
        assert!(!app.has("switch-size-choices"));

        // Verify all four section headings, descriptions, and frames.
        for (heading_id, heading, desc_id, desc, frame_id) in [
            (
                "switch-default-heading",
                "Default",
                "switch-default-description",
                "Switches work well in a compact settings list.",
                "switch-default-frame",
            ),
            (
                "switch-long-heading",
                "Long labels",
                "switch-long-description",
                "Long setting names wrap while the track keeps its size.",
                "switch-long-frame",
            ),
            (
                "switch-disabled-sec-heading",
                "Disabled",
                "switch-disabled-sec-description",
                "Unavailable switches preserve their current value.",
                "switch-disabled-sec-frame",
            ),
            (
                "switch-color-heading",
                "Color",
                "switch-color-description",
                "Semantic colors can reinforce the setting state.",
                "switch-color-frame",
            ),
        ] {
            assert_eq!(app.text(heading_id), heading);
            assert_eq!(app.text(desc_id), desc);
            assert!(app.has(frame_id));
        }

        // Verify every Switch control renders its expected initial state, color, and editability.
        let controls = [
            (
                "switch-enabled",
                true,
                true,
                "Product updates",
                "switch-neutral",
            ),
            (
                "switch-security",
                false,
                true,
                "Security alerts",
                "switch-neutral",
            ),
            (
                "switch-transcribe",
                false,
                true,
                "Automatically transcribe downloaded episodes",
                "switch-neutral",
            ),
            (
                "switch-download",
                true,
                false,
                "Automatically download new episodes",
                "switch-neutral",
            ),
            (
                "switch-locked",
                true,
                false,
                "Locked preference",
                "switch-neutral",
            ),
            (
                "switch-airplane",
                true,
                false,
                "Airplane mode",
                "switch-neutral",
            ),
            ("switch-success", true, true, "Success", "switch-success"),
            (
                "switch-destructive",
                false,
                true,
                "Destructive",
                "switch-destructive",
            ),
            ("switch-disabled", true, false, "Disabled", "switch-success"),
        ];
        for (id, checked, enabled, label, color) in controls {
            assert_switch(&app, id, checked, enabled, label, Some(color));
        }

        // Verify disabled switches reject changes and invalid inputs fail cleanly.
        for locked in [
            "switch-download",
            "switch-locked",
            "switch-airplane",
            "switch-disabled",
        ] {
            assert!(app.try_change_raw(locked, "false").is_err(), "{locked}");
        }
        assert!(app.try_change_raw("switch-enabled", "invalid").is_err());
        assert_eq!(app.text("switch-activation-count"), "Accepted changes: 2");

        // Verify toggling each enabled switch updates only that switch and increments count once.
        app.change_checked("switch-enabled", false);
        assert_eq!(app.text("switch-status"), "Product updates are off");
        assert_eq!(app.text("switch-activation-count"), "Accepted changes: 3");
        app.change_checked("switch-enabled", false);
        assert_eq!(app.text("switch-activation-count"), "Accepted changes: 3");

        app.change_checked("switch-security", true);
        app.change_checked("switch-transcribe", true);
        app.change_checked("switch-success", false);
        app.change_checked("switch-destructive", true);
        assert_eq!(app.text("switch-activation-count"), "Accepted changes: 7");

        assert_switch(
            &app,
            "switch-enabled",
            false,
            true,
            "Product updates",
            Some("switch-neutral"),
        );
        assert_switch(
            &app,
            "switch-security",
            true,
            true,
            "Security alerts",
            Some("switch-neutral"),
        );
        assert_switch(
            &app,
            "switch-transcribe",
            true,
            true,
            "Automatically transcribe downloaded episodes",
            Some("switch-neutral"),
        );
        assert_switch(
            &app,
            "switch-success",
            false,
            true,
            "Success",
            Some("switch-success"),
        );
        assert_switch(
            &app,
            "switch-destructive",
            true,
            true,
            "Destructive",
            Some("switch-destructive"),
        );

        // Verify every size option updates all switch size classes while preserving values.
        for (size_id, label, class) in [
            ("switch-size-xsmall", "Size: XSmall", "switch-xsmall"),
            ("switch-size-small", "Size: Small", "switch-small"),
            ("switch-size-medium", "Size: Medium", "switch-medium"),
            ("switch-size-large", "Size: Large", "switch-large"),
        ] {
            app.tap("switch-size");
            assert!(app.has("switch-size-choices"));
            app.tap(size_id);
            assert!(!app.has("switch-size-choices"));
            assert_eq!(app.text("switch-size"), label);
            for (id, ..) in controls {
                assert!(app.has_class(id, class), "{id} {class}");
            }
            assert_switch(
                &app,
                "switch-enabled",
                false,
                true,
                "Product updates",
                Some("switch-neutral"),
            );
            assert_switch(
                &app,
                "switch-destructive",
                true,
                true,
                "Destructive",
                Some("switch-destructive"),
            );
        }

        // Verify returning to the catalog syncs the preview and re-opening keeps size and values.
        app.tap("panel-back");
        assert_switch(
            &app,
            "gallery-switch-enabled",
            false,
            true,
            "Product updates",
            None,
        );
        app.tap("Switch");
        assert_eq!(app.text("switch-size"), "Size: Large");
        assert_eq!(app.text("switch-status"), "Product updates are off");
        assert_eq!(app.text("switch-activation-count"), "Accepted changes: 7");
    }

    #[test]
    fn switch_explorer_local_and_server_flows_succeed() {
        verify_switch_explorer_flow::<false>();
        verify_switch_explorer_flow::<true>();
    }
}
