//! Verify `NativePicker`, Web `pickers`, and Explorer `Picker` flows without a platform host.

use foundation_ui::components::pickers::{
    NativePicker, NativePickerKind, NATIVE_DROPDOWN_CLASS, NATIVE_PICKER_CLASS,
    NATIVE_PICKER_COLOR_CLASS, NATIVE_PICKER_FONT_CLASS, NATIVE_PICKER_OPEN_FILES_CLASS,
    NATIVE_PICKER_OPEN_FILE_CLASS, NATIVE_PICKER_OPEN_FOLDER_CLASS, NATIVE_PICKER_OPEN_IMAGE_CLASS,
    NATIVE_PICKER_SAVE_FILE_CLASS,
};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

#[cfg(feature = "web")]
fn find_by_attr<'a>(node: &'a Html, key: &str, expected: &str) -> Option<&'a Html> {
    if attr(node, key) == Some(expected) {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| find_by_attr(child, key, expected))
}

fn has_class(node: &Html, expected: &str) -> bool {
    attr(node, "class").is_some_and(|classes| classes.split_whitespace().any(|c| c == expected))
}

#[test]
fn native_picker_kinds_emit_semantic_classes_values_and_disabled_state() {
    let cases = [
        (NativePickerKind::OpenFile, NATIVE_PICKER_OPEN_FILE_CLASS),
        (NativePickerKind::OpenFiles, NATIVE_PICKER_OPEN_FILES_CLASS),
        (
            NativePickerKind::OpenFolder,
            NATIVE_PICKER_OPEN_FOLDER_CLASS,
        ),
        (NativePickerKind::SaveFile, NATIVE_PICKER_SAVE_FILE_CLASS),
        (NativePickerKind::OpenImage, NATIVE_PICKER_OPEN_IMAGE_CLASS),
        (NativePickerKind::ColorPanel, NATIVE_PICKER_COLOR_CLASS),
        (NativePickerKind::FontPanel, NATIVE_PICKER_FONT_CLASS),
        (NativePickerKind::Dropdown, NATIVE_DROPDOWN_CLASS),
    ];

    for (kind, expected_class) in cases {
        let picker = NativePicker::new("picker-item", "Choose...", kind, "host:pick")
            .with_utility_classes("custom-trigger");
        assert_eq!(picker.kind(), kind);
        let enabled = picker.render(true);
        assert_eq!(enabled.tag.as_ref().and_then(|t| t.name()), Some("Button"));
        assert_eq!(attr(&enabled, "id"), Some("picker-item"));
        assert_eq!(attr(&enabled, "value"), Some("picker-item"));
        assert_eq!(attr(&enabled, "ewe:on:tap"), Some("host:pick"));
        assert!(has_class(&enabled, NATIVE_PICKER_CLASS));
        assert!(has_class(&enabled, expected_class));
        assert!(has_class(&enabled, "custom-trigger"));

        let disabled = picker.render(false);
        assert_eq!(attr(&disabled, "enabled"), Some("false"));
        assert_eq!(attr(&disabled, "ewe:on:tap"), None);
    }

    let with_state = NativePicker::new(
        "picker-save",
        "Save as...",
        NativePickerKind::SaveFile,
        "server:pick",
    )
    .with_value("report.txt")
    .with_action_state()
    .render(true);
    assert_eq!(attr(&with_state, "value"), Some("report.txt"));
    assert!(
        !with_state.parts.is_empty(),
        "with_action_state must attach state parts to NativePicker"
    );
}

#[cfg(feature = "web")]
mod web_pickers {
    use std::{cell::RefCell, rc::Rc};

    use foundation_ui::web::pickers::{
        autocomplete, combobox, select, PickItem, SelectConfig, BEHAVIOURS,
    };
    use foundation_ui_wire::{OperationT, WebOperationT as Web};
    use foundation_wasm_ui::App;

    use super::{attr, find_by_attr, has_class};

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

