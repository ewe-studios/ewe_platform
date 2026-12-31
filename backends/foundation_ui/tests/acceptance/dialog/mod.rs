//! Verify `Dialog` contracts, variants, dismiss paths, keyboard policies, and callback state.

use foundation_ui::components::{Button, CancelButton, Dialog, SheetTitle};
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

fn text_content(node: &Html) -> Option<&str> {
    node.children
        .iter()
        .find_map(|child| child.text.as_deref())
        .or(node.text.as_deref())
}

#[test]
fn dialog_render_variants_compose_classes_and_accessibility_labels() {
    let content = Html::view_element("Text", vec![("id".into(), "body-text".into())], false);
    let modal = Dialog::new("dialog-modal", "Custom Dialog Title")
        .with_size_class("explorer-dialog-compact")
        .with_padding_class("explorer-dialog-padded")
        .with_style_class("kit-dialog-custom-style")
        .with_utility_classes("sheet-overlay-closable")
        .render(content);

    assert_eq!(modal.tag, Some(HtmlTag::from_name("Modal")));
    assert_eq!(attr(&modal, "id"), Some("dialog-modal"));
    assert_eq!(attr(&modal, "a11y_label"), Some("Custom Dialog Title"));
    assert_eq!(
        attr(&modal, "class"),
        Some(
            "explorer-dialog-compact explorer-dialog-padded kit-dialog-custom-style sheet-overlay-closable"
        )
    );
    assert!(find_by_id(&modal, "body-text").is_some());

    // Empty class modifiers are omitted so default modal styling remains clean.
    let plain = Dialog::new("plain-modal", "Plain")
        .with_size_class("")
        .with_padding_class("")
        .with_style_class("")
        .with_utility_classes("")
        .render_body("10", [Html::view_element("Text", vec![], false)]);
    assert_eq!(attr(&plain, "class"), None);
    assert_eq!(attr(&plain.children[0], "spacing"), Some("10"));
}

#[test]
fn dialog_header_footer_trailing_footer_and_sections_compose_structure() {
    let heading = SheetTitle::new("dialog-title", "Example dialog")
        .with_utility_classes("kit-confirm-title")
        .render();
    let header_close = CancelButton::new("dialog-header-close", "Close", "host:close")
        .with_face("×")
        .with_value("dialog-close")
        .with_utility_classes("kit-dialog-close-btn skip-tab")
        .render(true);
    let header = Dialog::header("kit-dialog-header", [heading, header_close]);
    assert_eq!(attr(&header, "class"), Some("kit-dialog-header"));
    assert_eq!(attr(&header, "axis"), Some("horizontal"));
    assert_eq!(attr(&header.children[1], "id"), Some("dialog-header-close"));
    assert_eq!(
        header.children[1].tag,
        Some(HtmlTag::from_name("CancelButton"))
    );

    let cancel = CancelButton::new("dialog-close", "Cancel", "host:dialog").render(true);
    let confirm = Button::new("dialog-confirm", "Confirm", "host:dialog")
        .with_value("dialog-confirm")
        .render(true);
    let footer = Dialog::trailing_footer(
        "kit-dialog-footer",
        "explorer-share-spacer",
        "8",
        [cancel, confirm],
    );
    assert_eq!(attr(&footer, "class"), Some("kit-dialog-footer"));
    assert_eq!(
        attr(&footer.children[0], "class"),
        Some("explorer-share-spacer")
    );
    let action_group = &footer.children[1];
    assert_eq!(attr(action_group, "axis"), Some("horizontal"));
    assert_eq!(attr(action_group, "spacing"), Some("8"));
    assert_eq!(action_group.children.len(), 2);

    let nested = Dialog::new("dialog-other", "Other Dialog").render_sections(
        "dialog-other-content",
        "explorer-share-body",
        "12",
        None,
        [Html::view_element(
            "Text",
            vec![("id".into(), "other-copy".into())],
            false,
        )],
        None,
    );
    let outer = Dialog::new("dialog-modal", "Example dialog").render_sections(
        "dialog-content",
        "explorer-share-body",
        "12",
        Some(header),
        [nested],
        Some(footer),
    );

    let outer_body = find_by_id(&outer, "dialog-content").expect("Outer dialog body must exist");
    assert_eq!(attr(outer_body, "align"), Some("start"));
    assert_eq!(attr(outer_body, "spacing"), Some("12"));
    assert!(find_by_id(outer_body, "dialog-title").is_some());
    assert!(find_by_id(outer_body, "dialog-other").is_some());
    assert!(find_by_id(outer_body, "other-copy").is_some());

    // Untitled dialog omits header and keeps body children at the top.
    let untitled = Dialog::new("untitled-modal", "Dialog without Title").render_sections(
        "untitled-body",
        "",
        "8",
        None,
        [Html::view_element(
            "Text",
            vec![("id".into(), "untitled-copy".into())],
            false,
        )],
        None,
    );
    let untitled_body =
        find_by_id(&untitled, "untitled-body").expect("Untitled dialog body must exist");
    assert!(
        has_class(&untitled_body.children[0], "")
            || attr(&untitled_body.children[0], "id") == Some("untitled-copy")
    );
    assert!(find_by_id(&untitled, "dialog-title").is_none());
}

