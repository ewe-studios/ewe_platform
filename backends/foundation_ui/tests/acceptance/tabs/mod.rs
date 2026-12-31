//! Verify `Tabs`, `TabBar`, `Tab`, `NavigationTab`, `TabState`, and Explorer behavior without a host.

use foundation_ui::{
    components::{
        navigation::{NavigationTab, Shell, Tabs},
        visuals::{Badge, BadgeColor, BadgeContent, BadgeSize},
        Button, SegmentedControl, Tab, TabBar,
    },
    shared::tabs::{
        TabSize, TabState, TabStyle, EDITABLE_TAB_CLASS, RESPONSIVE_TABS_CLASS, TAB_SCROLL_CLASS,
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
fn tab_styles_sizes_max_width_equal_width_and_disabled_render() {
    assert_eq!(TabSize::default(), TabSize::Medium);

    let styles = [
        (TabStyle::Standard, "tab-standard"),
        (TabStyle::Underline, "tab-underline"),
        (TabStyle::Pill, "tab-pill"),
        (TabStyle::Outline, "tab-outline"),
        (TabStyle::Segmented, "tab-segmented"),
        (TabStyle::Folder, "tab-folder"),
    ];
    let sizes = [
        (TabSize::XSmall, Some("tab-xsmall")),
        (TabSize::Small, Some("tab-small")),
        (TabSize::Medium, None),
        (TabSize::Large, Some("tab-large")),
    ];

    for (style, style_class) in styles {
        assert_eq!(style.class(), style_class);
        assert_eq!(TabStyle::from_classes(style_class), Some(style));

        for (size, size_class) in sizes {
            let tab = Tab::new("tab-item", "Overview", "host:select_tab")
                .with_style(style)
                .with_size(size)
                .with_max_width(120)
                .with_equal_width()
                .with_editing()
                .with_action_state();

            let selected = tab.render("overview", true);
            assert_eq!(selected.tag, Some(HtmlTag::from_name("Button")));
            assert_eq!(attr(&selected, "id"), Some("tab-item"));
            assert_eq!(attr(&selected, "a11y_label"), Some("Overview"));
            assert_eq!(attr(&selected, "checked"), Some("true"));
            assert_eq!(attr(&selected, "value"), Some("overview"));
            assert_eq!(attr(&selected, "ewe:on:tap"), Some("host:select_tab"));
            assert_eq!(selected.parts, [Part::state_marker(0)]);
            assert!(has_class(&selected, style_class));
            assert!(has_class(&selected, "tab-limit-120"));
            assert!(has_class(&selected, "tab-fill"));
            assert!(has_class(&selected, EDITABLE_TAB_CLASS));
            if let Some(expected_size) = size_class {
                assert!(has_class(&selected, expected_size));
            } else {
                assert!(!has_class(&selected, "tab-xsmall"));
                assert!(!has_class(&selected, "tab-small"));
                assert!(!has_class(&selected, "tab-large"));
            }

            let disabled = tab.render_enabled("overview", false, false);
            assert_eq!(attr(&disabled, "checked"), Some("false"));
            assert_eq!(attr(&disabled, "enabled"), Some("false"));
            assert_eq!(attr(&disabled, "ewe:on:tap"), None);
            assert!(disabled.parts.is_empty());
        }
    }
    assert_eq!(TabStyle::from_classes("tabs-strip"), None);
}

#[test]
fn tab_icons_badges_closable_content_and_strip_slots() {
    let icon = Button::icon_asset(
        "tab-inbox-icon",
        "/explorer-media/inbox.svg",
        14,
        "icon-tint",
    );
    let badged_face = Badge::new("tab-inbox-badge", "Unread count")
        .with_size(BadgeSize::Small)
        .with_color(BadgeColor::Red)
        .render(
            icon,
            BadgeContent::Count {
                value: 3,
                maximum: 99,
            },
        );
    let icon_badge_tab = Tab::new("tab-inbox", "Inbox", "host:select_tab")
        .with_style(TabStyle::Pill)
        .with_content(badged_face)
        .render("inbox", true);

    assert_eq!(icon_badge_tab.tag, Some(HtmlTag::from_name("Stack")));
    assert!(has_class(&icon_badge_tab, "button-with-content"));
    let trigger = find_by_id(&icon_badge_tab, "tab-inbox").expect("Icon badge trigger exists");
    assert!(has_class(trigger, "tab-pill"));
    assert!(has_class(trigger, "button-with-content-trigger"));
    assert_eq!(attr(trigger, "checked"), Some("true"));
    assert!(find_by_id(&icon_badge_tab, "tab-inbox-icon").is_some());
    let badge = find_by_id(&icon_badge_tab, "tab-inbox-badge").expect("Badge node exists");
    assert!(has_class(badge, "badge-count"));
    assert!(has_class(badge, "badge-small"));
    assert!(has_class(badge, "badge-red"));
    assert_eq!(text_by_id(&icon_badge_tab, "tab-inbox-badge"), "3");

    let dot_badge = Badge::new("tab-alerts-dot", "New alerts")
        .with_color(BadgeColor::Blue)
        .render(Html::text("Alerts"), BadgeContent::Dot);
    let dot_tab = Tab::new("tab-alerts", "Alerts", "host:select_tab")
        .with_style(TabStyle::Outline)
        .with_content(dot_badge)
        .render("alerts", false);
    let dot = find_by_id(&dot_tab, "tab-alerts-dot").expect("Dot badge exists");
    assert!(has_class(dot, "badge-dot"));
    assert!(has_class(dot, "badge-blue"));

    let leading_icon = Button::icon_asset(
        "tab-doc-icon",
        "/explorer-media/book-open.svg",
        14,
        "icon-tint",
    );
    let closable = Tab::new("tab-doc", "Document", "host:select_tab")
        .with_style(TabStyle::Folder)
        .with_editing()
        .with_closable_content("tab-doc-close", Some(leading_icon))
        .render("doc", true);
    assert!(find_by_id(&closable, "tab-doc-icon").is_some());
    assert_eq!(text_by_id(&closable, "tab-doc-close"), "×");

    let bar = TabBar::new("main-tab-bar")
        .with_utility_classes(TAB_SCROLL_CLASS)
        .with_spacing("12")
        .render(vec![icon_badge_tab, dot_tab, closable]);
    assert_eq!(bar.tag, Some(HtmlTag::from_name("SegmentedControl")));
    assert_eq!(attr(&bar, "id"), Some("main-tab-bar"));
    assert_eq!(attr(&bar, "axis"), Some("horizontal"));
    assert_eq!(attr(&bar, "spacing"), Some("12"));
    assert!(has_class(&bar, "tabs-strip"));
    assert!(has_class(&bar, TAB_SCROLL_CLASS));
    assert_eq!(bar.children.len(), 3);

    // Check SegmentedControl alias equivalence and prefix/suffix slot composition.
    let prefix = Button::icon_asset(
        "tabs-prefix-prev",
        "/explorer-media/arrow-left.svg",
        14,
        "icon-tint",
    );
    let suffix = Button::icon_asset(
        "tabs-suffix-add",
        "/explorer-media/plus.svg",
        14,
        "icon-tint",
    );
    let plain_bar = SegmentedControl::new("plain-bar").render(Vec::new());
    assert_eq!(attr(&plain_bar, "class"), Some("tabs-strip"));
    assert_eq!(attr(&plain_bar, "spacing"), Some("0"));

    let mut composite = Html::view_element(
        "Stack",
        vec![
            ("id".into(), "tabs-with-slots".into()),
            ("axis".into(), "horizontal".into()),
        ],
        false,
    );
    composite.children.extend([prefix, bar, suffix]);
    assert!(find_by_id(&composite, "tabs-prefix-prev").is_some());
    assert!(find_by_id(&composite, "main-tab-bar").is_some());
    assert!(find_by_id(&composite, "tabs-suffix-add").is_some());
}

#[test]
fn tabs_navigation_overflow_menu_shell_and_state_transitions() {
    let mut tab_state = TabState::new("account");
    assert!(!tab_state.select(&["account", "mail"], "account"));
    assert!(!tab_state.select(&["account", "mail"], "missing"));
    assert!(tab_state.select(&["account", "mail"], "mail"));
    assert_eq!(tab_state.selected(), "mail");

    let (visible_keys, overflow_keys) = TabState::layout(&["account", "mail", "settings"], 2);
    assert_eq!(visible_keys, ["account", "mail"]);
    assert_eq!(overflow_keys, ["settings"]);

    let choices = [
        NavigationTab::new(
            "account",
            Tab::new("nav-account", "Account", "server:tab")
                .with_style(TabStyle::Underline)
                .with_action_state(),
        ),
        NavigationTab::new(
            "profile",
            Tab::new("nav-profile", "Profile", "server:tab").with_style(TabStyle::Underline),
        )
        .with_enabled(false),
        NavigationTab::new(
            "mail",
            Tab::new("nav-mail", "Mail", "server:tab")
                .with_style(TabStyle::Underline)
                .with_action_state(),
        ),
    ];

    let mut tabs = Tabs::new("nav-tabs", "account");
    assert_eq!(tabs.selected(), "account");
    assert!(!tabs.select(&choices, "account"));
    assert!(!tabs.select(&choices, "profile"));
    assert!(!tabs.select(&choices, "unknown"));
    assert!(tabs.select(&choices, "mail"));
    assert_eq!(tabs.selected(), "mail");

    let more = Button::new("nav-more", "More", "server:more")
        .with_value("more")
        .with_action_state();

    // Closed overflow omits the overflow container while keeping the trigger.
    let closed = tabs.render(&choices, 2, Some((&more, false)));
    assert_eq!(attr(&closed, "id"), Some("nav-tabs"));
    assert_eq!(attr(&closed, "class"), Some("tabs"));
    assert!(find_by_id(&closed, "nav-account").is_some());
    assert!(find_by_id(&closed, "nav-profile").is_some());
    assert!(find_by_id(&closed, "nav-more").is_some());
    assert!(find_by_id(&closed, "nav-mail").is_none());

    // Open overflow mounts remaining choices.
    let open = tabs.render(&choices, 2, Some((&more, true)));
    let overflow_mail = find_by_id(&open, "nav-mail").expect("Open overflow mounts Mail");
    assert_eq!(attr(overflow_mail, "checked"), Some("true"));

    // Responsive strip marks responsive classes and keeps overflow choices mounted.
    let responsive = tabs.render_responsive(&choices, 1, (&more, false));
    assert!(has_class(&responsive, RESPONSIVE_TABS_CLASS));
    let responsive_more = find_by_id(&responsive, "nav-more").expect("Responsive More exists");
    assert!(has_class(responsive_more, "tabs-responsive-more"));
    assert!(find_by_id(&responsive, "nav-mail").is_some());

    // Menu overflow mounts a Popover menu containing every choice with matching selection keys.
    let with_menu = tabs.render_with_menu(&choices, 1, (&more, true), "nav-menu-");
    let menu = find_by_id(&with_menu, "nav-tabs-menu").expect("Overflow menu mounts");
    assert!(has_class(menu, "menu-entries"));
    let menu_profile = find_by_id(menu, "nav-menu-profile").expect("Disabled menu entry exists");
    assert_eq!(attr(menu_profile, "enabled"), Some("false"));
    assert_eq!(attr(menu_profile, "ewe:on:tap"), None);
    let menu_mail = find_by_id(menu, "nav-menu-mail").expect("Selected menu entry exists");
    assert!(has_class(menu_mail, "menu-item"));
    assert_eq!(attr(menu_mail, "checked"), Some("true"));
    assert_eq!(attr(menu_mail, "value"), Some("mail"));
    assert_eq!(menu_mail.parts, [Part::state_marker(0)]);

    // Shell renders only the panel matching the active tab key.
    let panels = [
        (
            "account",
            Html::view_element("Text", vec![("id".into(), "panel-account".into())], false),
        ),
        (
            "mail",
            Html::view_element("Text", vec![("id".into(), "panel-mail".into())], false),
        ),
    ];
    let shell_mail = Shell::new("workspace-shell").render(&tabs, &choices, &panels);
    assert!(find_by_id(&shell_mail, "panel-mail").is_some());
    assert!(find_by_id(&shell_mail, "panel-account").is_none());

    assert!(tabs.select(&choices, "account"));
    let shell_account = Shell::new("workspace-shell").render(&tabs, &choices, &panels);
    assert!(find_by_id(&shell_account, "panel-account").is_some());
    assert!(find_by_id(&shell_account, "panel-mail").is_none());
}

#[cfg(feature = "web")]
mod web_tabs {
    use std::{cell::RefCell, rc::Rc};

    use foundation_ui::web::{
        tabs, tabs::BEHAVIOURS, toggle_group::Orientation, TabDef, TabsConfig,
    };
    use foundation_ui_traits::Html;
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
    fn web_tabs_aria_keyboard_policy_and_selection_transitions() {
        assert_eq!(BEHAVIOURS.len(), 3);

        let (app, sent) = App::mock();
        let (ctx, rcv) = app.context();
        let (selected, set_selected) = ctx.signal(Some("first".to_owned()));

        let defs = vec![
            TabDef {
                value: "first".to_owned(),
                label: Html::text("First"),
                panel: Html::text("First body"),
                disabled: false,
            },
            TabDef {
                value: "second".to_owned(),
                label: Html::text("Second"),
                panel: Html::text("Second body"),
                disabled: true,
            },
            TabDef {
                value: "third".to_owned(),
                label: Html::text("Third"),
                panel: Html::text("Third body"),
                disabled: false,
            },
        ];

        let root = tabs(
            &ctx,
            &rcv,
            TabsConfig {
                orientation: Orientation::Horizontal,
                activate_on_focus: true,
                loop_focus: false,
                class: Some("custom-tabs".into()),
            },
            &selected,
            set_selected.clone(),
            defs.clone(),
        );
        assert_eq!(root.tag.as_ref().and_then(|t| t.name()), Some("div"));
        app.stabilize().unwrap();

        let ops = all_ops(&sent);
        assert!(has_attr(&ops, "role", "tablist"));
        assert!(has_attr(&ops, "role", "tab"));
        assert!(has_attr(&ops, "role", "tabpanel"));
        assert!(has_attr(&ops, "aria-controls", "tabpanel-first"));
        assert!(has_attr(&ops, "aria-labelledby", "tab-first"));
        assert!(has_attr(&ops, "data-orientation", "horizontal"));
        assert!(has_attr(&ops, "data-composite-select", "true"));
        assert!(has_attr(&ops, "data-loop", "false"));
        assert!(has_attr(&ops, "data-disabled", ""));
        assert!(has_attr(&ops, "aria-selected", "true"));
        assert!(has_attr(&ops, "aria-selected", "false"));

        // Verify selection transitions update aria-selected and panel visibility.
        set_selected.set(Some("third".to_owned()));
        app.stabilize().unwrap();
        let after = all_ops(&sent);
        assert!(has_attr(&after, "data-open", ""));
        assert!(has_attr(&after, "data-closed", ""));

        // Verify vertical orientation emits vertical orientation attributes.
        let (v_selected, set_v_selected) = ctx.signal(Some("first".to_owned()));
        let _vertical = tabs(
            &ctx,
            &rcv,
            TabsConfig {
                orientation: Orientation::Vertical,
                activate_on_focus: false,
                loop_focus: true,
                class: None,
            },
            &v_selected,
            set_v_selected,
            defs,
        );
        app.stabilize().unwrap();
        let vertical_ops = all_ops(&sent);
        assert!(has_attr(&vertical_ops, "data-orientation", "vertical"));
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

        fn tap_with_input(&mut self, id: &str, value: &str) {
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing node {id:?}"));
            let action = self.nodes[&node_id]
                .actions
                .get("TAP")
                .cloned()
                .unwrap_or_else(|| panic!("Node {id:?} lacks TAP action"));
            let state = self.state_for_node(node_id);
            self.run_request(
                &action,
                node_id,
                "tap".to_owned(),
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

    fn verify_tabs_explorer_flow<const SERVER: bool>() {
        let mut app = ExplorerHarness::new::<SERVER>();

        // Verify catalog preview initial state and tab toggle.
        assert_eq!(app.text("gallery-tabs-selected"), "Overview is selected");
        assert_eq!(
            app.prop("gallery-tabs-overview", PropId::CHECKED),
            Some("true")
        );
        assert_eq!(
            app.prop("gallery-tabs-details", PropId::CHECKED),
            Some("false")
        );
        app.tap("gallery-tabs-details");
        assert_eq!(app.text("gallery-tabs-selected"), "Details is selected");
        app.tap("gallery-tabs-overview");
        assert_eq!(app.text("gallery-tabs-selected"), "Overview is selected");

        // Open the Tabs detail panel and verify header copy, toolbar, and all 8 sections.
        app.tap("Tabs");
        assert_eq!(app.text("panel-title"), "Tabs");
        assert_eq!(
            app.text("panel-description"),
            "Keep the selected section close at hand."
        );
        assert_eq!(app.text("tabs-size"), "Size: Medium");
        assert_eq!(app.text("tabs-max-width"), "Max width: Unlimited");
        assert_eq!(app.text("tabs-options"), "Options");
        assert_eq!(app.text("tabs-selected"), "Overview is selected");
        assert_eq!(app.text("tabs-selection-count"), "Tab changes: 2");

        for (title_id, expected_title, frame_id) in [
            ("tabs-standard-title", "Tabs", "tabs-standard-frame"),
            (
                "tabs-underline-title",
                "Underline Tabs",
                "tabs-underline-frame",
            ),
            ("tabs-pill-title", "Pill Tabs", "tabs-pill-frame"),
            ("tabs-outline-title", "Outline Tabs", "tabs-outline-frame"),
            (
                "tabs-segmented-title",
                "Segmented Tabs",
                "tabs-segmented-frame",
            ),
            ("tabs-folder-title", "Folder Tabs", "tabs-folder-frame"),
            ("tabs-dynamic-title", "Dynamic Tabs", "tabs-dynamic-frame"),
            ("tabs-fill-title", "Filling Space", "tabs-fill-frame"),
        ] {
            assert_eq!(app.text(title_id), expected_title);
            assert!(app.has(frame_id), "Missing frame {frame_id}");
        }

        // Verify prefix/suffix slots, segmented icons, closable markers, and disabled tabs.
        for id in [
            "tabs-standard-previous",
            "tabs-standard-next",
            "tabs-standard-inbox",
            "tabs-standard-ellipsis",
            "tabs-segmented-bot-glyph",
            "tabs-segmented-calendar-glyph",
            "tabs-segmented-map-glyph",
            "tabs-folder-add",
            "tabs-folder-close-account",
            "tabs-dynamic-book-0",
            "tabs-dynamic-close-0",
            "tabs-strip-sample",
        ] {
            assert!(app.has(id), "Missing Tabs node {id}");
        }
        assert_eq!(
            app.node("tabs-standard-strip").kind,
            NodeKind::SEGMENTED_CONTROL
        );
        assert_eq!(app.node("tabs-standard-account").kind, NodeKind::BUTTON);
        for disabled_id in [
            "tabs-standard-profile",
            "tabs-pill-profile",
            "tabs-outline-profile",
            "tabs-profile",
        ] {
            assert_eq!(
                app.prop(disabled_id, PropId::ENABLED),
                Some("false"),
                "{disabled_id} must be disabled"
            );
            assert!(
                app.try_tap(disabled_id).is_err(),
                "{disabled_id} must reject tap"
            );
        }

        // Verify shared index synchronization across static rows while dynamic stays independent.
        app.tap("tabs-dynamic-2");
        assert_eq!(app.prop("tabs-dynamic-2", PropId::CHECKED), Some("true"));
        app.tap("tabs-underline-documents");
        for selected_id in [
            "tabs-standard-documents",
            "tabs-underline-documents",
            "tabs-pill-documents",
            "tabs-outline-documents",
            "tabs-segmented-map",
            "tabs-folder-documents",
            "tabs-dynamic-2",
        ] {
            assert_eq!(
                app.prop(selected_id, PropId::CHECKED),
                Some("true"),
                "{selected_id} should be selected"
            );
        }
        assert_eq!(app.prop("tabs-fill-about", PropId::CHECKED), Some("false"));
        assert_eq!(
            app.prop("tabs-fill-profile", PropId::CHECKED),
            Some("false")
        );

        app.tap("tabs-fill-profile");
        assert_eq!(app.prop("tabs-fill-profile", PropId::CHECKED), Some("true"));
        assert_eq!(
            app.prop("tabs-underline-profile", PropId::CHECKED),
            Some("true")
        );

        // Verify size and max-width menus update rendered classes while keeping selection.
        app.tap("tabs-size");
        app.tap("tabs-size-xsmall");
        assert_eq!(app.text("tabs-size"), "Size: XSmall");
        assert!(app.has_class("tabs-underline-account", "tab-xsmall"));

        app.tap("tabs-size");
        app.tap("tabs-size-large");
        assert_eq!(app.text("tabs-size"), "Size: Large");
        assert!(app.has_class("tabs-underline-account", "tab-large"));

        app.tap("tabs-size");
        app.tap("tabs-size-medium");
        assert_eq!(app.text("tabs-size"), "Size: Medium");

        app.tap("tabs-max-width");
        app.tap("tabs-width-90");
        assert_eq!(app.text("tabs-max-width"), "Max width: 90px");
        assert!(app.has_class("tabs-pill-documents", "tab-limit-90"));
        app.tap("tabs-max-width");
        app.tap("tabs-width-unlimited");
        assert_eq!(app.text("tabs-max-width"), "Max width: Unlimited");

        // Verify Options -> Show More adds overflow menus only on static rows.
        assert!(!app.has("tabs-standard-more"));
        app.tap("tabs-options");
        app.tap("tabs-show-more");
        for row in [
            "standard",
            "underline",
            "pill",
            "outline",
            "segmented",
            "folder",
        ] {
            assert!(app.has(&format!("tabs-{row}-more")), "Missing {row} More");
        }
        assert!(!app.has("tabs-dynamic-more"));
        assert!(!app.has("tabs-fill-more"));

        app.tap("tabs-standard-more");
        assert!(app.has("tabs-standard-strip-menu"));
        assert_eq!(
            app.prop("tabs-standard-menu-profile", PropId::ENABLED),
            Some("false")
        );
        app.tap("tabs-standard-menu-license");
        assert_eq!(
            app.prop("tabs-standard-license", PropId::CHECKED),
            Some("true")
        );

        // Verify Dynamic Tabs add, context close, and Reset.
        app.tap("tabs-dynamic-add");
        assert!(app.has("tabs-dynamic-3"));
        assert_eq!(app.prop("tabs-dynamic-3", PropId::CHECKED), Some("true"));

        app.tap_with_input("tabs-dynamic-0", "context:0");
        assert!(app.has("tabs-dynamic-commands"));
        app.tap("tabs-dynamic-close");
        assert!(!app.has("tabs-dynamic-0"));

        app.tap("tabs-details");
        assert_eq!(app.text("tabs-selected"), "Details is selected");
        assert_eq!(app.text("tabs-selection-count"), "Tab changes: 3");

        app.tap("tabs-reset");
        assert!(app.has("tabs-dynamic-0"));
        assert!(!app.has("tabs-dynamic-3"));
        assert_eq!(app.text("tabs-selected"), "Overview is selected");
        assert_eq!(app.text("tabs-selection-count"), "Tab changes: 0");
    }

    #[test]
    fn tabs_explorer_local_and_server_flows() {
        verify_tabs_explorer_flow::<false>();
        verify_tabs_explorer_flow::<true>();
    }
}
