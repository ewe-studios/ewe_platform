//! Verify `Select`, `SelectSize`, `SelectOption`, `SelectGroup`, `SelectState`, and Explorer flows without a host.

use core::num::NonZeroU32;

use foundation_ui::components::pickers::{
    DropdownMode, PickerPresentation, Select, SelectActions, SelectClearButton,
    SelectDismissButton, SelectGroup, SelectOption, SelectSize, SelectState,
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
    let node = find_by_id(root, id).unwrap_or_else(|| panic!("Missing node {id:?}"));
    let mut out = String::new();
    collect_text(node, &mut out);
    out
}

#[test]
fn select_default_placeholder_sizes_and_dimensions_render() {
    assert_eq!(SelectSize::default(), SelectSize::Medium);
    assert_eq!(SelectSize::XSmall.height(), 24);
    assert_eq!(SelectSize::Small.height(), 28);
    assert_eq!(SelectSize::Medium.height(), 32);
    assert_eq!(SelectSize::Large.height(), 44);
    assert_eq!(SelectSize::XSmall.label(), "XSmall");
    assert_eq!(SelectSize::Small.label(), "Small");
    assert_eq!(SelectSize::Medium.label(), "Medium");
    assert_eq!(SelectSize::Large.label(), "Large");

    let sizes = [
        (
            SelectSize::XSmall,
            "24",
            "12",
            "select-size-xs",
            "select-option-xs",
            "radio-size-xsmall",
        ),
        (
            SelectSize::Small,
            "28",
            "14",
            "select-size-sm",
            "select-option-sm",
            "radio-size-small",
        ),
        (
            SelectSize::Medium,
            "32",
            "14",
            "select-size-md",
            "select-option-md",
            "radio-size-small",
        ),
        (
            SelectSize::Large,
            "44",
            "16",
            "select-size-lg",
            "select-option-lg",
            "radio-size-medium",
        ),
    ];

    for (size, height, icon_px, trigger_cls, option_cls, radio_cls) in sizes {
        let select = Select::new(
            "picker",
            "Please select",
            SelectActions::single("host:select"),
            vec![
                SelectOption::new("alpha", "Alpha"),
                SelectOption::new("beta", "Beta"),
            ],
        )
        .with_size(size)
        .with_trigger_width(260)
        .with_label_width(210)
        .with_menu_width(320)
        .with_option_width(312)
        .with_popup_label("Choices")
        .with_results_panel(NonZeroU32::new(160).expect("Height is positive"));

        let mut state = SelectState::new();
        let closed = select.render(&state, true);
        assert_eq!(closed.tag, Some(HtmlTag::from_name("Select")));
        assert_eq!(attr(&closed, "id"), Some("picker"));
        assert_eq!(attr(&closed, "a11y_label"), Some("Please select"));
        assert_eq!(attr(&closed, "expanded"), Some("false"));
        assert_eq!(attr(&closed, "enabled"), Some("true"));
        assert_eq!(attr(&closed, "value"), None);
        assert!(find_by_id(&closed, "picker-menu").is_none());

        let trigger = find_by_id(&closed, "picker-trigger").expect("Trigger renders");
        assert_eq!(attr(trigger, "width"), Some("260"));
        assert_eq!(attr(trigger, "height"), Some(height));
        assert_eq!(attr(trigger, "value"), Some("open"));
        assert_eq!(attr(trigger, "ewe:on:tap"), Some("host:select"));
        assert!(has_class(trigger, "select-choice"));
        assert!(has_class(trigger, trigger_cls));
        assert!(!has_class(trigger, "kit-combo-trigger-open"));
        assert_eq!(text_by_id(&closed, "picker-trigger"), "Please select");

        let icon = find_by_id(&closed, "picker-icon").expect("Chevron icon renders");
        assert_eq!(
            attr(icon, "source"),
            Some("/explorer-media/chevron-down.svg")
        );
        assert_eq!(attr(icon, "width"), Some(icon_px));

        state.open();
        let open = select.render(&state, true);
        assert_eq!(attr(&open, "expanded"), Some("true"));
        let open_trigger = find_by_id(&open, "picker-trigger").expect("Open trigger renders");
        assert_eq!(attr(open_trigger, "value"), Some("close"));
        assert!(has_class(open_trigger, "kit-combo-trigger-open"));

        let popup = find_by_id(&open, "picker-menu").expect("Popup renders");
        assert_eq!(attr(popup, "a11y_label"), Some("Choices"));
        assert!(has_class(popup, "select-popup"));
        let results = find_by_id(&open, "picker-results").expect("Scrollable results render");
        assert_eq!(attr(results, "height"), Some("160"));
        assert!(has_class(results, "select-popup-list"));

        let opt = find_by_id(&open, "picker-alpha").expect("Option row renders");
        assert_eq!(attr(opt, "width"), Some("312"));
        assert_eq!(attr(opt, "checked"), Some("false"));
        assert!(has_class(opt, "select-option"));
        assert!(has_class(opt, option_cls));
        assert!(has_class(opt, radio_cls));
    }

    let custom_height = Select::new(
        "custom-h",
        "Pick one",
        SelectActions::single("host:pick"),
        vec![SelectOption::new("one", "One")],
    )
    .with_trigger_height(52);
    let tree = custom_height.render(&SelectState::new(), true);
    let trigger = find_by_id(&tree, "custom-h-trigger").expect("Trigger renders");
    assert_eq!(attr(trigger, "height"), Some("52"));
    assert_eq!(attr(trigger, "width"), None);
}

