//! Verify `Radio`, `RadioSize`, and `RadioGroup` contracts, variants, orientations, and states.

use foundation_ui::{
    components::{Radio, RadioGroup, RadioSize},
    shared::ui_base::RADIO_GROUP_CLASS,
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

fn text_content(node: &Html) -> Option<&str> {
    node.children
        .iter()
        .find_map(|child| child.text.as_deref())
        .or(node.text.as_deref())
}

#[test]
fn radio_sizes_descriptions_utility_classes_and_action_bindings() {
    // Verify size class mapping across every RadioSize variant and default omitted size.
    let sizes = [
        (None, None),
        (Some(RadioSize::XSmall), Some("radio-size-xsmall")),
        (Some(RadioSize::Small), Some("radio-size-small")),
        (Some(RadioSize::Medium), Some("radio-size-medium")),
        (Some(RadioSize::Large), Some("radio-size-large")),
    ];
    for (size, expected_class) in sizes {
        let mut radio = Radio::new("opt-size", "Sized option", "sized", "host:select")
            .with_utility_classes("custom-radio");
        if let Some(size) = size {
            radio = radio.with_size(size);
        }
        let view = radio.render(false, true);
        assert_eq!(view.tag, Some(HtmlTag::from_name("Radio")));
        assert_eq!(attr(&view, "id"), Some("opt-size"));
        assert_eq!(attr(&view, "a11y_label"), Some("Sized option"));
        assert_eq!(attr(&view, "value"), Some("sized"));
        assert_eq!(attr(&view, "checked"), Some("false"));
        assert_eq!(attr(&view, "enabled"), Some("true"));
        assert_eq!(attr(&view, "ewe:on:tap"), Some("host:select"));
        assert!(has_class(&view, "custom-radio"));
        if let Some(class) = expected_class {
            assert!(has_class(&view, class));
        } else {
            assert_eq!(attr(&view, "class"), Some("custom-radio"));
        }
        assert!(view.children.is_empty());
    }

    // Verify empty utility classes are omitted cleanly.
    let plain = Radio::new("opt-plain", "Plain", "plain", "host:select")
        .with_utility_classes("")
        .render(false, true);
    assert_eq!(attr(&plain, "class"), None);

    // Verify description renders a single named child Text node.
    let described = Radio::new("opt-desc", "Express delivery", "express", "host:select")
        .with_description("Arrives the next business day.")
        .render(false, true);
    assert_eq!(described.children.len(), 1);
    let details = find_by_id(&described, "opt-desc-description").expect("Description child");
    assert_eq!(details.tag, Some(HtmlTag::from_name("Text")));
    assert_eq!(
        text_content(details),
        Some("Arrives the next business day.")
    );

    // Verify tap and state marker suppression when selected or disabled, and retention with property_updates.
    let selected_default = Radio::new("opt-sel", "Selected", "sel", "host:select")
        .with_action_state()
        .render(true, true);
    assert_eq!(attr(&selected_default, "checked"), Some("true"));
    assert_eq!(attr(&selected_default, "ewe:on:tap"), None);
    assert!(selected_default.parts.is_empty());

    let selected_property_updates =
        Radio::new("opt-prop", "Property updates", "prop", "host:select")
            .with_property_updates()
            .with_action_state()
            .render(true, true);
    assert_eq!(attr(&selected_property_updates, "checked"), Some("true"));
    assert_eq!(
        attr(&selected_property_updates, "ewe:on:tap"),
        Some("host:select")
    );
    assert_eq!(selected_property_updates.parts, [Part::state_marker(0)]);

    let disabled_unselected = Radio::new("opt-off", "Store pickup", "pickup", "host:select")
        .with_property_updates()
        .with_action_state()
        .render(false, false);
    assert_eq!(attr(&disabled_unselected, "checked"), Some("false"));
    assert_eq!(attr(&disabled_unselected, "enabled"), Some("false"));
    assert_eq!(attr(&disabled_unselected, "ewe:on:tap"), None);
    assert!(disabled_unselected.parts.is_empty());
}

#[test]
fn radio_group_renders_orientations_active_selection_and_disabled_items() {
    let build_group = || {
        RadioGroup::new("delivery-group", "Delivery options")
            .with_option(
                Radio::new("delivery-standard", "Standard", "standard", "host:pick")
                    .with_size(RadioSize::Small)
                    .with_description("3 to 5 days"),
                true,
            )
            .with_option(
                Radio::new("delivery-express", "Express", "express", "host:pick")
                    .with_size(RadioSize::Small)
                    .with_description("Next day"),
                true,
            )
            .with_option(
                Radio::new("delivery-pickup", "Pickup", "pickup", "host:pick")
                    .with_size(RadioSize::Small)
                    .with_description("Unavailable"),
                false,
            )
    };

    // Verify vertical orientation selects matching item and disables non-interactive item.
    let vertical = build_group().render("express", true);
    assert_eq!(vertical.tag, Some(HtmlTag::from_name("Stack")));
    assert_eq!(attr(&vertical, "id"), Some("delivery-group"));
    assert_eq!(attr(&vertical, "a11y_label"), Some("Delivery options"));
    assert!(has_class(&vertical, RADIO_GROUP_CLASS));
    assert_eq!(attr(&vertical, "axis"), Some("vertical"));
    assert_eq!(vertical.children.len(), 3);

    let std_node = find_by_id(&vertical, "delivery-standard").unwrap();
    assert_eq!(attr(std_node, "checked"), Some("false"));
    assert_eq!(attr(std_node, "enabled"), Some("true"));
    assert_eq!(attr(std_node, "ewe:on:tap"), Some("host:pick"));

    let exp_node = find_by_id(&vertical, "delivery-express").unwrap();
    assert_eq!(attr(exp_node, "checked"), Some("true"));
    assert_eq!(attr(exp_node, "enabled"), Some("true"));
    assert_eq!(attr(exp_node, "ewe:on:tap"), None);

    let pick_node = find_by_id(&vertical, "delivery-pickup").unwrap();
    assert_eq!(attr(pick_node, "checked"), Some("false"));
    assert_eq!(attr(pick_node, "enabled"), Some("false"));
    assert_eq!(attr(pick_node, "ewe:on:tap"), None);

    // Verify horizontal orientation and unmatched selection leave all options unchecked.
    let horizontal = build_group().render("missing", false);
    assert_eq!(attr(&horizontal, "axis"), Some("horizontal"));
    assert!(has_class(&horizontal, RADIO_GROUP_CLASS));
    for id in ["delivery-standard", "delivery-express", "delivery-pickup"] {
        let option = find_by_id(&horizontal, id).unwrap();
        assert_eq!(attr(option, "checked"), Some("false"));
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
    use foundation_ui::{shared::ui_base::RADIO_GROUP_CLASS, stories::explorer};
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

    fn assert_groups_state(app: &ExplorerHarness, selected_delivery: &str, selected_billing: &str) {
        let all = [
            ("radio-standard", "Standard delivery", true),
            ("radio-express", "Express delivery", true),
            ("radio-pickup", "Store pickup", false),
            ("radio-monthly", "Monthly", true),
            ("radio-yearly", "Yearly", true),
            ("radio-lifetime", "Lifetime", true),
        ];
        for (id, label, enabled) in all {
            assert_eq!(app.prop(id, PropId::A11Y_LABEL), Some(label));
            assert_eq!(
                app.prop(id, PropId::ENABLED),
                Some(if enabled { "true" } else { "false" })
            );
            let checked = id == selected_delivery || id == selected_billing;
            assert_eq!(
                app.prop(id, PropId::CHECKED),
                Some(if checked { "true" } else { "false" })
            );
            if enabled {
                assert!(app.node(id).actions.contains_key("TAP"));
            } else {
                assert!(!app.node(id).actions.contains_key("TAP"));
            }
        }
    }

    fn verify_radio_explorer_flow<const SERVER: bool>() {
        let mut app = ExplorerHarness::new::<SERVER>();

        // Verify catalog preview reflects default Standard delivery and syncs into detail.
        assert_eq!(
            app.prop("gallery-radio-standard", PropId::CHECKED),
            Some("true")
        );
        assert_eq!(
            app.prop("gallery-radio-express", PropId::CHECKED),
            Some("false")
        );
        assert_eq!(
            app.prop("gallery-radio-pickup", PropId::ENABLED),
            Some("false")
        );
        app.tap("gallery-radio-express");
        assert_eq!(
            app.prop("gallery-radio-express", PropId::CHECKED),
            Some("true")
        );

        app.tap("Radio");
        assert_eq!(app.text("panel-title"), "Radio");
        assert_groups_state(&app, "radio-express", "radio-yearly");

        // Verify section headings, descriptions, group orientations, and keyboard group markers.
        assert_eq!(app.text("radio-delivery-sec-heading"), "Delivery");
        assert_eq!(
            app.text("radio-delivery-sec-description"),
            "Choose one option from a clearly described set."
        );
        assert_eq!(app.text("radio-billing-sec-heading"), "Billing cycle");
        assert_eq!(
            app.text("radio-billing-sec-description"),
            "Horizontal groups work for short, related choices."
        );
        assert_eq!(
            app.text("radio-standard-description"),
            "Arrives in 3–5 business days."
        );
        assert_eq!(
            app.text("radio-express-description"),
            "Arrives the next business day."
        );
        assert_eq!(
            app.text("radio-pickup-description"),
            "Unavailable for this order."
        );

        assert!(app.has_class("radio-delivery", RADIO_GROUP_CLASS));
        assert!(app.has_class("radio-delivery", "kit-radio-delivery-col"));
        assert_eq!(app.prop("radio-delivery", PropId::AXIS), Some("Vertical"));
        assert!(app.has_class("radio-billing", RADIO_GROUP_CLASS));
        assert!(app.has_class("radio-billing", "kit-radio-billing-row"));
        assert_eq!(app.prop("radio-billing", PropId::AXIS), Some("Horizontal"));
        assert_eq!(app.node("radio-delivery").kind, NodeKind::STACK);
        assert_eq!(app.node("radio-billing").kind, NodeKind::STACK);

        // Verify disabled option rejects taps and selection transitions preserve the other group.
        assert!(app.try_tap("radio-pickup").is_err());
        assert_groups_state(&app, "radio-express", "radio-yearly");

        app.tap("radio-monthly");
        assert_groups_state(&app, "radio-express", "radio-monthly");
        app.tap("radio-lifetime");
        assert_groups_state(&app, "radio-express", "radio-lifetime");
        app.tap("radio-standard");
        assert_groups_state(&app, "radio-standard", "radio-lifetime");

        // Verify preview retains Express and detail retains both selections across back navigation.
        app.tap("radio-express");
        app.tap("radio-monthly");
        app.tap("panel-back");
        assert_eq!(
            app.prop("gallery-radio-express", PropId::CHECKED),
            Some("true")
        );
        app.tap("Radio");
        assert_groups_state(&app, "radio-express", "radio-monthly");

        // Verify every size option updates all radio controls while preserving selections.
        assert_eq!(app.text("radio-size"), "Size: Medium");
        assert!(!app.has("radio-size-choices"));
        for (id, label, class) in [
            ("radio-size-xsmall", "Size: XSmall", "radio-size-xsmall"),
            ("radio-size-small", "Size: Small", "radio-size-small"),
            ("radio-size-medium", "Size: Medium", "radio-size-medium"),
            ("radio-size-large", "Size: Large", "radio-size-large"),
        ] {
            app.tap("radio-size");
            assert!(app.has("radio-size-choices"));
            app.tap(id);
            assert!(!app.has("radio-size-choices"));
            assert_eq!(app.text("radio-size"), label);
            assert_groups_state(&app, "radio-express", "radio-monthly");
            for radio_id in [
                "radio-standard",
                "radio-express",
                "radio-pickup",
                "radio-monthly",
                "radio-yearly",
                "radio-lifetime",
            ] {
                assert!(app.has_class(radio_id, class));
            }
        }

        // Verify reset restores default choices and size.
        app.tap("radio-reset");
        assert_eq!(app.text("radio-size"), "Size: Medium");
        assert_groups_state(&app, "radio-standard", "radio-yearly");
        assert!(app.has_class("radio-standard", "radio-size-medium"));
    }

    #[test]
    fn radio_explorer_local_and_server_flows_succeed() {
        verify_radio_explorer_flow::<false>();
        verify_radio_explorer_flow::<true>();
    }
}
