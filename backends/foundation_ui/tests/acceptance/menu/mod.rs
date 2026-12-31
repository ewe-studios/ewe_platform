//! Verify `Menu`, `MenuCommand`, `MenuEntry`, `NativeMenu`, and `AppMenuBar` behavior without a platform host.

use foundation_ui::components::{
    menus::{
        AppMenuBar, Menu, MenuCheckSide, MenuCommand, MenuDetailLayout, MenuEntry, MenuIcons,
        MenuPopupPlacement, NativeMenu,
    },
    Button,
};
use foundation_ui_traits::{Html, HtmlTag, Part};

fn attr<'a>(node: &'a Html, name: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(key, _)| key.name() == Some(name))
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
fn menu_items_icons_shortcuts_checkmarks_separators_disabled_and_destructive_render() {
    let icons = MenuIcons::from_root("/explorer-media");
    assert_eq!(icons.check.as_ref(), "/explorer-media/check.svg");
    assert_eq!(
        icons.external_link.as_ref(),
        "/explorer-media/external-link.svg"
    );
    assert_eq!(
        icons.submenu_arrow.as_ref(),
        "/explorer-media/chevron-right.svg"
    );

    let default_icons = MenuIcons::default();
    assert_eq!(default_icons.check.as_ref(), "/explorer-media/check.svg");

    let entries = vec![
        MenuEntry::Label {
            id: "menu-section-title".into(),
            text: "Document commands".into(),
        },
        MenuEntry::checkbox("item-wrap", "Word Wrap", "host:wrap", "wrap", true).into(),
        MenuEntry::radio("item-compact", "Compact", "host:view", "compact", false),
        MenuEntry::Command(
            MenuCommand::new("item-search", "Search", "host:search", "search")
                .with_icon("/explorer-media/button-search.svg", 16)
                .with_shortcut("primary-f")
                .with_shortcut_hint("Cmd+F")
                .with_display_label("Search all")
                .with_detail("Filter items", MenuDetailLayout::Inline)
                .with_action_state(),
        ),
        MenuEntry::Command(
            MenuCommand::new("item-docs", "Docs", "host:docs", "docs")
                .with_link(true)
                .with_external_indicator(true),
        ),
        MenuEntry::Separator,
        MenuEntry::Command(
            MenuCommand::new("item-delete", "Delete", "host:delete", "delete")
                .with_destructive(true)
                .with_detail("Remove forever", MenuDetailLayout::Subtitle),
        ),
        MenuEntry::Command(
            MenuCommand::new("item-locked", "Locked", "host:locked", "locked")
                .with_enabled(false)
                .with_icon("/explorer-media/lock.svg", 14),
        ),
    ];

    // Check left-side check mark rendering, icons, shortcuts, and ink classes.
    let left_popup = Menu::popup("popup-left", entries.clone())
        .with_rich_items(true)
        .with_check_side(MenuCheckSide::Left)
        .with_icons(icons.clone())
        .with_separator_prefix("sep-left")
        .with_popup_anchor("trigger-left")
        .with_popup_placement(MenuPopupPlacement::Dropdown)
        .with_scrollable("scroll-left")
        .render_popup();

    assert_eq!(attr(&left_popup, "id"), Some("popup-left"));
    assert!(has_class(&left_popup, "menu-entries"));
    assert!(has_class(&left_popup, "popup-anchor-trigger-left"));
    assert!(has_class(&left_popup, "popup-dropdown"));
    assert!(has_class(&left_popup, "popup-top-right"));
    assert!(has_class(&left_popup, "popup-gap-4"));
    assert!(find_by_id(&left_popup, "scroll-left").is_some());
    assert!(find_by_id(&left_popup, "scroll-left-entries").is_some());

    let caption = find_by_id(&left_popup, "menu-section-title").expect("Section label exists");
    assert!(has_class(caption, "kit-menu-caption"));
    assert_eq!(
        text_by_id(&left_popup, "menu-section-title-label"),
        "Document commands"
    );

    let wrap = find_by_id(&left_popup, "item-wrap").expect("Checkbox item exists");
    assert!(has_class(wrap, "menu-checkbox"));
    let wrap_check = find_by_id(&left_popup, "item-wrap-check").expect("Left check icon exists");
    assert_eq!(
        attr(wrap_check, "source"),
        Some("/explorer-media/check.svg")
    );
    assert_eq!(attr(wrap_check, "width"), Some("14"));

    let compact = find_by_id(&left_popup, "item-compact").expect("Radio item exists");
    assert!(has_class(compact, "menu-radio"));
    assert!(find_by_id(&left_popup, "item-compact-check").is_none());

    let search = find_by_id(&left_popup, "item-search").expect("Search item exists");
    assert!(has_class(search, "menu-shortcut-primary-f"));
    assert_eq!(search.parts, [Part::state_marker(0)]);
    let search_icon = find_by_id(&left_popup, "item-search-icon").expect("Search icon exists");
    assert_eq!(attr(search_icon, "width"), Some("16"));
    assert_eq!(text_by_id(&left_popup, "item-search-label"), "Search all");
    assert_eq!(
        text_by_id(&left_popup, "item-search-detail"),
        "Filter items"
    );
    assert_eq!(text_by_id(&left_popup, "item-search-shortcut"), "Cmd+F");

    let docs = find_by_id(&left_popup, "item-docs").expect("Link item exists");
    assert!(has_class(docs, "external-link"));
    assert!(find_by_id(&left_popup, "item-docs-external").is_some());

    let sep = find_by_id(&left_popup, "sep-left-0").expect("Custom separator exists");
    assert!(has_class(sep, "kit-menu-rule"));

    let delete = find_by_id(&left_popup, "item-delete").expect("Destructive item exists");
    assert!(has_class(delete, "kit-menu-tall"));
    assert!(has_class(
        find_by_id(&left_popup, "item-delete-label").unwrap(),
        "kit-menu-danger"
    ));

    let locked = find_by_id(&left_popup, "item-locked").expect("Disabled item exists");
    assert_eq!(attr(locked, "enabled"), Some("false"));
    assert_eq!(attr(locked, "ewe:on:tap"), None);
    assert!(has_class(
        find_by_id(&left_popup, "item-locked-label").unwrap(),
        "kit-menu-muted"
    ));

    // Check right-side and hidden check mark modes.
    let right_popup = Menu::popup("popup-right", entries.clone())
        .with_rich_items(true)
        .with_check_side(MenuCheckSide::Right)
        .with_icons(icons.clone())
        .render_popup();
    assert!(find_by_id(&right_popup, "item-wrap-check").is_some());

    let none_popup = Menu::popup("popup-none", entries)
        .with_rich_items(true)
        .with_check_side(MenuCheckSide::None)
        .with_icons(icons)
        .render_popup();
    assert!(find_by_id(&none_popup, "item-wrap-check").is_none());
}