#[test]
fn select_groups_icons_descriptions_prefix_truncation_and_search_render() {
    let select =
        Select::new(
            "country",
            "Please select",
            SelectActions::single("host:country"),
            vec![SelectOption::new("featured", "Featured Choice")
                .with_description("Pinned top option")],
        )
        .with_groups(vec![
            SelectGroup::new(
                "group-a",
                "Group A",
                vec![SelectOption::new("ar", "Argentina").with_trigger_label("Argentina (AR)")],
            ),
            SelectGroup::new(
                "group-j",
                "Group J",
                vec![SelectOption::new("jp", "Japan").with_trigger_label("Japan (JP)")],
            ),
        ])
        .with_searchable(true)
        .with_search_placeholder("Find country")
        .with_search_icon("/explorer-media/custom-search.svg")
        .with_empty_label("Nothing matches")
        .with_variable_item_height(true)
        .with_trigger_icon("/explorer-media/select-search.svg", "Search icon")
        .with_plain_trigger_when_selected(true)
        .with_title_prefix("Region: ")
        .with_max_title_chars(16);

    assert_eq!(select.groups_count_check(), 2);

    let mut state = SelectState::new();
    let closed_empty = select.render(&state, true);
    let custom_icon = find_by_id(&closed_empty, "country-icon").expect("Custom icon renders");
    assert_eq!(
        attr(custom_icon, "source"),
        Some("/explorer-media/select-search.svg")
    );
    assert_eq!(attr(custom_icon, "width"), Some("12"));
    assert_eq!(attr(custom_icon, "a11y_label"), Some(""));

    // Selecting an option applies trigger_label, title_prefix, truncation, and plain trigger mode.
    state.choose("AR");
    assert_eq!(select.formatted_title(state.selected()), "Region: Argen…");
    let closed_selected = select.render(&state, true);
    assert_eq!(attr(&closed_selected, "value"), Some("ar"));
    assert!(find_by_id(&closed_selected, "country-icon").is_none());
    assert_eq!(
        text_by_id(&closed_selected, "country-trigger"),
        "Region: Argen…"
    );

    // Searching filters groups and displays custom search icon, placeholder, and descriptions.
    state.open();
    assert!(select.matches_query("JP", "jap"));
    assert!(!select.matches_query("AR", "jap"));
    state.set_query("jap");
    let filtered = select.render(&state, true);
    let search_icon = find_by_id(&filtered, "country-search-icon").expect("Search icon renders");
    assert_eq!(
        attr(search_icon, "source"),
        Some("/explorer-media/custom-search.svg")
    );
    let query_field = find_by_id(&filtered, "country-query").expect("Search input renders");
    assert_eq!(attr(query_field, "placeholder"), Some("Find country"));
    assert!(has_class(query_field, "popup-initial-focus"));
    assert!(find_by_id(&filtered, "country-group-a-heading").is_none());
    assert_eq!(text_by_id(&filtered, "country-group-j-heading"), "Group J");
    assert!(find_by_id(&filtered, "country-jp").is_some());

    // Variable item height attaches class and description text.
    state.set_query("featured");
    let variable = select.render(&state, true);
    let featured = find_by_id(&variable, "country-featured").expect("Featured option renders");
    assert!(has_class(featured, "select-option-variable"));
    assert!(text_by_id(&variable, "country-featured").contains("Pinned top option"));

    // Unmatched search shows custom empty state and hides all groups.
    state.set_query("zzzz");
    let empty = select.render(&state, true);
    assert_eq!(text_by_id(&empty, "country-empty"), "Nothing matches");
    assert!(find_by_id(&empty, "country-group-j-heading").is_none());

    // without_trigger_icon removes the trailing icon even before selection.
    let no_icon = Select::new(
        "plain",
        "None",
        SelectActions::single("host:plain"),
        vec![SelectOption::new("x", "X")],
    )
    .without_trigger_icon();
    let plain_tree = no_icon.render(&SelectState::new(), true);
    assert!(find_by_id(&plain_tree, "plain-icon").is_none());
}

