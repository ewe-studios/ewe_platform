//! Verify `TextInput`, `TextInputSize`, `InputFormat`, `InputPurpose`, and `InputGroup` contracts.

use foundation_ui::{
    components::{Button, InputGroup, TextInput, TextInputSize},
    shared::{
        input_format::{
            InputFormat, InputPurpose, CLEAR_FIELD, CLEAR_ON_ESCAPE, FOCUSED_VALUE, PUBLIC_DRAFT,
            READ_ONLY,
        },
        phone_mask::{PhoneMask, SELECTABLE_INPUT_CLASS, SELECT_ALL_INPUT_CLASS},
    },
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
fn input_default_placeholder_sizes_alignment_appearance_and_states() {
    // Default field renders a TextInput element with the draft value and label.
    let default_field = TextInput::new("display-name", "Display name")
        .with_placeholder("Enter display name")
        .with_change("host:change")
        .with_submit("host:submit")
        .with_action_state()
        .render("Jane Doe");
    assert_eq!(default_field.tag, Some(HtmlTag::from_name("TextInput")));
    assert_eq!(attr(&default_field, "id"), Some("display-name"));
    assert_eq!(attr(&default_field, "a11y_label"), Some("Display name"));
    assert_eq!(attr(&default_field, "value"), Some("Jane Doe"));
    assert_eq!(
        attr(&default_field, "placeholder"),
        Some("Enter display name")
    );
    assert_eq!(attr(&default_field, "enabled"), None);
    assert_eq!(attr(&default_field, "ewe:on:change"), Some("host:change"));
    assert_eq!(attr(&default_field, "ewe:on:submit"), Some("host:submit"));
    assert_eq!(default_field.parts, [Part::state_marker(0)]);
    assert!(has_class(&default_field, "text-input"));

    // Search helper renders SearchInput with explicit enabled attribute and search icon class.
    let search = TextInput::search("catalog-query", "Search components")
        .with_search_icon()
        .with_placeholder("Find component")
        .render("");
    assert_eq!(search.tag, Some(HtmlTag::from_name("SearchInput")));
    assert_eq!(attr(&search, "enabled"), Some("true"));
    assert!(has_class(&search, "input-search-icon"));

    // Explicit enabled control adds enabled="true" on regular TextInput.
    let explicit = TextInput::new("explicit-field", "Explicit")
        .with_explicit_enabled(true)
        .render("ok");
    assert_eq!(attr(&explicit, "enabled"), Some("true"));

    // Size variants map to the expected utility classes.
    let sizes = [
        (TextInputSize::XSmall, "text-input-xsmall"),
        (TextInputSize::Small, "text-input-small"),
        (TextInputSize::Medium, "text-input-medium"),
        (TextInputSize::Large, "text-input-large"),
    ];
    for (size, expected_class) in sizes {
        let sized = TextInput::new("sized-input", "Sized")
            .with_size(size)
            .render("text");
        assert!(has_class(&sized, "text-input"));
        assert!(has_class(&sized, expected_class));
        assert_eq!(size.class(), expected_class);
    }

    // Alignment helpers keep only the latest horizontal alignment class.
    let centered = TextInput::new("center-field", "Centered")
        .with_right_aligned()
        .with_center_aligned()
        .render("mid");
    assert!(has_class(&centered, "text-input-align-center"));
    assert!(!has_class(&centered, "text-input-align-right"));

    let right = TextInput::new("right-field", "Right")
        .with_center_aligned()
        .with_right_aligned()
        .render("end");
    assert!(has_class(&right, "text-input-align-right"));
    assert!(!has_class(&right, "text-input-align-center"));

    // Frameless appearance and invalid error state emit dedicated classes.
    let invalid_frameless = TextInput::new("err-field", "Error field")
        .with_appearance(false)
        .with_invalid(true)
        .with_utility_classes("custom-ring")
        .render("bad");
    assert!(has_class(&invalid_frameless, "text-input-frameless"));
    assert!(has_class(&invalid_frameless, "text-input-invalid"));
    assert!(has_class(&invalid_frameless, "custom-ring"));

    // Read-only keeps editing actions unless disabled, while disabled suppresses actions and state.
    let readonly = TextInput::new("ro-field", "Read-only")
        .read_only()
        .with_change("host:change")
        .render("Locked");
    assert!(has_class(&readonly, READ_ONLY));
    assert_eq!(attr(&readonly, "enabled"), None);
    assert_eq!(attr(&readonly, "ewe:on:change"), Some("host:change"));

    let disabled = TextInput::new("off-field", "Disabled")
        .with_change("host:change")
        .with_submit("host:submit")
        .with_action_state()
        .render_enabled("Frozen", false);
    assert_eq!(attr(&disabled, "enabled"), Some("false"));
    assert_eq!(attr(&disabled, "ewe:on:change"), None);
    assert_eq!(attr(&disabled, "ewe:on:submit"), None);
    assert!(disabled.parts.is_empty());
    assert!(has_class(&disabled, "text-input-disabled"));
}

#[test]
fn input_password_mask_reveal_and_content_purposes() {
    let purposes = [
        (InputPurpose::Name, false),
        (InputPurpose::Username, false),
        (InputPurpose::Password, true),
        (InputPurpose::NewPassword, true),
        (InputPurpose::OneTimeCode, false),
        (InputPurpose::Email, false),
        (InputPurpose::Telephone, false),
        (InputPurpose::Url, false),
        (InputPurpose::CreditCardNumber, false),
        (InputPurpose::CreditCardExpiration, false),
        (InputPurpose::CreditCardSecurityCode, true),
        (InputPurpose::PostalCode, false),
    ];

    for (purpose, expected_masked) in purposes {
        let field = TextInput::new("purpose-field", "Purpose")
            .with_purpose(purpose)
            .render("value");
        let classes = attr(&field, "class").expect("Purpose field emits classes");
        assert_eq!(InputPurpose::from_classes(classes), Some(purpose));
        assert_eq!(has_class(&field, "masked-input"), expected_masked);
    }

    // Email role convenience helper binds the email purpose class.
    let email = TextInput::new("email-field", "Email")
        .with_email_role()
        .render("a@b.c");
    assert_eq!(
        InputPurpose::from_classes(attr(&email, "class").unwrap()),
        Some(InputPurpose::Email)
    );

    // Explicit masked(true) masks text, and omitting masked reveals text while keeping role.
    let masked = TextInput::new("pw-field", "Password")
        .with_purpose(InputPurpose::Password)
        .masked(true)
        .render("secret");
    assert!(has_class(&masked, "masked-input"));

    let revealed = TextInput::new("pw-field", "Password")
        .with_purpose(InputPurpose::Password)
        .masked(false)
        .render("secret");
    assert!(!has_class(&revealed, "masked-input"));
    assert_eq!(
        InputPurpose::from_classes(attr(&revealed, "class").unwrap()),
        Some(InputPurpose::Password)
    );
}

#[test]
fn input_group_addons_clear_select_all_sizes_and_invalid_states() {
    let field = TextInput::new("search-box", "Search")
        .with_placeholder("Search...")
        .with_change("host:change")
        .with_submit("host:submit");
    let clear_btn = Button::new("search-clear", "Clear", "host:clear");
    let extra_btn = Button::new("search-info", "Info", "host:info").with_value("info");
    let group = InputGroup::new("search-group", field)
        .with_size(TextInputSize::Large)
        .with_invalid(true)
        .with_utility_classes("extra-group")
        .with_inline_start(InputGroup::addon_icon(
            "search-icon",
            "Search",
            "/explorer-media/search.svg",
            14,
        ))
        .with_inline_end(InputGroup::addon_text("search-hint", "⌘K"))
        .with_block_start(InputGroup::addon_text("search-header", "Filter"))
        .with_block_end(InputGroup::addon_text("search-footer", "Press Enter"))
        .with_select_all("search-select-all", "Select all")
        .with_clear_action(clear_btn)
        .with_addon(extra_btn)
        .render_frame("query", true);

    assert_eq!(attr(&group, "id"), Some("search-group"));
    assert!(has_class(&group, "input-group"));
    assert!(has_class(&group, "input-group-invalid"));
    assert!(has_class(&group, "input-group-has-blocks"));
    assert!(has_class(&group, "input-group-large"));
    assert!(has_class(&group, "extra-group"));

    let inner = find_by_id(&group, "search-box").expect("Inner input renders");
    assert!(has_class(inner, "input-group-control"));
    assert!(has_class(inner, "text-input-frameless"));
    assert!(has_class(inner, SELECTABLE_INPUT_CLASS));
    assert_eq!(attr(inner, "value"), Some("query"));

    let icon = find_by_id(&group, "search-icon").expect("Leading icon renders");
    assert!(has_class(icon, "input-group-addon-icon"));
    assert_eq!(attr(icon, "width"), Some("14"));
    assert_eq!(attr(icon, "height"), Some("14"));

    let select_all = find_by_id(&group, "search-select-all").expect("Select-all button renders");
    assert!(has_class(select_all, SELECT_ALL_INPUT_CLASS));
    assert_eq!(attr(select_all, "value"), Some("search-box"));

    let clear = find_by_id(&group, "search-clear").expect("Clear button renders");
    assert!(has_class(clear, CLEAR_FIELD));
    assert_eq!(attr(clear, "value"), Some("search-box"));
    assert_eq!(attr(clear, "ewe:on:tap"), Some("host:clear"));

    let block_start = find_by_id(&group, "search-header").expect("Block start addon renders");
    assert!(has_class(block_start, "input-group-block-start"));
    let block_end = find_by_id(&group, "search-footer").expect("Block end addon renders");
    assert!(has_class(block_end, "input-group-block-end"));

    // Disabled InputGroup adds disabled class and blocks child interaction bindings.
    let disabled_group = InputGroup::new(
        "locked-group",
        TextInput::new("locked-box", "Locked").with_change("host:change"),
    )
    .with_size(TextInputSize::XSmall)
    .with_clear_action(Button::new("locked-clear", "Clear", "host:clear"))
    .render_frame("fixed", false);
    assert!(has_class(&disabled_group, "input-group-disabled"));
    assert!(has_class(&disabled_group, "input-group-xsmall"));
    let locked_input = find_by_id(&disabled_group, "locked-box").unwrap();
    assert_eq!(attr(locked_input, "enabled"), Some("false"));
    assert_eq!(attr(locked_input, "ewe:on:change"), None);
    let locked_clear = find_by_id(&disabled_group, "locked-clear").unwrap();
    assert_eq!(attr(locked_clear, "enabled"), Some("false"));
    assert_eq!(attr(locked_clear, "ewe:on:tap"), None);
}

#[test]
fn input_formats_phone_mask_keyboard_tokens_and_menus() {
    // Format round-trips and validation rules behave deterministically.
    let formats = [
        InputFormat::Decimal { fraction_digits: 3 },
        InputFormat::Pattern("AAA-###-AAA"),
        InputFormat::Digits,
        InputFormat::AsciiAlphanumeric,
        InputFormat::Float,
    ];
    for format in formats {
        let field = TextInput::new("fmt-field", "Format")
            .with_format(format)
            .render("");
        let classes = attr(&field, "class").unwrap();
        let parsed = InputFormat::from_classes(classes).expect("Format parses from classes");
        assert_eq!(parsed.display(""), Some(String::new()));
    }
    assert_eq!(
        InputFormat::Decimal { fraction_digits: 2 }.display("1234.5"),
        Some("1,234.5".to_owned())
    );
    assert_eq!(
        InputFormat::Decimal { fraction_digits: 2 }.display("12.345"),
        None
    );
    assert_eq!(
        InputFormat::Pattern("AAA-###").display("abc12"),
        Some("abc-12".to_owned())
    );
    assert_eq!(InputFormat::Pattern("AAA-###").display("1abc"), None);
    assert_eq!(InputFormat::Digits.display("042"), Some("042".to_owned()));
    assert_eq!(InputFormat::Digits.display("42a"), None);
    assert_eq!(
        InputFormat::AsciiAlphanumeric.display("Ab9"),
        Some("Ab9".to_owned())
    );
    assert_eq!(InputFormat::AsciiAlphanumeric.display("a-b"), None);
    assert_eq!(InputFormat::Float.display("-3.5"), Some("-3.5".to_owned()));
    assert_eq!(InputFormat::Float.display("12x"), None);

    // Phone mask keeps raw digits on value and formats ten digits cleanly.
    let phone = TextInput::new("phone-field", "Phone")
        .with_phone_mask()
        .render("(415)-555-01989");
    assert_eq!(attr(&phone, "value"), Some("4155550198"));
    assert_eq!(PhoneMask::format("4155550198"), "(415)-555-0198");

    // Keyboard options, focused readout, atomic tokens, suggestions, context menu, and paste helper.
    let text = "Ask @Alice to review [Image 1]";
    let resolved = TextInput::resolve_atomic_ranges(
        text,
        &[("@Alice", "person:alice"), ("[Image 1]", "image:1")],
    );
    assert_eq!(resolved, vec![("person:alice", 4..10), ("image:1", 21..30)]);

    let composer = TextInput::new("composer", "Message")
        .with_clear_on_escape()
        .with_public_draft()
        .with_suggestion_actions("composer-prev", "composer-next")
        .with_context_menu("composer-menu")
        .with_atomic_ranges(resolved.iter().map(|(_, range)| range.clone()))
        .render(text);
    assert!(has_class(&composer, CLEAR_ON_ESCAPE));
    assert!(has_class(&composer, PUBLIC_DRAFT));
    assert!(has_class(&composer, SELECTABLE_INPUT_CLASS));
    assert!(has_class(&composer, "input-up-composer-prev"));
    assert!(has_class(&composer, "input-down-composer-next"));
    assert!(has_class(&composer, "input-context-trigger-composer-menu"));

    let classes = attr(&composer, "class").unwrap();
    let parsed_ranges: Vec<_> = TextInput::atomic_ranges(classes, text).collect();
    assert_eq!(parsed_ranges, vec![4..10, 21..30]);

    let readout = TextInput::focused_value("focused-readout", "Value: None");
    assert_eq!(readout.tag, Some(HtmlTag::from_name("Text")));
    assert_eq!(attr(&readout, "id"), Some("focused-readout"));
    assert!(has_class(&readout, FOCUSED_VALUE));
    assert_eq!(text_content(&readout), Some("Value: None"));

    let paste_btn = TextInput::new("target-field", "Target")
        .paste_action(Button::new("paste-btn", "Paste", "host:paste"))
        .render(true);
    assert_eq!(attr(&paste_btn, "value"), Some("target-field"));
    assert!(has_class(&paste_btn, "input-paste-field"));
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
        _kind: NodeKind,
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
                    _kind: NodeKind::STACK,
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

        fn edit(&mut self, id: &str, value: &str) {
            self.dispatch_field_event(id, "CHANGE", "change", value);
        }

        fn toggle_checkbox(&mut self, id: &str) {
            self.dispatch_field_event(id, "CHANGE", "change", "toggle");
        }

        fn submit(&mut self, id: &str, value: &str) {
            self.dispatch_field_event(id, "SUBMIT", "submit", value);
        }

        fn dispatch_field_event(&mut self, id: &str, binding: &str, event_name: &str, value: &str) {
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing node {id:?}"));
            let action = self.nodes[&node_id]
                .actions
                .get(binding)
                .cloned()
                .unwrap_or_else(|| panic!("Node {id:?} lacks {binding} action"));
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
                            _kind: v.kind,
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

    fn verify_input_explorer_panel<const SERVER: bool>() {
        let mut h = ExplorerHarness::new::<SERVER>();
        h.tap("Input");
        assert_eq!(h.text("panel-title"), "Input");

        // All 18 Explorer sections mount cleanly.
        for section_id in [
            "input-default",
            "input-states",
            "input-content-type",
            "input-alignment",
            "input-prefix-suffix",
            "input-composed-states",
            "input-currency-sec",
            "input-phone-sec",
            "input-pattern-sec",
            "input-validation-sec",
            "input-escape-sec",
            "input-focused-sec",
            "input-custom-sec",
            "input-context-sec",
            "input-color-sec",
            "input-tokens-sec",
            "input-list-sec",
            "input-completion-sec",
        ] {
            assert!(h.has(section_id), "Missing section {section_id}");
        }

        // Toolbar switches size across XSmall, Small, Large, and back to Medium.
        assert_eq!(h.text("input-story-size"), "Size: Medium");
        for (choice_id, expected_label, expected_class) in [
            (
                "input-story-size-xsmall",
                "Size: XSmall",
                "text-input-xsmall",
            ),
            ("input-story-size-small", "Size: Small", "text-input-small"),
            ("input-story-size-large", "Size: Large", "text-input-large"),
            (
                "input-story-size-medium",
                "Size: Medium",
                "text-input-medium",
            ),
        ] {
            h.tap("input-story-size");
            assert!(h.has("input-story-size-menu"));
            h.tap(choice_id);
            assert!(!h.has("input-story-size-menu"));
            assert_eq!(h.text("input-story-size"), expected_label);
            assert!(h.has_class("input-default-1", expected_class));
        }

        // Default clear button clears draft and disappears, then reappears on edit.
        assert!(h.has("input-default-1-clear"));
        h.tap("input-default-1-clear");
        assert_eq!(h.prop("input-default-1", PropId::VALUE), Some(""));
        assert!(!h.has("input-default-1-clear"));
        h.edit("input-default-1", "Updated draft");
        assert_eq!(
            h.prop("input-default-1", PropId::VALUE),
            Some("Updated draft")
        );
        assert!(h.has("input-default-1-clear"));

        // Disabled and read-only states keep their expected properties.
        assert_eq!(
            h.prop("input-state-disabled", PropId::ENABLED),
            Some("false")
        );
        assert!(h.has_class("input-state-readonly", "input-read-only"));

        // Password mask toggle reveals and hides password while keeping its draft.
        assert!(h.has_class("input-state-password", "masked-input"));
        h.tap("input-state-password-toggle");
        assert!(!h.has_class("input-state-password", "masked-input"));
        h.tap("input-state-password-toggle");
        assert!(h.has_class("input-state-password", "masked-input"));
        h.tap("input-state-password-clear");
        assert_eq!(h.prop("input-state-password", PropId::VALUE), Some(""));
        assert!(!h.has("input-state-password-clear"));

        // Content type password toggles reveal and mask their inputs.
        for field_id in ["input-ct-password", "input-ct-new-password", "input-ct-cvc"] {
            assert!(h.has_class(field_id, "masked-input"));
            h.tap(&format!("{field_id}-toggle"));
            assert!(!h.has_class(field_id, "masked-input"));
        }

        // Prefix, both, suffix, and composed fields show clear buttons when nonempty.
        h.edit("input-prefix", "query");
        assert!(h.has("input-prefix-clear"));
        h.tap("input-prefix-clear");
        assert!(!h.has("input-prefix-clear"));

        h.edit("input-both", "abc");
        assert!(h.has("input-both-clear"));
        h.tap("input-both-clear");
        assert!(!h.has("input-both-clear"));

        h.edit("input-suffix", "Ab9");
        assert!(h.has("input-suffix-clear"));
        h.edit("input-suffix", "invalid-!");
        assert_eq!(h.prop("input-suffix", PropId::VALUE), Some("Ab9"));

        assert_eq!(
            h.prop("input-complete-disabled", PropId::ENABLED),
            Some("false")
        );
        h.tap("input-complete-clear");
        assert!(!h.has("input-complete-clear"));

        // Currency, phone mask, pattern, validation, and escape clear update their readouts.
        h.edit("input-currency", "1234.5");
        assert_eq!(h.text("input-currency-value"), "Value: \"1234.5\"");
        h.edit("input-phone", "415-555-0198");
        assert_eq!(h.text("input-phone-value"), "Value: \"(415)-555-0198\"");
        assert_eq!(h.text("input-phone-unmask"), "Unmask Value: \"4155550198\"");
        h.edit("input-pattern", "abc123def");
        assert_eq!(h.text("input-pattern-value"), "Value: \"abc-123-def\"");
        assert_eq!(
            h.text("input-pattern-unmask"),
            "Unmask Value: \"abc123def\""
        );
        h.edit("input-escape", "esc");
        assert!(h.has("input-escape-clear"));
        h.tap("input-escape-clear");
        assert!(!h.has("input-escape-clear"));

        // Context menu opens, runs custom action, and closes cleanly.
        h.edit("input-context-field", "hello");
        h.tap("input-context-open");
        assert!(h.has("input-context-popup"));
        h.tap("input-context-custom");
        assert!(!h.has("input-context-popup"));
        assert_eq!(h.text("input-context-status"), "Selected: hello");

        // Atomic inline tokens support insert, save, restore, readonly, disabled, send, and chip status.
        h.tap("input-single-tokens-cmd");
        assert!(h.text("input-single-tokens-text").contains("/commit-pr"));
        h.tap("input-single-tokens-save");
        assert_eq!(h.text("input-single-tokens-status"), "Draft saved");
        h.edit("input-single-tokens", "Temporary draft");
        h.tap("input-single-tokens-restore");
        assert!(h.text("input-single-tokens-text").contains("/commit-pr"));
        assert_eq!(h.text("input-single-tokens-status"), "Draft restored");
        h.tap("input-single-tokens-chip-0");
        assert!(!h.text("input-single-tokens-status").is_empty());
        h.tap("input-single-tokens-send");
        assert!(h.text("input-single-tokens-status").starts_with("Sent "));
        h.toggle_checkbox("input-single-tokens-readonly");
        assert!(h.has_class("input-single-tokens", "input-read-only"));
        h.toggle_checkbox("input-single-tokens-readonly");
        assert!(!h.has_class("input-single-tokens", "input-read-only"));
        h.toggle_checkbox("input-single-tokens-disabled");
        assert_eq!(
            h.prop("input-single-tokens", PropId::ENABLED),
            Some("false")
        );
        h.toggle_checkbox("input-single-tokens-disabled");
        assert_eq!(h.prop("input-single-tokens", PropId::ENABLED), None);

        // List suggestions and variable completion popups select items and handle submit.
        h.edit("input-metric-field", "cpu");
        assert!(h.has("input-metric-popup"));
        h.tap("input-metric-item-0");
        assert!(!h.has("input-metric-popup"));
        assert_eq!(
            h.prop("input-metric-field", PropId::VALUE),
            Some("cpu.load")
        );

        h.edit("input-completion-field", "echo $HO");
        assert!(h.has("input-completion-popup"));
        h.tap("input-completion-item-0");
        assert!(!h.has("input-completion-popup"));
        assert_eq!(h.text("input-completion-status"), "Completed $HOME");
        h.submit("input-completion-field", "echo $HOME");
        assert_eq!(
            h.text("input-completion-status"),
            "Submitted \"echo $HOME\""
        );
    }

    #[test]
    fn input_explorer_panel_local_and_server_actions_work() {
        verify_input_explorer_panel::<false>();
        verify_input_explorer_panel::<true>();
    }
}