    #[test]
    fn web_select_combobox_and_autocomplete_render_options_and_disabled_items() {
        assert_eq!(BEHAVIOURS.len(), 5);

        let (app, sent) = App::mock();
        let (ctx, rcv) = app.context();
        let (open, set_open) = ctx.signal(true);
        let (value, set_value) = ctx.signal::<Option<String>>(Some("macos".to_owned()));
        let mut disabled_item = PickItem::with_label("bsd".to_owned(), "FreeBSD");
        disabled_item.disabled = true;

        let items = vec![
            PickItem::with_label("macos".to_owned(), "macOS AppKit"),
            PickItem::with_label("linux".to_owned(), "Linux Desktop"),
            disabled_item,
        ];

        let mut cfg = SelectConfig::default();
        cfg.name = Some("platform".into());
        let select_view = select(
            &ctx,
            &rcv,
            cfg,
            &open,
            set_open,
            &value,
            set_value,
            items.clone(),
        );
        app.stabilize().unwrap();
        let ops = all_ops(&sent);
        assert!(has_class(&select_view, "select-root"));
        let listbox = find_by_attr(&select_view, "role", "listbox").expect("select listbox");
        assert_eq!(attr(listbox, "data-open"), Some(""));
        assert!(has_attr(&ops, "aria-disabled", "true"));
        assert!(has_attr(&ops, "data-label", "FreeBSD"));

        let (combo_open, set_combo_open) = ctx.signal(true);
        let (combo_value, set_combo_value) = ctx.signal::<Option<String>>(None);
        let (query, set_query) = ctx.signal("linux".to_owned());
        let combo_view = combobox(
            &ctx,
            &rcv,
            SelectConfig::default(),
            &combo_open,
            set_combo_open,
            &combo_value,
            set_combo_value,
            &query,
            set_query,
            items.clone(),
        );
        assert_eq!(attr(&combo_view, "role"), Some("combobox"));
        assert!(find_by_attr(&combo_view, "role", "status").is_some());

        let (auto_open, set_auto_open) = ctx.signal(false);
        let (auto_query, set_auto_query) = ctx.signal("mac".to_owned());
        let auto_view = autocomplete(
            &ctx,
            &rcv,
            SelectConfig::default(),
            &auto_open,
            set_auto_open,
            &auto_query,
            set_auto_query,
            items,
        );
        assert_eq!(attr(&auto_view, "role"), Some("combobox"));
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
            harness.tap("gallery-side-Picker");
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

        fn own_state(&self, id: &str) -> Option<&[u8]> {
            self.node(id).state.as_deref()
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
            let input_value = self.nodes[&node_id]
                .props
                .get(&PropId::VALUE)
                .cloned()
                .map_or(RawInput::Missing, RawInput::Text);
            self.tap_with_input(id, input_value);
        }

        fn tap_with_value(&mut self, id: &str, value: &str) {
            self.tap_with_input(id, RawInput::Text(value.to_owned()));
        }

        fn tap_with_input(&mut self, id: &str, input_value: RawInput) {
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing node {id:?}"));
            let action = self.nodes[&node_id]
                .actions
                .get("TAP")
                .cloned()
                .unwrap_or_else(|| panic!("Node {id:?} lacks TAP action"));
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

    fn verify_picker_panel<const SERVER: bool>() {
        let mut app = ExplorerHarness::new::<SERVER>();

        assert_eq!(app.text("panel-title"), Some("Picker"));
        assert!(app.has("picker-gallery"));

        // Verify all nine cards and their initial defaults render.
        let cards = [
            "picker-card-open-file",
            "picker-card-open-files",
            "picker-card-open-folder",
            "picker-card-save-file",
            "picker-card-open-image",
            "picker-card-color",
            "picker-card-font",
            "picker-card-dropdown",
            "picker-card-notifications",
        ];
        for card_id in cards {
            assert!(app.has(card_id), "Expected Picker card {card_id}");
        }

        assert_eq!(app.text("picker-open-file-value"), Some("No file selected"));
        assert_eq!(
            app.text("picker-open-files-value"),
            Some("No files selected")
        );
        assert_eq!(
            app.text("picker-open-folder-value"),
            Some("No folder selected")
        );
        assert_eq!(
            app.text("picker-save-file-value"),
            Some("No destination chosen")
        );
        assert_eq!(
            app.text("picker-open-image-value"),
            Some("No image selected")
        );
        assert!(!app.has("picker-open-image-preview"));
        assert_eq!(app.text("picker-color-value"), Some("#2457C5"));
        assert!(app.has_class("picker-color-swatch", "color-fill-2457c5ff"));
        assert_eq!(app.text("picker-font-value"), Some("SF Pro 14pt"));
        assert_eq!(
            app.text("picker-dropdown-value"),
            Some("Selected: macOS AppKit")
        );
        assert_eq!(
            app.text("picker-notif-permission-value"),
            Some("Permission: Not requested")
        );
        assert_eq!(
            app.text("picker-notif-delivery-value"),
            Some("Delivery: No notification sent yet")
        );

        // Server mode must attach signed action state to every interactive trigger, including dropdown.
        if SERVER {
            for trigger_id in [
                "picker-open-file",
                "picker-open-files",
                "picker-open-folder",
                "picker-save-file",
                "picker-open-image",
                "picker-color",
                "picker-font",
                "picker-dropdown-trigger",
                "picker-notif-permission",
                "picker-notif-send",
            ] {
                assert!(
                    app.own_state(trigger_id).is_some(),
                    "Server-rendered {trigger_id} must carry signed action state"
                );
            }
        }

        // File, folder, save, and image pickers ignore empty or default id payloads.
        app.tap("picker-open-file");
        assert_eq!(app.text("picker-open-file-value"), Some("No file selected"));
        app.tap_with_value("picker-open-file", "");
        assert_eq!(app.text("picker-open-file-value"), Some("No file selected"));

        app.tap_with_value("picker-open-file", "/tmp/report.txt");
        assert_eq!(app.text("picker-open-file-value"), Some("/tmp/report.txt"));

        app.tap_with_value("picker-open-files", "/tmp/a.rs\n\n /tmp/b.rs ");
        assert_eq!(
            app.text("picker-open-files-value"),
            Some("/tmp/a.rs\n/tmp/b.rs")
        );

        app.tap_with_value("picker-open-folder", "/tmp/workspace");
        assert_eq!(app.text("picker-open-folder-value"), Some("/tmp/workspace"));

        app.tap_with_value("picker-save-file", "/tmp/export.csv");
        assert_eq!(app.text("picker-save-file-value"), Some("/tmp/export.csv"));

        app.tap_with_value("picker-open-image", "/tmp/photo.png");
        assert_eq!(app.text("picker-open-image-value"), Some("/tmp/photo.png"));
        assert!(app.has("picker-open-image-preview"));

        // Color panel updates text and swatch class.
        app.tap_with_value("picker-color", "#10B981");
        assert_eq!(app.text("picker-color-value"), Some("#10B981"));
        assert!(app.has_class("picker-color-swatch", "color-fill-10b981ff"));

        // Font panel updates font label.
        app.tap_with_value("picker-font", "JetBrains Mono 16pt");
        assert_eq!(app.text("picker-font-value"), Some("JetBrains Mono 16pt"));

        // Native dropdown opens, lists options, selects Linux and Windows, and dismisses.
        assert!(!app.has("picker-dropdown-linux"));
        app.tap("picker-dropdown-trigger");
        assert!(app.has("picker-dropdown-macos"));
        assert!(app.has("picker-dropdown-linux"));
        assert!(app.has("picker-dropdown-windows"));
        assert!(app.has("picker-dropdown-dismiss"));
        if SERVER {
            assert!(
                app.own_state("picker-dropdown-linux").is_some(),
                "Server-rendered picker-dropdown-linux must carry signed action state"
            );
            assert!(
                app.own_state("picker-dropdown-dismiss").is_some(),
                "Server-rendered picker-dropdown-dismiss must carry signed action state"
            );
        }

        app.tap("picker-dropdown-linux");
        assert_eq!(
            app.text("picker-dropdown-value"),
            Some("Selected: Linux Desktop")
        );
        assert!(!app.has("picker-dropdown-linux"));

        app.tap("picker-dropdown-trigger");
        app.tap("picker-dropdown-windows");
        assert_eq!(
            app.text("picker-dropdown-value"),
            Some("Selected: Windows Win32")
        );

        app.tap("picker-dropdown-trigger");
        assert!(app.has("picker-dropdown-dismiss"));
        app.tap("picker-dropdown-dismiss");
        assert!(!app.has("picker-dropdown-macos"));
        assert_eq!(
            app.text("picker-dropdown-value"),
            Some("Selected: Windows Win32")
        );

        // Notifications cover permission and delivery status transitions.
        app.tap("picker-notif-permission");
        assert_eq!(
            app.text("picker-notif-permission-value"),
            Some("Permission: Requested")
        );
        app.tap_with_value("picker-notif-permission", "permission:authorized");
        assert_eq!(
            app.text("picker-notif-permission-value"),
            Some("Permission: Authorized")
        );
        app.tap_with_value("picker-notif-permission", "permission:denied");
        assert_eq!(
            app.text("picker-notif-permission-value"),
            Some("Permission: Denied")
        );
        app.tap_with_value("picker-notif-permission", "permission:not-determined");
        assert_eq!(
            app.text("picker-notif-permission-value"),
            Some("Permission: Not determined")
        );
        app.tap_with_value("picker-notif-permission", "permission:error:timeout");
        assert_eq!(
            app.text("picker-notif-permission-value"),
            Some("Permission: Error: timeout")
        );

        app.tap("picker-notif-send");
        assert_eq!(
            app.text("picker-notif-delivery-value"),
            Some("Delivery: Queued")
        );
        app.tap_with_value("picker-notif-send", "delivery:delivered");
        assert_eq!(
            app.text("picker-notif-delivery-value"),
            Some("Delivery: Delivered")
        );
        app.tap_with_value("picker-notif-send", "delivery:denied");
        assert_eq!(
            app.text("picker-notif-delivery-value"),
            Some("Delivery: Denied by system permission")
        );
        app.tap_with_value("picker-notif-send", "delivery:error:offline");
        assert_eq!(
            app.text("picker-notif-delivery-value"),
            Some("Delivery: Error: offline")
        );
    }

    #[test]
    fn explorer_picker_on_device_exercises_all_nine_cards() {
        verify_picker_panel::<false>();
    }

    #[test]
    fn explorer_picker_server_rendered_exercises_all_nine_cards() {
        verify_picker_panel::<true>();
    }
}