#[test]
fn menu_submenus_trigger_states_placements_and_open_close_render() {
    let deep_child = Menu::new(
        "deep-menu",
        "Deeper",
        Button::new("deep-trigger", "Deeper", "host:deep"),
        vec![MenuEntry::Command(MenuCommand::new(
            "deep-leaf",
            "Leaf",
            "host:leaf",
            "leaf",
        ))],
    )
    .with_popup_id("deep-popup")
    .with_popup_anchor("deep-trigger")
    .with_popup_placement(MenuPopupPlacement::Branch);

    let parent_sub = Menu::new(
        "sub-menu",
        "More",
        Button::new("sub-trigger", "More", "host:sub"),
        vec![MenuEntry::Submenu(deep_child, true)],
    )
    .with_popup_id("sub-popup")
    .with_popup_anchor("sub-trigger")
    .with_popup_placement(MenuPopupPlacement::Branch);

    let custom_face = Html::view_element("Text", vec![("id".into(), "root-face".into())], false);
    let root = Menu::new(
        "root-menu",
        "Actions",
        Button::new("root-trigger", "Actions", "host:toggle"),
        vec![
            MenuEntry::Command(
                MenuCommand::new("root-item", "Run", "host:run", "run")
                    .with_submenu_indicator(true),
            ),
            MenuEntry::Separator,
            MenuEntry::Submenu(parent_sub, true),
        ],
    )
    .with_trigger_content(custom_face)
    .with_trigger_selected(true)
    .with_container_classes("custom-menu-shell")
    .with_container_spacing("2")
    .with_popup_id("root-popup")
    .with_popup_anchor("root-trigger")
    .with_popup_placement(MenuPopupPlacement::Context)
    .with_popup_classes("kit-menu-context-panel")
    .with_popup_spacing("0");

    assert!(root.is_enabled());
    assert!(root.is_available());
    assert_eq!(root.name(), "root-menu");
    assert_eq!(root.entries().len(), 3);

    // Closed menu hides the popup unless wrapped in NativeMenu.
    let closed_tree = root.render(false);
    assert_eq!(closed_tree.tag, Some(HtmlTag::from_name("Stack")));
    assert!(has_class(&closed_tree, "custom-menu-shell"));
    assert_eq!(attr(&closed_tree, "spacing"), Some("2"));
    assert!(find_by_id(&closed_tree, "root-face").is_some());
    assert!(find_by_id(&closed_tree, "root-popup").is_none());

    // Open menu renders nested submenus and branch placement classes.
    let open_tree = root.render(true);
    let root_popup = find_by_id(&open_tree, "root-popup").expect("Root popup renders when open");
    assert!(has_class(root_popup, "menu-context-popup"));
    assert!(has_class(root_popup, "kit-menu-context-panel"));
    assert_eq!(attr(root_popup, "spacing"), Some("0"));
    assert!(find_by_id(&open_tree, "root-menu-separator-0").is_some());

    let sub_popup = find_by_id(&open_tree, "sub-popup").expect("First submenu renders");
    assert!(has_class(sub_popup, "menu-branch"));
    let deep_popup = find_by_id(&open_tree, "deep-popup").expect("Nested submenu renders");
    assert!(has_class(deep_popup, "menu-branch"));
    assert!(find_by_id(deep_popup, "deep-leaf").is_some());

    // Disabled and empty menus report unavailable and omit popups.
    let disabled_tree = root.clone().with_enabled(false).render(true);
    let disabled_trigger = find_by_id(&disabled_tree, "root-trigger").unwrap();
    assert_eq!(attr(disabled_trigger, "enabled"), Some("false"));
    assert!(find_by_id(&disabled_tree, "root-popup").is_none());

    let empty = Menu::new(
        "empty-menu",
        "Empty",
        Button::new("empty-trigger", "Empty", "host:toggle"),
        Vec::new(),
    );
    assert!(!empty.is_available());
    assert!(find_by_id(&empty.render(true), "empty-menu-entries").is_none());

    // NativeMenu retains commands while closed and sets hidden="false" when open.
    let native = NativeMenu::new(root);
    let native_closed = native.render(false);
    let closed_popup = find_by_id(&native_closed, "root-popup").expect("Native keeps popup");
    assert_eq!(attr(closed_popup, "hidden"), Some("true"));
    assert!(find_by_id(closed_popup, "root-item").is_some());
    let native_open = native.render(true);
    let open_popup = find_by_id(&native_open, "root-popup").expect("Native opens popup");
    assert_eq!(attr(open_popup, "hidden"), Some("false"));
}