trait SelectGroupsCheck {
    fn groups_count_check(&self) -> usize;
}

impl SelectGroupsCheck for Select {
    fn groups_count_check(&self) -> usize {
        self.find_option(Some("ar")).is_some() as usize
            + self.find_option(Some("jp")).is_some() as usize
    }
}

#[test]
fn select_disabled_options_disabled_control_clear_dismiss_and_callbacks_work() {
    let locked_opt = SelectOption::new("locked", "Locked").with_enabled(false);
    assert!(!locked_opt.is_enabled());
    assert_eq!(locked_opt.value(), "locked");
    assert_eq!(locked_opt.label(), "Locked");
    assert_eq!(locked_opt.description(), None);

    let actions = SelectActions::new("host:toggle", "host:query", "host:select")
        .with_dismiss("host:dismiss")
        .with_clear("host:clear");

    let select = Select::new(
        "item",
        "Please select",
        actions,
        vec![
            SelectOption::new("open", "Open").with_description("Available now"),
            locked_opt,
        ],
    )
    .with_searchable(true)
    .with_trigger_width(280)
    .with_clear_trigger_width(248)
    .with_trigger_classes("custom-enabled", "custom-disabled")
    .with_clear_button(
        SelectClearButton::new("item-clear", "Clear", "/explorer-media/close.svg")
            .with_class("custom-clear-btn"),
    )
    .with_dismiss_button(SelectDismissButton::new("item-dismiss", "Close", "dismiss"))
    .with_action_state(true)
    .with_mode(DropdownMode::Native);

    assert_eq!(select.presentation(), PickerPresentation::Native);

    // State lifecycle transitions clear query and close as expected.
    let mut state = SelectState::new();
    state.toggle();
    assert!(state.is_open());
    state.set_query("op");
    assert_eq!(state.query(), "op");
    state.toggle();
    assert!(!state.is_open());
    assert_eq!(state.query(), "");
    state.set_open(true);
    assert!(state.is_open());
    state.choose("open");
    assert_eq!(state.selected(), Some("open"));
    assert!(!state.is_open());

    // Open enabled control exposes distinct callback actions and state markers.
    state.open();
    let open_tree = select.render(&state, true);
    let control = find_by_id(&open_tree, "item").expect("Select root renders");
    assert!(has_class(control, "native-picker"));
    assert!(has_class(control, "native-dropdown"));

    let trigger = find_by_id(&open_tree, "item-trigger").expect("Trigger renders");
    assert_eq!(attr(trigger, "width"), Some("248"));
    assert_eq!(attr(trigger, "ewe:on:tap"), Some("host:toggle"));
    assert!(has_class(trigger, "custom-enabled"));
    assert_eq!(trigger.parts, [Part::state_marker(0)]);

    let query = find_by_id(&open_tree, "item-query").expect("Search query renders");
    assert_eq!(attr(query, "ewe:on:change"), Some("host:query"));
    assert_eq!(query.parts, [Part::state_marker(0)]);

    let enabled_opt = find_by_id(&open_tree, "item-open").expect("Enabled option renders");
    assert_eq!(attr(enabled_opt, "checked"), Some("true"));
    assert_eq!(attr(enabled_opt, "enabled"), Some("true"));
    assert_eq!(attr(enabled_opt, "ewe:on:tap"), Some("host:select"));
    assert_eq!(enabled_opt.parts, [Part::state_marker(0)]);

    let disabled_opt = find_by_id(&open_tree, "item-locked").expect("Disabled option renders");
    assert_eq!(attr(disabled_opt, "enabled"), Some("false"));
    assert_eq!(attr(disabled_opt, "ewe:on:tap"), None);
    assert!(has_class(disabled_opt, "select-option-disabled"));
    assert!(disabled_opt.parts.is_empty());

    let clear_btn = find_by_id(&open_tree, "item-clear").expect("Clear button renders");
    assert_eq!(attr(clear_btn, "ewe:on:tap"), Some("host:clear"));
    assert!(has_class(clear_btn, "custom-clear-btn"));
    assert_eq!(clear_btn.parts, [Part::state_marker(0)]);

    let dismiss_btn = find_by_id(&open_tree, "item-dismiss").expect("Dismiss button renders");
    assert_eq!(attr(dismiss_btn, "ewe:on:tap"), Some("host:dismiss"));
    assert!(has_class(dismiss_btn, "popup-escape-dismiss"));
    assert_eq!(dismiss_btn.parts, [Part::state_marker(0)]);

    // Disabled Select keeps selection visible, omits popup, and disables trigger and clear button.
    let disabled_tree = select.render(&state, false);
    let disabled_root = find_by_id(&disabled_tree, "item").expect("Disabled select renders");
    assert_eq!(attr(disabled_root, "enabled"), Some("false"));
    assert_eq!(attr(disabled_root, "expanded"), Some("false"));
    assert_eq!(attr(disabled_root, "value"), Some("open"));
    assert!(find_by_id(&disabled_tree, "item-menu").is_none());

    let disabled_trigger =
        find_by_id(&disabled_tree, "item-trigger").expect("Disabled trigger renders");
    assert_eq!(attr(disabled_trigger, "enabled"), Some("false"));
    assert_eq!(attr(disabled_trigger, "ewe:on:tap"), None);
    assert!(has_class(disabled_trigger, "custom-disabled"));
    assert!(disabled_trigger.parts.is_empty());

    let disabled_clear = find_by_id(&disabled_tree, "item-clear").expect("Disabled clear renders");
    assert_eq!(attr(disabled_clear, "enabled"), Some("false"));
    assert_eq!(attr(disabled_clear, "ewe:on:tap"), None);

    // Clearing selection removes the clear button and resets trigger width.
    state.clear();
    let cleared_tree = select.render(&state, true);
    assert!(find_by_id(&cleared_tree, "item-clear").is_none());
    let cleared_trigger =
        find_by_id(&cleared_tree, "item-trigger").expect("Cleared trigger renders");
    assert_eq!(attr(cleared_trigger, "width"), Some("280"));
}

