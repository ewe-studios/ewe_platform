//! Verify `Alert`, `AlertLayout`, `AlertDensity`, `Severity`, and Explorer flows.

use foundation_ui::components::{
    overlays::{Alert, AlertDensity, AlertLayout, Severity},
    visuals::{DrawingCommand, DrawingMark, Icon},
    Button,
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

#[test]
fn alert_severities_layouts_densities_and_icons_render() {
    assert_eq!(AlertLayout::default(), AlertLayout::Card);
    assert_eq!(AlertDensity::default(), AlertDensity::Medium);

    let severities = [
        (
            Severity::Information,
            "alert-information",
            "Info",
            "alert-icon-information",
        ),
        (
            Severity::Success,
            "alert-success",
            "CircleCheck",
            "alert-icon-success",
        ),
        (
            Severity::Warning,
            "alert-warning",
            "TriangleAlert",
            "alert-icon-warning",
        ),
        (
            Severity::Error,
            "alert-error",
            "CircleX",
            "alert-icon-error",
        ),
    ];
    for (severity, body_class, icon_label, icon_class) in severities {
        let view = Alert::new("status-note", severity, "Status body")
            .with_title("Status heading")
            .with_layout(AlertLayout::Card)
            .with_density(AlertDensity::Medium)
            .with_severity_icon()
            .render();

        assert_eq!(attr(&view, "id"), Some("status-note-frame"));
        assert_eq!(attr(&view, "axis"), Some("horizontal"));
        assert_eq!(attr(&view, "align"), Some("start"));
        assert_eq!(attr(&view, "spacing"), Some("12"));
        assert!(has_class(&view, "alert-frame"));
        assert!(has_class(&view, "alert-card"));
        assert!(has_class(&view, "alert-medium"));

        let icon = find_by_id(&view, "status-note-icon").expect("Severity icon renders");
        assert_eq!(attr(icon, "a11y_label"), Some(icon_label));
        assert!(has_class(icon, icon_class));
        assert!(attr(icon, "drawing").is_some());

        let body = find_by_id(&view, "status-note").expect("Alert body renders");
        assert!(has_class(body, "alert"));
        assert!(has_class(body, body_class));
        assert_eq!(text_by_id(&view, "status-note-title"), "Status heading");
        assert_eq!(text_by_id(&view, "status-note-message"), "Status body");
    }

    // Verify all four density classes and icon-body spacing values.
    let densities = [
        (AlertDensity::XSmall, "alert-xsmall", "6"),
        (AlertDensity::Small, "alert-small", "6"),
        (AlertDensity::Medium, "alert-medium", "12"),
        (AlertDensity::Large, "alert-large", "12"),
    ];
    for (density, density_class, spacing) in densities {
        let banner = Alert::new("density-note", Severity::Information, "Density message")
            .with_layout(AlertLayout::Banner)
            .with_density(density)
            .with_severity_icon()
            .render();
        assert_eq!(attr(&banner, "align"), Some("center"));
        assert_eq!(attr(&banner, "spacing"), Some(spacing));
        assert!(has_class(&banner, "alert-banner"));
        assert!(has_class(&banner, density_class));
    }

    // Verify explicit icon color replaces the severity icon utility class.
    let tinted = Alert::new("tinted", Severity::Warning, "Check quota")
        .with_severity_icon()
        .with_icon_color(0x7676_76FF)
        .render();
    let tinted_icon = find_by_id(&tinted, "tinted-icon").expect("Tinted icon renders");
    assert!(!has_class(tinted_icon, "alert-icon-warning"));
    assert!(attr(tinted_icon, "drawing")
        .is_some_and(|drawing| drawing.contains("1987475199") || drawing.contains("767676")));
}

#[test]
fn alert_slots_custom_icon_bullets_and_dismiss_actions_compose() {
    // Simple unstructured alert omits title and keeps inline message plus dismiss button.
    let simple = Alert::new("simple-alert", Severity::Information, "Saved locally")
        .with_title("")
        .with_dismiss("Dismiss", "host:dismiss")
        .render();
    assert_eq!(simple.tag, Some(HtmlTag::from_name("Stack")));
    assert_eq!(attr(&simple, "id"), Some("simple-alert"));
    assert_eq!(attr(&simple, "a11y_label"), Some("Saved locally"));
    assert_eq!(attr(&simple, "class"), Some("alert alert-information"));
    assert!(find_by_id(&simple, "simple-alert-title").is_none());
    let simple_close =
        find_by_id(&simple, "simple-alert-dismiss").expect("Simple dismiss button renders");
    assert_eq!(attr(simple_close, "ewe:on:tap"), Some("host:dismiss"));

    // Structured unframed alert renders title, message, bullets, and dismiss inside body stack.
    let mut rich_bullet = Html::view_element(
        "Stack",
        vec![
            ("id".into(), "rich-row".into()),
            ("axis".into(), "horizontal".into()),
        ],
        false,
    );
    let mut rich_text = Html::view_element("Text", vec![("id".into(), "rich-copy".into())], false);
    let mut rich_val = Html::new();
    rich_val.text = Some("Action detail".into());
    rich_text.children.push(rich_val);
    rich_bullet.children.push(rich_text);

    let structured = Alert::new("structured-alert", Severity::Error, "Payment declined")
        .with_title("Action required")
        .with_body_utility_classes("body-extra")
        .with_title_utility_classes("title-extra")
        .with_message_utility_classes("copy-extra")
        .with_bullet_utility_classes("row-extra", "marker-extra", "bullet-extra")
        .with_bullet("bullet-one", "Check card expiration")
        .with_bullet_content(rich_bullet)
        .with_dismiss("Retry", "host:retry")
        .render();

    assert_eq!(attr(&structured, "id"), Some("structured-alert"));
    assert!(has_class(&structured, "alert-error"));
    assert!(has_class(&structured, "body-extra"));
    assert!(has_class(
        find_by_id(&structured, "structured-alert-title").unwrap(),
        "title-extra"
    ));
    assert!(has_class(
        find_by_id(&structured, "structured-alert-message").unwrap(),
        "copy-extra"
    ));
    assert!(has_class(
        find_by_id(&structured, "bullet-one").unwrap(),
        "bullet-extra"
    ));
    assert_eq!(
        text_by_id(&structured, "bullet-one"),
        "Check card expiration"
    );
    assert_eq!(text_by_id(&structured, "rich-copy"), "Action detail");
    assert!(find_by_id(&structured, "structured-alert-dismiss").is_some());

    // Custom icon takes precedence over severity icon, and custom dismiss button mounts at trailing edge.
    let custom_icon = Icon::new("custom-symbol", "Calendar")
        .render_inline(vec![DrawingMark {
            name: "cal".into(),
            color: 0x3344_55FF,
            stroke_width: 0.08,
            commands: vec![
                DrawingCommand::Move([0.2, 0.2]),
                DrawingCommand::Line([0.8, 0.8]),
            ],
        }])
        .expect("Finite custom icon");
    let custom_action = Button::new("custom-action", "Resolve", "server:resolve")
        .with_utility_classes("kit-dismiss")
        .with_value("overlap")
        .with_action_state();

    let framed = Alert::new("custom-alert", Severity::Warning, "Schedule overlap")
        .with_title("Overlap")
        .with_layout(AlertLayout::Card)
        .with_density(AlertDensity::Large)
        .with_severity_icon()
        .with_icon(custom_icon)
        .with_icon_utility_classes("custom-icon-slot")
        .with_frame_utility_classes("custom-frame-slot")
        .with_dismiss_button(custom_action)
        .render();

    assert_eq!(attr(&framed, "id"), Some("custom-alert-frame"));
    assert!(has_class(&framed, "custom-frame-slot"));
    assert_eq!(framed.children.len(), 3);
    let icon_slot = find_by_id(&framed, "custom-symbol").expect("Custom icon mounts");
    assert!(has_class(icon_slot, "custom-icon-slot"));
    assert!(find_by_id(&framed, "custom-alert-icon").is_none());

    let action_slot = find_by_id(&framed, "custom-action").expect("Custom dismiss button mounts");
    assert!(has_class(action_slot, "kit-dismiss"));
    assert_eq!(attr(action_slot, "ewe:on:tap"), Some("server:resolve"));
    assert_eq!(action_slot.parts, [Part::state_marker(0)]);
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
            harness.tap("gallery-side-Alert");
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

    fn verify_explorer_alert_flow<const SERVER: bool>() {
        let mut app = ExplorerHarness::new::<SERVER>();

        assert_eq!(app.text("panel-title"), Some("Alert"));
        assert_eq!(
            app.text("panel-description"),
            Some("Communicate important status changes without interrupting the user's workflow.")
        );
        assert_eq!(app.node("alert-size").kind, NodeKind::BUTTON);
        assert_eq!(app.text("alert-size"), Some("Size: Medium"));
        assert!(!app.has("alert-size-choices"));

        // Verify all four section headings, descriptions, and frames.
        for (heading_id, heading, desc_id, desc, frame_id) in [
            (
                "alert-default-heading",
                "Default",
                "alert-default-description",
                "Title, icon, and rich text content.",
                "alert-default-frame",
            ),
            (
                "alert-variants-heading",
                "Variants",
                "alert-variants-description",
                "Info, success, warning, and error states.",
                "alert-variants-frame",
            ),
            (
                "alert-banner-heading",
                "Banner",
                "alert-banner-description",
                "Full-width and closable alerts.",
                "alert-banner-frame",
            ),
            (
                "alert-custom-heading",
                "Custom icon",
                "alert-custom-description",
                "Custom icon and long content.",
                "alert-custom-frame",
            ),
        ] {
            assert_eq!(app.text(heading_id), Some(heading));
            assert_eq!(app.text(desc_id), Some(desc));
            assert!(app.has(frame_id), "Missing {frame_id}");
        }

        // Verify every alert card, icon, bullet, and dismiss control renders.
        for id in [
            "alert-workspace-frame",
            "alert-workspace-icon",
            "alert-workspace-title",
            "alert-workspace-message",
            "alert-members",
            "alert-members-access",
            "alert-billing",
            "alert-maintenance-frame",
            "alert-maintenance-icon",
            "alert-maintenance-title",
            "alert-maintenance-message",
            "alert-maintenance-dismiss",
            "alert-transfer-frame",
            "alert-transfer-icon",
            "alert-transfer-title",
            "alert-transfer-message",
            "alert-recovery-frame",
            "alert-recovery-icon",
            "alert-recovery-message",
            "alert-payment-frame",
            "alert-payment-icon",
            "alert-payment-title",
            "alert-payment-message",
            "alert-card",
            "alert-funds",
            "alert-address",
            "alert-reporting-frame",
            "alert-reporting-icon",
            "alert-reporting-message",
            "alert-reporting-dismiss",
            "alert-update-frame",
            "alert-update-icon",
            "alert-update-message",
            "alert-import-frame",
            "alert-import-icon",
            "alert-import-message",
            "alert-expiry-frame",
            "alert-expiry-icon",
            "alert-expiry-message",
            "alert-disconnected-frame",
            "alert-disconnected-icon",
            "alert-disconnected-message",
            "alert-overlap-frame",
            "alert-overlap-icon",
            "alert-overlap-title",
            "alert-overlap-message",
        ] {
            assert!(app.has(id), "Missing Alert element {id}");
        }

        // Verify density cycling updates every frame class and radio checked state.
        for (choice_id, expected_label, density_class, large_card) in [
            ("alert-size-xsmall", "Size: XSmall", "alert-xsmall", false),
            ("alert-size-small", "Size: Small", "alert-small", false),
            ("alert-size-large", "Size: Large", "alert-large", true),
            ("alert-size-medium", "Size: Medium", "alert-medium", false),
        ] {
            app.tap("alert-size");
            assert!(app.has("alert-size-choices"));
            assert_eq!(app.node(choice_id).kind, NodeKind::RADIO);
            app.tap(choice_id);
            assert!(!app.has("alert-size-choices"));
            assert_eq!(app.text("alert-size"), Some(expected_label));
            assert!(app.has_class("alert-workspace-frame", density_class));
            assert!(app.has_class("alert-reporting-frame", density_class));
            assert_eq!(
                app.has_class("alert-workspace-frame", "kit-alert-card-large"),
                large_card
            );
        }

        // Verify maintenance close button keeps maintenance alert open.
        app.tap("alert-maintenance-dismiss");
        assert!(app.has("alert-maintenance-frame"));
        assert!(app.has("alert-maintenance-message"));
        assert!(app.has("alert-reporting-frame"));

        // Verify reporting close button removes only reporting banner.
        app.tap("alert-reporting-dismiss");
        assert!(!app.has("alert-reporting-frame"));
        assert!(!app.has("alert-reporting-message"));
        assert!(!app.has("alert-reporting-dismiss"));
        assert!(app.has("alert-update-frame"));
        assert!(app.has("alert-import-frame"));
        assert!(app.has("alert-expiry-frame"));
        assert!(app.has("alert-disconnected-frame"));

        // Verify size selection preserves dismissed banner state, and reset restores it.
        app.tap("alert-size");
        app.tap("alert-size-small");
        assert_eq!(app.text("alert-size"), Some("Size: Small"));
        assert!(!app.has("alert-reporting-frame"));

        app.tap("panel-back");
        app.tap("gallery-sample-reset-alert");
        app.tap("Alert");
        assert_eq!(app.text("alert-size"), Some("Size: Medium"));
        assert!(app.has("alert-reporting-frame"));
    }

    #[test]
    fn explorer_alert_covers_all_cards_sizes_and_dismiss_in_both_modes() {
        verify_explorer_alert_flow::<false>();
        verify_explorer_alert_flow::<true>();
    }
}