#[test]
fn menu_keyboard_navigation_and_app_menu_bar_traversal() {
    let file = Menu::new(
        "bar-file",
        "File",
        Button::new("bar-file-trigger", "File", "host:menu"),
        vec![MenuEntry::Command(
            MenuCommand::new("bar-file-open", "Open", "host:open", "open")
                .with_shortcut("primary-o"),
        )],
    );
    let disabled = Menu::new(
        "bar-disabled",
        "Disabled",
        Button::new("bar-disabled-trigger", "Disabled", "host:menu"),
        vec![MenuEntry::Command(MenuCommand::new(
            "bar-disabled-cmd",
            "Noop",
            "host:noop",
            "noop",
        ))],
    )
    .with_enabled(false);
    let edit = Menu::new(
        "bar-edit",
        "Edit",
        Button::new("bar-edit-trigger", "Edit", "host:menu"),
        vec![MenuEntry::Command(MenuCommand::new(
            "bar-edit-copy",
            "Copy",
            "host:copy",
            "copy",
        ))],
    );

    let mut bar = AppMenuBar::new("main-bar", "Application menu", vec![file, disabled, edit]);
    assert_eq!(bar.active(), None);
    assert_eq!(bar.move_right(), None);
    assert_eq!(bar.move_left(), None);

    assert!(bar.open_named("bar-file"));
    assert!(bar.is_menu_open("bar-file"));
    assert_eq!(bar.move_right(), Some(2));
    assert_eq!(bar.active_name(), Some("bar-edit"));
    assert_eq!(bar.move_right(), Some(0));
    assert_eq!(bar.move_left(), Some(2));

    assert!(bar.escape());
    assert_eq!(bar.active(), None);
    assert!(!bar.escape());

    assert!(bar.toggle(0));
    assert!(bar.is_open(0));
    let html = bar.render();
    let open_btn = find_by_id(&html, "bar-file-open").expect("Open bar item renders");
    assert!(has_class(open_btn, "menu-shortcut-primary-o"));
    assert!(!bar.toggle(0));
    assert_eq!(bar.active(), None);

    let mut disabled_bar = bar.with_active(Some(0)).with_enabled(false);
    assert_eq!(disabled_bar.active(), None);
    assert!(!disabled_bar.open(0));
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
            harness.tap("gallery-side-Menu");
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

        fn trigger_shortcut(&mut self, trigger_id: &str, command: &str) {
            let node_id = self
                .find_id(trigger_id)
                .unwrap_or_else(|| panic!("Missing trigger {trigger_id:?}"));
            let action = self.nodes[&node_id]
                .actions
                .get("TAP")
                .cloned()
                .unwrap_or_else(|| panic!("Trigger {trigger_id:?} lacks TAP action"));
            let mut value = self.nodes[&node_id]
                .props
                .get(&PropId::VALUE)
                .cloned()
                .unwrap_or_default();
            value.push(':');
            value.push_str(command);
            let state = self.state_for_node(node_id);
            self.run_request(
                &action,
                node_id,
                "tap".to_owned(),
                RawInput::Text(value),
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

    fn verify_menu_explorer_flow<const SERVER: bool>() {
        let mut app = ExplorerHarness::new::<SERVER>();

        // Verify gallery headings, triggers, context regions, and empty initial report.
        assert_eq!(app.text("panel-title"), "Menu");
        assert_eq!(app.text("panel-description"), "Popup menu and context menu");
        assert_eq!(app.text("menu-popup-heading"), "Popup Menu");
        assert_eq!(app.text("menu-context-heading"), "Context Menu");
        assert_eq!(app.text("menu-scrollable-heading"), "Scrollable");
        assert_eq!(app.text("menu-edit"), "Edit");
        assert_eq!(app.text("menu-destructive"), "Destructive Actions");
        assert_eq!(app.text("menu-long"), "Scrollable Menu (100 items)");
        assert_eq!(app.text("menu-short"), "Scrollable Menu (5 items)");
        assert_eq!(
            app.text("menu-context-1-label"),
            "Right click to open ContextMenu"
        );
        assert_eq!(
            app.text("menu-context-2-label"),
            "Here is another area with context menu."
        );
        assert_eq!(app.text("menu-context-3-label"), "ContextMenu area 1");
        assert_eq!(app.text("menu-result"), "");
        assert!(!app.has("menu-popup"));

        // Open Edit menu and verify icons, details, shortcuts, links, and disabled row.
        app.tap("menu-edit");
        assert!(app.has("menu-popup"));
        assert!(app.has("menu-separator-0-0"));
        assert!(app.has("menu-item-search-icon"));
        assert!(app.has("menu-item-search-medium-icon"));
        assert!(app.has("menu-item-copy-shortcut"));
        assert!(app.has("menu-item-about-external"));
        assert_eq!(
            app.text("menu-item-custom-subtitle-label"),
            "Custom Element"
        );
        assert_eq!(
            app.text("menu-item-custom-subtitle-detail"),
            "This is sub-title"
        );
        assert_eq!(app.text("menu-item-custom-checked-detail"), "checked");
        assert_eq!(app.text("menu-item-custom-info-label"), "Custom");
        assert_eq!(app.text("menu-item-custom-info-detail"), "element");
        assert_eq!(
            app.prop("menu-item-disabled-item", PropId::ENABLED),
            Some("false")
        );
        assert!(app.try_tap("menu-item-disabled-item").is_err());

        // Invoke standard and custom rows and verify popup closes and report updates.
        app.tap("menu-item-handle-click");
        assert!(!app.has("menu-popup"));
        assert_eq!(app.text("menu-result"), "You have clicked Handle Click");

        app.tap("menu-edit");
        app.tap("menu-item-custom-subtitle");
        assert_eq!(
            app.text("menu-result"),
            "You have clicked on custom element"
        );

        app.tap("menu-edit");
        app.tap("menu-item-custom-info");
        assert_eq!(app.text("menu-result"), "You have clicked info: 0");

        // Cycle Check Side through None -> Left -> Right -> None.
        assert!(!app.has("menu-item-check-side-check"));
        app.tap("menu-edit");
        app.tap("menu-item-check-side");
        assert_eq!(
            app.text("menu-result"),
            "You have used check at side: Some(Left)"
        );
        app.tap("menu-edit");
        assert!(app.has("menu-item-check-side-check"));
        assert!(app.has("menu-item-custom-checked-check"));

        app.tap("menu-item-custom-checked");
        assert_eq!(
            app.text("menu-result"),
            "You have used check at side: Some(Right)"
        );
        app.tap("menu-edit");
        assert!(app.has("menu-item-check-side-check"));

        app.tap("menu-item-check-side");
        assert_eq!(app.text("menu-result"), "You have used check at side: None");
        app.tap("menu-edit");
        assert!(!app.has("menu-item-check-side-check"));

        // Traverse nested Edit submenus and test Escape / outside dismissal callbacks.
        app.tap("menu-item-links");
        assert!(app.has("menu-popup-1"));
        assert_eq!(app.text("menu-item-gpui-component-label"), "GPUI Component");
        app.trigger_shortcut("menu-edit", "escape");
        assert!(!app.has("menu-popup-1"));
        assert!(app.has("menu-popup"));

        app.tap("menu-item-other-links");
        app.tap("menu-item-nested");
        assert!(app.has("menu-popup-2"));
        app.tap("menu-item-deeper");
        assert!(app.has("menu-popup-3"));
        assert_eq!(app.text("menu-item-gpui-kit-label"), "GPUI Kit");
        app.trigger_shortcut("menu-edit", "outside");
        assert!(!app.has("menu-popup"));

        // Verify Edit keyboard shortcut callbacks.
        app.trigger_shortcut("menu-edit", "copy");
        assert_eq!(app.text("menu-result"), "You have clicked copy");
        app.trigger_shortcut("menu-edit", "cut");
        assert_eq!(app.text("menu-result"), "You have clicked cut");
        app.trigger_shortcut("menu-edit", "paste");
        assert_eq!(app.text("menu-result"), "You have clicked paste");
        app.trigger_shortcut("menu-edit", "search");
        assert_eq!(app.text("menu-result"), "You have clicked search all");

        // Verify Destructive Actions menu order, danger styling, and disabled item.
        app.tap("menu-destructive");
        assert!(app.has("menu-popup"));
        assert!(app.has_class("menu-item-close-label", "kit-menu-danger"));
        assert!(app.has_class("menu-item-delete-label", "kit-menu-danger"));
        assert!(app.has_class("menu-item-delete-permanently-label", "kit-menu-muted"));
        assert_eq!(
            app.prop("menu-item-delete-permanently", PropId::ENABLED),
            Some("false")
        );
        assert!(app.try_tap("menu-item-delete-permanently").is_err());
        app.tap("menu-item-rename");
        assert!(!app.has("menu-popup"));
        assert_eq!(app.text("menu-result"), "You have clicked Rename");

        // Verify Context Menu regions and four-level nested submenu selection.
        app.tap("menu-context-1");
        assert!(app.has("menu-popup"));
        assert!(!app.has("menu-item-about-external"));
        assert_eq!(
            app.text("menu-item-this-is-a-label-label"),
            "This is a label"
        );
        app.tap("menu-item-settings");
        assert!(app.has("menu-popup-1"));
        app.tap("menu-item-more");
        assert!(app.has("menu-popup-2"));
        app.tap("menu-item-even-more");
        assert!(app.has("menu-popup-3"));
        app.tap("menu-item-deepest");
        assert!(app.has("menu-popup-4"));
        app.tap("menu-item-leaf-2");
        assert!(!app.has("menu-popup"));
        assert_eq!(app.text("menu-result"), "You have clicked info: 2");

        app.tap("menu-context-2");
        assert!(app.has("menu-item-about-external"));
        app.tap("menu-item-item-1");
        assert_eq!(app.text("menu-result"), "You have clicked info: 1");

        // Verify Scrollable Long (100 items) and Short (5 items) menus.
        app.tap("menu-long");
        assert!(app.has("menu-scroll"));
        assert!(app.has("menu-scroll-entries"));
        assert_eq!(
            app.text("menu-item-total-100-items-label"),
            "Total 100 items"
        );
        app.tap("menu-item-more-99");
        assert!(app.has("menu-popup-1"));
        app.tap("menu-item-99-duplicate");
        assert_eq!(app.text("menu-result"), "You have clicked info: 99");

        app.tap("menu-short");
        assert!(!app.has("menu-scroll"));
        assert_eq!(
            app.text("menu-item-total-100-items-label"),
            "Total 100 items"
        );
        app.tap("menu-item-3");
        assert_eq!(app.text("menu-result"), "You have clicked info: 3");
        let _ = app.node("menu-popup-frame").kind;
    }

    #[test]
    fn menu_explorer_local_and_server_flows_succeed() {
        verify_menu_explorer_flow::<false>();
        verify_menu_explorer_flow::<true>();
    }
}