#[test]
fn dialog_cancel_button_and_selectable_rows_encode_contracts() {
    let cancel_via_builder = Button::cancel("dialog-close", "Later", "host:later").render(true);
    assert_eq!(
        cancel_via_builder.tag,
        Some(HtmlTag::from_name("CancelButton"))
    );
    assert_eq!(text_content(&cancel_via_builder), Some("Later"));

    let row_selected = Button::new("dialog-brief", "Brief", "host:select")
        .with_value("dialog-brief")
        .with_selected(true)
        .with_utility_classes("kit-dialog-table-row kit-dialog-table-row-selected")
        .render(true);
    assert_eq!(attr(&row_selected, "checked"), Some("true"));
    assert!(has_class(&row_selected, "kit-dialog-table-row-selected"));

    let row_unselected = Button::new("dialog-notes", "Notes", "host:select")
        .with_value("dialog-notes")
        .with_selected(false)
        .with_utility_classes("kit-dialog-table-row")
        .render(true);
    assert_eq!(attr(&row_unselected, "checked"), Some("false"));
    assert!(!has_class(&row_unselected, "kit-dialog-table-row-selected"));
}

#[cfg(feature = "web")]
#[test]
fn dialog_web_contract_wires_modal_alert_drawer_and_dismiss_policy() {
    use std::{cell::RefCell, rc::Rc};

    use foundation_ui::web::{
        alert_dialog, dialog, drawer, drawer_with_snap, DialogConfig, DialogSlots, DrawerSide,
    };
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

    fn has_attr(ops: &[OperationT], attr_name: &str, expected: &str) -> bool {
        ops.iter().any(|op| {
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
    }

    let (app, sent) = App::mock();
    let (ctx, rcv) = app.context();
    let (open, set_open) = ctx.signal(true);

    let _modal_html = dialog(
        &ctx,
        &rcv,
        DialogConfig::default(),
        &open,
        set_open.clone(),
        DialogSlots::default(),
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(has_attr(&ops, "role", "dialog"));
    assert!(has_attr(&ops, "data-dialog-mode", "modal"));
    assert!(!has_attr(&ops, "data-dialog-dismissable", "false"));

    let _alert_html = alert_dialog(
        &ctx,
        &rcv,
        DialogConfig::default(),
        &open,
        set_open.clone(),
        DialogSlots::default(),
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(has_attr(&ops, "role", "alertdialog"));
    assert!(has_attr(&ops, "data-dialog-dismissable", "false"));

    let _drawer_html = drawer(
        &ctx,
        &rcv,
        DialogConfig::default(),
        DrawerSide::Left,
        &open,
        set_open.clone(),
        DialogSlots::default(),
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(has_attr(&ops, "data-side", "left"));

    let (_snap, set_snap) = ctx.signal(0usize);
    let _snap_drawer = drawer_with_snap(
        &ctx,
        &rcv,
        DialogConfig::default(),
        DrawerSide::Bottom,
        vec![0.4, 0.8, 1.0],
        true,
        set_snap,
        &open,
        set_open,
        DialogSlots::default(),
    );
    app.stabilize().unwrap();
    let ops = all_ops(&sent);
    assert!(has_attr(&ops, "data-side", "bottom"));
    assert!(has_attr(&ops, "data-snap-points", "0.4,0.8,1"));
    assert!(has_attr(&ops, "data-snap-sequential", "true"));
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
            harness.tap("Dialog");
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

        fn is_menu_checked(&self, id: &str) -> bool {
            self.prop(id, PropId::CHECKED) == Some("true") || self.has(&format!("{id}-check"))
        }

        fn prop(&self, id: &str, prop: PropId) -> Option<&str> {
            self.node(id).props.get(&prop).map(String::as_str)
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
            let state = self.state_for_node(node_id);
            let input_value = self.nodes[&node_id]
                .props
                .get(&PropId::VALUE)
                .cloned()
                .map_or(RawInput::Missing, RawInput::Text);
            self.try_run_request(
                &action,
                node_id,
                "tap".to_owned(),
                input_value,
                state.as_deref(),
            )
        }

        fn submit(&mut self, id: &str, value: &str) {
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing input node {id:?}"));
            let action = self.nodes[&node_id]
                .actions
                .get("SUBMIT")
                .cloned()
                .unwrap_or_else(|| panic!("Node {id:?} lacks SUBMIT action"));
            let state = self.state_for_node(node_id);
            self.run_request(
                &action,
                node_id,
                "submit".to_owned(),
                RawInput::Text(value.to_owned()),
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
            self.try_run_request(action, root_node, event_name, input_value, state)
                .unwrap_or_else(|err| panic!("Action {action} failed: {err}"));
        }

        fn try_run_request(
            &mut self,
            action: &str,
            root_node: u32,
            event_name: String,
            input_value: RawInput,
            state: Option<&[u8]>,
        ) -> Result<(), String> {
            let parsed =
                ActionRef::parse(action).map_err(|err| format!("Parse {action}: {err}"))?;
            let entry = self
                .registry
                .get(parsed.origin, parsed.name, Surface::Native)
                .map_err(|err| format!("Lookup {action}: {err}"))?;
            let state_body = if entry.requires_state() {
                state
                    .map(|signed| verify_state(&self.ctx, signed))
                    .transpose()
                    .map_err(|err| format!("Verify state for {action}: {err}"))?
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

        fn apply_place_op(&mut self, place: foundation_ui_wire::PlaceT) {
            if place.kind == PlacementKind::FullView {
                let children = self
                    .nodes
                    .get_mut(&1)
                    .map_or_default(|n| std::mem::take(&mut n.children));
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
                Some(SelectorKind::NodeId) => place.target.as_ref().map_or(1, |t| t.node_id),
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
                UiOperationT::AppendChild(v) => self.insert_child(v.parent_id, v.child_id, None),
                UiOperationT::InsertBefore(v) => {
                    self.insert_child(v.parent_id, v.child_id, Some(v.before_id));
                }
                UiOperationT::Remove(v) => self.remove_subtree(v.node_id),
                UiOperationT::ReplaceSubtree(v) => {
                    let children = self
                        .nodes
                        .get_mut(&v.node_id)
                        .map_or_default(|n| std::mem::take(&mut n.children));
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
                UiOperationT::Place(place) => self.apply_place_op(*place),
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

    fn verify_core_and_nested_dialogs(app: &mut ExplorerHarness) {
        // Verify all 9 section triggers and focus check heading exist.
        for trigger in [
            "dialog-open",
            "dialog-custom",
            "dialog-scroll",
            "dialog-table",
            "dialog-untitled",
            "dialog-padding",
            "dialog-style",
            "dialog-width",
            "dialog-text",
            "dialog-run-action",
            "dialog-share-open",
        ] {
            assert!(app.has(trigger), "Missing trigger {trigger}");
        }

        // Preserve draft across form dialog open, nested dialog guard, and header close.
        app.submit("dialog-draft", "keep me");
        assert_eq!(app.text("dialog-draft-status"), Some("Draft: keep me"));

        app.tap("dialog-open");
        assert_eq!(app.node("dialog-modal").kind, NodeKind::MODAL);
        assert_eq!(app.node("dialog-close").kind, NodeKind::CANCEL_BUTTON);
        app.submit("dialog-form-input", "hello");
        app.submit("dialog-birth", "20000101");

        app.tap("dialog-other-open");
        assert!(app.has("dialog-other"));
        // Closing the outer dialog while the inner dialog is active must fail.
        assert!(app.try_tap("dialog-close").is_err());
        app.tap("dialog-other-close");
        assert!(!app.has("dialog-other"));

        app.tap("dialog-header-close");
        assert!(!app.has("dialog-modal"));
        assert_eq!(app.text("dialog-result"), Some("Cancelled"));
        assert_eq!(app.text("dialog-count"), Some("Decisions: 1"));
        assert_eq!(app.text("dialog-draft-status"), Some("Draft: keep me"));

        // Confirming form saves reply and birth across reopen; cancelling discards new edits.
        app.tap("dialog-open");
        assert_eq!(app.prop("dialog-form-input", PropId::VALUE), Some(""));
        app.submit("dialog-form-input", "saved reply");
        app.submit("dialog-birth", "19991231");
        app.tap("dialog-confirm");
        assert_eq!(app.text("dialog-result"), Some("Confirmed"));
        assert_eq!(app.text("dialog-count"), Some("Decisions: 2"));

        app.tap("dialog-open");
        assert_eq!(
            app.prop("dialog-form-input", PropId::VALUE),
            Some("saved reply")
        );
        assert_eq!(app.prop("dialog-birth", PropId::VALUE), Some("19991231"));
        app.tap("dialog-close");
    }

    fn verify_styled_and_table_dialogs(app: &mut ExplorerHarness) {
        // Custom actions dialog keeps keyboard disabled on Cancel and reports restart outcomes.
        app.tap("dialog-custom");
        assert_eq!(app.node("dialog-close").kind, NodeKind::BUTTON);
        assert_eq!(app.text("dialog-close"), Some("Later"));
        assert_eq!(app.text("dialog-confirm"), Some("Restart Now"));
        app.tap("dialog-close");
        assert_eq!(app.text("dialog-result"), Some("Restart postponed"));

        app.tap("dialog-custom");
        app.tap("dialog-confirm");
        assert_eq!(app.text("dialog-result"), Some("Restart requested"));
        app.tap("dialog-reset");
        assert_eq!(app.text("dialog-result"), Some("No decision"));
        assert_eq!(app.text("dialog-count"), Some("Decisions: 0"));

        app.tap("dialog-untitled");
        assert!(!app.has("dialog-title"));
        app.tap("dialog-close");

        app.tap("dialog-scroll");
        assert!(app.has("dialog-row-1"));
        assert!(app.has("dialog-row-14"));
        app.tap("dialog-confirm");

        app.tap("dialog-table");
        assert_eq!(app.prop("dialog-notes", PropId::CHECKED), Some("false"));
        app.tap("dialog-notes");
        assert_eq!(app.prop("dialog-notes", PropId::CHECKED), Some("true"));
        app.tap("dialog-brief");
        assert_eq!(app.prop("dialog-brief", PropId::CHECKED), Some("true"));
        assert_eq!(app.prop("dialog-notes", PropId::CHECKED), Some("false"));
        app.tap("dialog-table-row-19");
        assert_eq!(
            app.prop("dialog-table-row-19", PropId::CHECKED),
            Some("true")
        );
        assert_eq!(app.prop("dialog-brief", PropId::CHECKED), Some("false"));
        app.tap("dialog-close");

        for (trigger, expected_class, close_btn) in [
            ("dialog-padding", "explorer-dialog-padded", "dialog-close"),
            ("dialog-style", "kit-dialog-custom-style", "dialog-close"),
            ("dialog-width", "explorer-dialog-compact", "dialog-confirm"),
            ("dialog-text", "kit-dialog-modal", "dialog-confirm"),
        ] {
            app.tap(trigger);
            let classes = app
                .prop("dialog-modal", PropId::UTILITY_CLASSES)
                .unwrap_or_default()
                .to_owned();
            assert!(
                classes.split_whitespace().any(|c| c == expected_class),
                "Expected {expected_class} on {trigger}, got {classes}"
            );
            app.tap(close_btn);
        }

        // Verify Run Action notice preserves the draft.
        app.tap("dialog-run-action");
        assert_eq!(
            app.text("dialog-action-ran"),
            Some("You have clicked the TestAction.")
        );
        assert_eq!(app.text("dialog-draft-status"), Some("Draft: keep me"));
    }

    #[test]
    fn explorer_dialog_variants_nested_guard_and_callbacks_work_in_both_modes() {
        for server in [false, true] {
            let mut app = if server {
                ExplorerHarness::new::<true>()
            } else {
                ExplorerHarness::new::<false>()
            };
            verify_core_and_nested_dialogs(&mut app);
            verify_styled_and_table_dialogs(&mut app);
        }
    }

    #[test]
    fn explorer_dialog_options_keyboard_and_share_callbacks_work() {
        let mut app = ExplorerHarness::new::<false>();

        // Verify default options menu flags and radio entrance choices.
        app.tap("dialog-options");
        assert!(app.has("dialog-options-menu"));
        assert!(app.is_menu_checked("dialog-option-overlay"));
        assert!(app.is_menu_checked("dialog-option-closable"));
        assert!(app.is_menu_checked("dialog-option-close-button"));
        assert!(app.is_menu_checked("dialog-option-keyboard"));
        assert!(app.is_menu_checked("dialog-entrance-slide"));

        for entrance in [
            "dialog-entrance-fade",
            "dialog-entrance-fade-slide",
            "dialog-entrance-none",
        ] {
            app.tap(entrance);
            assert!(!app.has("dialog-options-menu"));
            app.tap("dialog-options");
            assert!(app.is_menu_checked(entrance));
            assert!(!app.is_menu_checked("dialog-entrance-slide"));
        }
        app.tap("dialog-entrance-slide");

        // Toggle overlay, closable, close button, and keyboard off.
        for opt in [
            "dialog-option-overlay",
            "dialog-option-closable",
            "dialog-option-close-button",
            "dialog-option-keyboard",
        ] {
            app.tap("dialog-options");
            app.tap(opt);
        }

        app.tap("dialog-open");
        let classes = app
            .prop("dialog-modal", PropId::UTILITY_CLASSES)
            .unwrap_or_default()
            .to_owned();
        assert!(classes.contains("sheet-no-overlay"));
        assert!(classes.contains("sheet-overlay-locked"));
        assert!(!app.has("dialog-header-close"));
        assert_eq!(app.node("dialog-close").kind, NodeKind::BUTTON);
        app.tap("dialog-close");

        // Verify share sub-dialog cancel, confirm, close, and reset callbacks.
        app.tap("dialog-share-open");
        assert_eq!(app.text("dialog-share-access"), Some("Can view"));
        app.tap("dialog-share-access");
        app.tap("dialog-share-edit");
        assert_eq!(app.text("dialog-share-access"), Some("Can edit"));
        app.tap("dialog-share-cancel");
        assert!(!app.has("dialog-share-body"));

        app.tap("dialog-share-open");
        assert_eq!(app.text("dialog-share-access"), Some("Can view"));
        app.tap("dialog-share-access");
        app.tap("dialog-share-edit");
        app.submit("dialog-share-note", "Review note");
        app.tap("dialog-share-confirm");
        assert_eq!(
            app.text("dialog-share-confirmed"),
            Some("Sample access: Can edit")
        );
        assert_eq!(app.text("dialog-share-saved-note"), Some("Review note"));

        app.tap("dialog-share-open");
        assert_eq!(app.text("dialog-share-access"), Some("Can edit"));
        app.tap("dialog-share-close");
        assert!(!app.has("dialog-share-body"));
        app.tap("dialog-share-reset");
        assert!(!app.has("dialog-share-confirmed"));
    }
}