#[cfg(feature = "web")]
mod web_select {
    use std::{cell::RefCell, rc::Rc};

    use foundation_ui::web::{
        behaviour::BEHAVIOURS,
        machinery::listbox::LISTBOX_JS,
        pickers::SELECT_ALIGN_JS,
        positioning::{PlacementAlign, PlacementSide},
        select, PickItem, SelectConfig,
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

    #[test]
    fn web_select_keyboard_alignment_disabled_and_selection_updates() {
        assert!(!BEHAVIOURS.is_empty());
        assert!(LISTBOX_JS.contains("ArrowDown"));
        assert!(LISTBOX_JS.contains("ArrowUp"));
        assert!(LISTBOX_JS.contains("Home"));
        assert!(LISTBOX_JS.contains("End"));
        assert!(LISTBOX_JS.contains("Enter"));
        assert!(SELECT_ALIGN_JS.contains("data-selected"));

        let (app, sent) = App::mock();
        let (ctx, rcv) = app.context();
        let (open, set_open) = ctx.signal(false);
        let (value, set_value) = ctx.signal::<Option<String>>(None);

        let mut locked_item = PickItem::with_label("locked".to_owned(), "Locked");
        locked_item.disabled = true;
        let items = vec![
            PickItem::with_label("apple".to_owned(), "Apple"),
            locked_item,
            PickItem::with_label("orange".to_owned(), "Orange"),
        ];

        let cfg = SelectConfig {
            placeholder: "Choose fruit".into(),
            modal: false,
            name: Some("fruit".into()),
            side: PlacementSide::Top,
            align: PlacementAlign::End,
            align_item_with_trigger: false,
            disabled: true,
            ..SelectConfig::default()
        };

        let _node = select(
            &ctx,
            &rcv,
            cfg,
            &open,
            set_open.clone(),
            &value,
            set_value.clone(),
            items,
        );
        app.stabilize().unwrap();

        let ops = all_ops(&sent);
        assert!(has_attr(&ops, "aria-haspopup", "listbox"));
        assert!(has_attr(&ops, "role", "listbox"));
        assert!(has_attr(&ops, "role", "option"));
        assert!(has_attr(&ops, "data-prefer-side", "top"));
        assert!(has_attr(&ops, "data-prefer-align", "end"));
        assert!(has_attr(&ops, "aria-disabled", "true"));
        assert!(has_attr(&ops, "data-closed", ""));
        assert!(!has_attr(&ops, "data-scroll-lock", "true"));
        assert!(!has_attr(&ops, "data-align-item", "true"));

        // Selecting a value and opening the popup updates bound reactive attributes.
        set_open.set(true);
        set_value.set(Some("orange".to_owned()));
        app.stabilize().unwrap();
        let updated = all_ops(&sent);
        assert!(has_attr(&updated, "data-open", ""));
        assert!(has_attr(&updated, "aria-selected", "true"));
        assert!(has_attr(&updated, "value", "orange"));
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
        LengthUnit, MessageT, MountSurface, PlacementKind, Platform, PropId, PropValueT,
        SelectorKind, UiOperationT,
    };

    #[derive(Default)]
    struct Node {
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
            nodes.insert(1, Node::default());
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
            harness.tap("Select");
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
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing node {id:?}"));
            let action = self.nodes[&node_id]
                .actions
                .get("CHANGE")
                .cloned()
                .unwrap_or_else(|| panic!("Node {id:?} lacks CHANGE action"));
            let state = self.state_for_node(node_id);
            self.run_request(
                &action,
                node_id,
                "change".to_owned(),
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
                    self.nodes.insert(v.node_id, Node::default());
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

    fn verify_select_explorer_flow<const SERVER: bool>() {
        let mut app = ExplorerHarness::new::<SERVER>();

        assert_eq!(app.text("panel-title"), "Select");
        assert_eq!(
            app.text("panel-description"),
            "Displays a list of options for the user to pick from\u{2014}triggered by a button."
        );
        assert_eq!(app.text("select-size"), "Size: Medium");
        assert_eq!(app.text("select-options"), "Options");

        for (prefix, heading) in [
            ("select-country", "Search and clear"),
            ("select-fruit", "Menu width"),
            ("select-locked", "Disabled"),
            ("select-interface", "Title prefix"),
            ("select-compact", "Menu height"),
            ("var-select-location", "Variable item height"),
            ("var-select-channel", "Variable item height with long text"),
            ("select-language", "Search"),
            ("select-empty", "Empty"),
            ("select-region", "Custom appearance"),
            ("select-values", "Values"),
        ] {
            assert_eq!(app.text(&format!("{prefix}-heading")), heading);
            assert!(
                app.has(&format!("{prefix}-frame")),
                "Missing {prefix}-frame"
            );
        }

        assert_eq!(app.text("select-country-trigger"), "Argentina (AR)");
        assert_eq!(app.text("select-fruit-trigger"), "Please select");
        assert_eq!(app.text("select-locked-trigger"), "Please select");
        assert_eq!(
            app.prop("select-locked-trigger", PropId::ENABLED),
            Some("false")
        );
        assert!(app.try_tap("select-locked-trigger").is_err());
        assert_eq!(app.text("select-interface-trigger"), "UI: GPUI");
        assert_eq!(app.text("select-compact-trigger"), "UI: GPUI");
        assert_eq!(app.text("var-select-location-trigger"), "Ask every time");
        assert_eq!(app.text("var-select-channel-trigger"), "Stable");
        assert_eq!(app.text("select-language-trigger"), "Language");
        assert_eq!(app.text("select-empty-trigger"), "Please select");
        assert_eq!(app.text("select-region-trigger"), "CN");

        // Search grouped country list, choose Japan, and clear selection.
        app.tap("select-country-trigger");
        app.edit("select-country-query", "japan");
        assert!(app.has("select-country-group-J-heading"));
        assert!(app.has("select-country-jp"));
        assert!(!app.has("select-country-ar"));
        app.tap("select-country-jp");
        assert_eq!(app.text("select-country-trigger"), "Japan (JP)");
        assert_eq!(app.text("select-country-summary"), r#"Country: Some("JP")"#);
        app.tap("select-clear-country");
        assert_eq!(app.text("select-country-trigger"), "Please select");
        assert_eq!(app.text("select-country-summary"), "Country: None");

        // Fruit menu width and long title truncation.
        app.tap("select-fruit-trigger");
        app.edit("select-fruit-query", "watermelon");
        app.tap("select-fruit-watermelon");
        assert_eq!(
            app.text("select-fruit-summary"),
            r#"fruit: Some("Watermelon & This is a long long long long long long long long long title")"#
        );

        // Title prefix and menu height selectors update independently.
        app.tap("select-interface-trigger");
        app.tap("select-interface-slint");
        assert_eq!(app.text("select-interface-trigger"), "UI: Slint");
        assert_eq!(app.text("select-interface-summary"), r#"UI: Some("Slint")"#);

        app.tap("select-compact-trigger");
        app.tap("select-compact-cocoa");
        assert_eq!(app.text("select-compact-trigger"), "UI: Cocoa");
        assert_eq!(app.text("select-interface-summary"), r#"UI: Some("Slint")"#);

        // Variable-height selectors update their descriptions and labels.
        app.tap("var-select-location-trigger");
        assert!(app.has("var-select-location-server"));
        app.tap("var-select-location-server");
        assert_eq!(app.text("var-select-location-trigger"), "Home server");

        app.tap("var-select-channel-trigger");
        assert!(app.has("var-select-channel-nightly"));
        app.tap("var-select-channel-nightly");
        assert_eq!(app.text("var-select-channel-trigger"), "Nightly");

        // Language search and empty-list dismissal.
        app.tap("select-language-trigger");
        app.edit("select-language-query", "rust");
        app.tap("select-language-rust");
        assert_eq!(app.text("select-language-trigger"), "Language: Rust");
        assert_eq!(
            app.text("select-language-summary"),
            r#"Language: Some("Rust")"#
        );

        app.tap("select-empty-trigger");
        assert_eq!(app.text("select-empty-empty"), "No Data");
        app.tap("select-dismiss");
        assert!(!app.has("select-empty-menu"));

        // Custom-appearance region + phone + send receipt.
        app.edit("select-phone", "123456");
        app.tap("select-region-trigger");
        app.tap("select-region-jp");
        assert_eq!(app.text("select-region-trigger"), "JP");
        app.tap("select-send");
        assert_eq!(app.text("select-sent"), "JP 123456");

        // Size and Options menus update classes, disabled state, and native presentation.
        app.tap("select-size");
        app.tap("select-size-extra-small");
        assert_eq!(app.text("select-size"), "Size: XSmall");
        assert!(app.has_class("select-country-trigger", "select-size-xs"));

        app.tap("select-size");
        app.tap("select-size-large");
        assert_eq!(app.text("select-size"), "Size: Large");
        assert!(app.has_class("select-country-trigger", "select-size-lg"));

        app.tap("select-options");
        app.tap("select-native-mode");
        assert!(app.has_class("select-country", "native-picker"));
        assert!(app.has_class("select-country", "native-dropdown"));

        app.tap("select-options");
        app.tap("select-disabled");
        assert_eq!(
            app.prop("select-country-trigger", PropId::ENABLED),
            Some("false")
        );
        assert_eq!(
            app.prop("var-select-location-trigger", PropId::ENABLED),
            Some("false")
        );
        assert_eq!(
            app.prop("select-region-trigger", PropId::ENABLED),
            Some("true")
        );
    }

    #[test]
    fn select_explorer_local_and_server_flows() {
        verify_select_explorer_flow::<false>();
        verify_select_explorer_flow::<true>();
    }
}
