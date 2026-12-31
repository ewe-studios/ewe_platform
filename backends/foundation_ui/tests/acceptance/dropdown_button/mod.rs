//! Verify `DropdownButton`, `Menu`, `NativeMenu`, and `AppMenuBar` behavior without a platform host.

use foundation_ui::components::{
    menus::{
        AppMenuBar, DropdownButton, InBuiltDropdown, Menu, MenuCheckSide, MenuCommand,
        MenuDetailLayout, MenuEntry, MenuIcons, MenuPopupPlacement, NativeDropdown, NativeMenu,
    },
    pickers::{DropdownMode, PickerPresentation},
    Button,
};
use foundation_ui_traits::Html;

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

fn sample_menu(name: &str, trigger_id: &str, popup_id: &str) -> Menu {
    let trigger = Button::new(trigger_id.to_owned(), "More options", "host:menu")
        .with_utility_classes("button-demo joined-right split-trigger");
    Menu::new(
        name.to_owned(),
        "More options",
        trigger,
        vec![
            MenuEntry::Command(
                MenuCommand::new("item-csv", "Export CSV", "host:export", "csv")
                    .with_utility_classes("accordion-option"),
            ),
            MenuEntry::Command(
                MenuCommand::new("item-pdf", "Download PDF", "host:export", "pdf")
                    .with_utility_classes("accordion-option"),
            ),
        ],
    )
    .with_container_classes("split-menu")
    .with_container_spacing("0")
    .with_popup_id(popup_id.to_owned())
    .with_popup_anchor(trigger_id.to_owned())
    .with_popup_placement(MenuPopupPlacement::Dropdown)
    .with_popup_classes("button-demo-menu")
    .with_popup_spacing("0")
}

#[test]
fn dropdown_button_trigger_styles_presentation_modes_tooltip_and_disabled_state() {
    let primary = Button::new("export-primary", "Export", "host:export")
        .with_utility_classes("button-demo button-demo-primary joined-left");
    let menu = sample_menu("export-wrap", "export-arrow", "export-menu");

    // Verify built-in and native presentation constructors and mode aliases.
    let built_in: InBuiltDropdown =
        DropdownButton::in_built("export-built-in", primary.clone(), menu.clone())
            .with_joined(true)
            .with_utility_classes("button-demo-joined");
    assert_eq!(built_in.presentation(), PickerPresentation::BuiltIn);
    let built_in_tree = built_in.render(false);
    assert_eq!(attr(&built_in_tree, "id"), Some("export-built-in"));
    assert_eq!(attr(&built_in_tree, "axis"), Some("horizontal"));
    assert_eq!(attr(&built_in_tree, "spacing"), Some("0"));
    assert_eq!(attr(&built_in_tree, "align"), Some("center"));
    assert!(has_class(&built_in_tree, "dropdown-button"));
    assert!(has_class(&built_in_tree, "button-demo-joined"));
    assert!(!has_class(&built_in_tree, "native-dropdown"));
    assert!(find_by_id(&built_in_tree, "export-menu").is_none());

    let native: NativeDropdown =
        DropdownButton::native("export-native", primary.clone(), menu.clone())
            .with_mode(DropdownMode::Native)
            .with_joined(false);
    assert_eq!(native.presentation(), PickerPresentation::Native);
    let native_tree = native.render(false);
    assert!(has_class(&native_tree, "dropdown-button"));
    assert!(has_class(&native_tree, "native-dropdown"));
    assert_eq!(attr(&native_tree, "spacing"), None);
    assert_eq!(attr(&native_tree, "align"), None);

    // Verify custom primary face, trigger content, and hover tooltip rendering.
    let custom_face = Html::view_element("Text", vec![("id".into(), "save-spin".into())], false);
    let chevron = Html::view_element("Icon", vec![("id".into(), "save-caret".into())], false);
    let custom_menu = sample_menu("save-wrap", "save-arrow", "save-menu")
        .with_trigger_content(chevron)
        .with_trigger_selected(true);
    let with_tip = DropdownButton::new("save-pair", primary, custom_menu)
        .with_joined(true)
        .with_primary_content(custom_face)
        .with_primary_tooltip("save-tip", "Save the current document");
    let open_tree = with_tip.render(true);
    assert!(find_by_id(&open_tree, "save-spin").is_some());
    assert!(find_by_id(&open_tree, "save-caret").is_some());
    assert_eq!(
        text_by_id(&open_tree, "save-tip"),
        "Save the current document"
    );
    assert_eq!(
        attr(find_by_id(&open_tree, "save-arrow").unwrap(), "checked"),
        Some("true")
    );
    assert!(find_by_id(&open_tree, "save-menu").is_some());

    // Verify disabled split buttons block both halves and omit open popups.
    let disabled_tree = with_tip.with_enabled(false).render(true);
    let disabled_primary = find_by_id(&disabled_tree, "export-primary").unwrap();
    let disabled_arrow = find_by_id(&disabled_tree, "save-arrow").unwrap();
    assert_eq!(attr(disabled_primary, "enabled"), Some("false"));
    assert_eq!(attr(disabled_primary, "ewe:on:tap"), None);
    assert_eq!(attr(disabled_arrow, "enabled"), Some("false"));
    assert_eq!(attr(disabled_arrow, "ewe:on:tap"), None);
    assert!(find_by_id(&disabled_tree, "save-menu").is_none());
}

#[test]
fn dropdown_button_menu_open_close_placements_scroll_and_native_retention() {
    let placements = [
        (MenuPopupPlacement::Default, None),
        (MenuPopupPlacement::TopRight, Some("popup-top-right")),
        (MenuPopupPlacement::Branch, Some("menu-branch")),
        (MenuPopupPlacement::Context, Some("menu-context-popup")),
        (MenuPopupPlacement::Dropdown, Some("popup-dropdown")),
    ];

    for (placement, expected_class) in placements {
        let menu = Menu::new(
            "placement-menu",
            "Placement",
            Button::new("placement-trigger", "Open", "host:toggle"),
            vec![MenuEntry::Command(MenuCommand::new(
                "placement-cmd",
                "Run",
                "host:run",
                "run",
            ))],
        )
        .with_popup_id("placement-popup")
        .with_popup_anchor("placement-trigger")
        .with_popup_placement(placement)
        .with_scrollable("placement-scroll");

        let closed = menu.render(false);
        assert!(find_by_id(&closed, "placement-popup").is_none());

        let open = menu.render(true);
        let popup = find_by_id(&open, "placement-popup").expect("Open menu renders popup");
        assert!(has_class(popup, "menu-entries"));
        assert!(has_class(popup, "popup-anchor-placement-trigger"));
        if let Some(class) = expected_class {
            assert!(has_class(popup, class));
        }
        assert!(find_by_id(popup, "placement-scroll").is_some());
        assert!(find_by_id(popup, "placement-scroll-entries").is_some());
        assert!(find_by_id(popup, "placement-cmd").is_some());
    }

    // Verify empty menus remain unavailable even when open is requested.
    let empty_menu = Menu::new(
        "empty-menu",
        "Empty",
        Button::new("empty-trigger", "Empty", "host:toggle"),
        Vec::new(),
    );
    assert!(!empty_menu.is_available());
    assert!(find_by_id(&empty_menu.render(true), "empty-menu-entries").is_none());

    // Verify NativeMenu retains commands in the tree across closed and open states.
    let native = NativeMenu::new(sample_menu("native-wrap", "native-arrow", "native-popup"));
    let native_closed = native.render(false);
    let closed_popup =
        find_by_id(&native_closed, "native-popup").expect("Closed native retains popup");
    assert_eq!(attr(closed_popup, "hidden"), Some("true"));
    assert!(find_by_id(closed_popup, "item-csv").is_some());

    let native_open = native.render(true);
    let open_popup = find_by_id(&native_open, "native-popup").expect("Open native renders popup");
    assert_eq!(attr(open_popup, "hidden"), Some("false"));
}

#[test]
fn dropdown_button_items_checkmarks_icons_separators_disabled_submenus_and_destructive() {
    let icons = MenuIcons::from_root("/explorer-media");
    let submenu = Menu::new(
        "share-submenu",
        "Share",
        Button::new("share-trigger", "Share", "host:share"),
        vec![
            MenuEntry::Command(
                MenuCommand::new("share-email", "Email link", "host:share", "email")
                    .with_shortcut("primary-e"),
            ),
            MenuEntry::Command(
                MenuCommand::new("share-disabled", "Locked share", "host:share", "locked")
                    .with_enabled(false),
            ),
        ],
    )
    .with_popup_id("share-popup")
    .with_popup_placement(MenuPopupPlacement::Branch);

    let entries = vec![
        MenuEntry::Label {
            id: "section-caption".into(),
            text: "Document actions".into(),
        },
        MenuEntry::checkbox("opt-autosave", "Auto save", "host:opt", "autosave", true),
        MenuEntry::radio("opt-compact", "Compact view", "host:opt", "compact", false),
        MenuEntry::Command(
            MenuCommand::new("cmd-edit", "Rename", "host:cmd", "rename")
                .with_icon("/explorer-media/edit.svg", 16)
                .with_display_label("Rename file")
                .with_detail("Update title", MenuDetailLayout::Inline)
                .with_shortcut_hint("Cmd+R")
                .with_shortcut("primary-r")
                .with_action_state(),
        ),
        MenuEntry::Command(
            MenuCommand::new("cmd-docs", "Documentation", "host:cmd", "docs")
                .with_link(true)
                .with_external_indicator(true),
        ),
        MenuEntry::Separator,
        MenuEntry::Submenu(submenu, true),
        MenuEntry::Command(
            MenuCommand::new("cmd-delete", "Delete", "host:cmd", "delete")
                .with_destructive(true)
                .with_detail("Move item to trash", MenuDetailLayout::Subtitle),
        ),
        MenuEntry::Command(
            MenuCommand::new("cmd-locked", "Archive", "host:cmd", "archive").with_enabled(false),
        ),
    ];

    let rich_left = Menu::popup("rich-menu-left", entries.clone())
        .with_rich_items(true)
        .with_check_side(MenuCheckSide::Left)
        .with_icons(icons.clone())
        .with_separator_prefix("rich-rule")
        .render_popup();

    // Verify section caption and named separator.
    assert_eq!(
        text_by_id(&rich_left, "section-caption-label"),
        "Document actions"
    );
    let separator = find_by_id(&rich_left, "rich-rule-0").expect("Custom separator exists");
    assert!(has_class(separator, "kit-menu-rule"));

    // Verify checkbox and radio items with left checkmark placement.
    let checkbox = find_by_id(&rich_left, "opt-autosave").expect("Checkbox command exists");
    assert!(has_class(checkbox, "menu-checkbox"));
    let check_icon = find_by_id(&rich_left, "opt-autosave-check").expect("Left check icon exists");
    assert_eq!(
        attr(check_icon, "source"),
        Some("/explorer-media/check.svg")
    );
    let radio = find_by_id(&rich_left, "opt-compact").expect("Radio command exists");
    assert!(has_class(radio, "menu-radio"));
    assert!(find_by_id(&rich_left, "opt-compact-check").is_none());

    // Verify icon, display label override, inline detail, shortcut hint, and shortcut token.
    let rename = find_by_id(&rich_left, "cmd-edit").expect("Rename command exists");
    assert!(has_class(rename, "menu-shortcut-primary-r"));
    assert!(find_by_id(&rich_left, "cmd-edit-icon").is_some());
    assert_eq!(text_by_id(&rich_left, "cmd-edit-label"), "Rename file");
    assert_eq!(text_by_id(&rich_left, "cmd-edit-detail"), "Update title");
    assert_eq!(text_by_id(&rich_left, "cmd-edit-shortcut"), "Cmd+R");

    // Verify external link indicator.
    let docs = find_by_id(&rich_left, "cmd-docs").expect("Link command exists");
    assert!(has_class(docs, "external-link"));
    assert!(find_by_id(&rich_left, "cmd-docs-external").is_some());

    // Verify open submenu branch and disabled submenu command.
    let branch_popup =
        find_by_id(&rich_left, "share-popup").expect("Submenu popup renders when open");
    assert!(has_class(branch_popup, "menu-branch"));
    let email = find_by_id(branch_popup, "share-email").expect("Submenu item renders");
    assert!(has_class(email, "menu-shortcut-primary-e"));
    let locked_sub =
        find_by_id(branch_popup, "share-disabled").expect("Disabled submenu item renders");
    assert_eq!(attr(locked_sub, "enabled"), Some("false"));
    assert_eq!(attr(locked_sub, "ewe:on:tap"), None);

    // Verify destructive subtitle row and disabled row ink styling.
    let delete = find_by_id(&rich_left, "cmd-delete").expect("Destructive command exists");
    assert!(has_class(delete, "kit-menu-tall"));
    assert!(has_class(
        find_by_id(&rich_left, "cmd-delete-label").unwrap(),
        "kit-menu-danger"
    ));
    let locked = find_by_id(&rich_left, "cmd-locked").expect("Disabled command exists");
    assert_eq!(attr(locked, "enabled"), Some("false"));
    assert!(has_class(
        find_by_id(&rich_left, "cmd-locked-label").unwrap(),
        "kit-menu-muted"
    ));

    // Verify right-side checkmark placement and standard non-rich checkbox attributes.
    let rich_right = Menu::popup("rich-menu-right", entries)
        .with_rich_items(true)
        .with_check_side(MenuCheckSide::Right)
        .with_icons(icons)
        .render_popup();
    let right_check_icon =
        find_by_id(&rich_right, "opt-autosave-check").expect("Right check icon exists");
    assert_eq!(
        attr(right_check_icon, "source"),
        Some("/explorer-media/check.svg")
    );

    let plain_menu = Menu::popup(
        "plain-menu",
        vec![
            MenuEntry::checkbox("plain-check", "Checked", "host:p", "1", true),
            MenuEntry::radio("plain-radio", "Unchecked", "host:p", "2", false),
            MenuEntry::Command(
                MenuCommand::new("plain-sub", "Sub", "host:p", "3").with_submenu_indicator(true),
            ),
        ],
    )
    .render_popup();
    assert_eq!(
        attr(find_by_id(&plain_menu, "plain-check").unwrap(), "checked"),
        Some("true")
    );
    assert_eq!(
        attr(find_by_id(&plain_menu, "plain-radio").unwrap(), "checked"),
        Some("false")
    );
}

#[test]
fn dropdown_button_keyboard_navigation_shortcuts_and_menu_bar_traversal() {
    let file_menu = Menu::new(
        "menu-file",
        "File",
        Button::new("menu-file-trigger", "File", "host:menu"),
        vec![MenuEntry::Command(
            MenuCommand::new("file-open", "Open", "host:open", "open").with_shortcut("primary-o"),
        )],
    );
    let disabled_menu = Menu::new(
        "menu-disabled",
        "Disabled",
        Button::new("menu-disabled-trigger", "Disabled", "host:menu"),
        vec![MenuEntry::Command(MenuCommand::new(
            "disabled-item",
            "Disabled item",
            "host:noop",
            "noop",
        ))],
    )
    .with_enabled(false);
    let view_menu = Menu::new(
        "menu-view",
        "View",
        Button::new("menu-view-trigger", "View", "host:menu"),
        vec![MenuEntry::Command(MenuCommand::new(
            "view-zoom",
            "Zoom In",
            "host:zoom",
            "in",
        ))],
    );

    let mut bar = AppMenuBar::new(
        "main-menu-bar",
        "Application menu",
        vec![file_menu, disabled_menu, view_menu],
    );
    assert_eq!(bar.active(), None);

    // Move navigation does nothing while all menus are closed.
    assert_eq!(bar.move_right(), None);
    assert_eq!(bar.move_left(), None);

    // Open File menu and move right, skipping the disabled menu.
    assert!(bar.open_named("menu-file"));
    assert!(bar.is_menu_open("menu-file"));
    assert_eq!(bar.move_right(), Some(2));
    assert_eq!(bar.active_name(), Some("menu-view"));

    // Move right wraps back to File, and move left wraps back to View.
    assert_eq!(bar.move_right(), Some(0));
    assert_eq!(bar.move_left(), Some(2));

    // Escape closes the open menu without dispatching any command.
    assert!(bar.escape());
    assert_eq!(bar.active(), None);
    assert!(!bar.escape());

    // Toggle opens and closes the target menu, and disabling clears active selection.
    assert!(bar.toggle(0));
    assert!(bar.is_open(0));
    let rendered_open = bar.render();
    let file_open_btn = find_by_id(&rendered_open, "file-open").expect("Open bar renders item");
    assert!(has_class(file_open_btn, "menu-shortcut-primary-o"));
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
            harness.tap("gallery-side-DropdownButton");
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

    fn verify_dropdown_explorer_flow<const SERVER: bool>() {
        let mut app = ExplorerHarness::new::<SERVER>();

        // Verify initial gallery structure, labels, styles, and closed menus.
        assert_eq!(app.text("panel-title"), "DropdownButton");
        assert_eq!(app.text("dropdown-size"), "Size: Medium");
        assert_eq!(app.text("dropdown-last"), "Nothing yet");
        assert_eq!(app.text("dropdown-export-primary"), "Export");
        assert_eq!(app.text("dropdown-save-primary"), "Save");
        assert_eq!(app.text("dropdown-recent-primary"), "Open latest");
        assert_eq!(app.text("dropdown-save-tip"), "Save the current document");
        assert!(app.has_class("dropdown-export-primary", "button-demo-primary"));
        assert!(app.has_class("dropdown-save-primary", "button-demo-default"));
        assert!(app.has_class("dropdown-recent-primary", "button-demo-ghost"));
        assert!(app.has_class("dropdown-recent-primary", "button-demo-small"));
        assert!(!app.has("dropdown-export-menu"));
        assert!(!app.has("dropdown-save-menu"));
        assert!(!app.has("dropdown-recent-menu"));

        // Verify independent primary actions and menu selections on all three split cards.
        app.tap("dropdown-export-primary");
        assert_eq!(app.text("dropdown-last"), "Exported current view");
        app.tap("dropdown-export-arrow");
        assert!(app.has("dropdown-export-menu"));
        app.tap("dropdown-export-item-0");
        assert_eq!(app.text("dropdown-last"), "Exported as CSV");
        assert!(!app.has("dropdown-export-menu"));
        app.tap("dropdown-export-arrow");
        app.tap("dropdown-export-item-1");
        assert_eq!(app.text("dropdown-last"), "Exported as PDF");

        app.tap("dropdown-save-primary");
        assert_eq!(app.text("dropdown-last"), "Saved document");
        app.tap("dropdown-save-arrow");
        assert!(app.has("dropdown-save-menu"));
        app.tap("dropdown-save-item-1");
        assert_eq!(app.text("dropdown-last"), "Saved as a template");
        assert!(!app.has("dropdown-save-menu"));

        app.tap("dropdown-recent-primary");
        assert_eq!(app.text("dropdown-last"), "Opened latest file");
        app.tap("dropdown-recent-arrow");
        assert!(app.has("dropdown-recent-menu"));
        app.tap("dropdown-recent-item-0");
        assert_eq!(app.text("dropdown-last"), "Opened Quarterly Report.gpui");
        assert!(!app.has("dropdown-recent-menu"));

        // Verify toolbar Size menu switches scale on Export and Save while keeping Recent small.
        app.tap("dropdown-size");
        assert!(app.has("dropdown-size-menu"));
        assert_eq!(
            app.prop("dropdown-size-medium", PropId::CHECKED),
            Some("true")
        );
        app.tap("dropdown-size-xs");
        assert_eq!(app.text("dropdown-size"), "Size: XSmall");
        assert!(app.has_class("dropdown-export-primary", "button-demo-xs"));
        assert!(app.has_class("dropdown-recent-primary", "button-demo-small"));
        app.tap("dropdown-size");
        app.tap("dropdown-size-large");
        assert_eq!(app.text("dropdown-size"), "Size: Large");
        assert!(app.has_class("dropdown-export-primary", "button-demo-large"));
        assert!(app.has_class("dropdown-save-primary", "button-demo-large"));
        assert!(app.has_class("dropdown-recent-primary", "button-demo-small"));

        // Verify toolbar Options: Shadow default, Selected, Compact, Loading, and Disabled.
        app.tap("dropdown-options");
        assert!(app.has("dropdown-options-menu"));
        assert_eq!(
            app.prop("dropdown-option-shadow", PropId::CHECKED),
            Some("true")
        );
        app.tap("dropdown-option-shadow");
        assert!(!app.has("dropdown-options-menu"));
        app.tap("dropdown-options");
        assert_eq!(
            app.prop("dropdown-option-shadow", PropId::CHECKED),
            Some("false")
        );
        app.tap("dropdown-option-selected");
        assert!(app.has_class("dropdown-export-primary", "button-demo-selected"));
        assert!(!app.has_class("dropdown-save-primary", "button-demo-selected"));
        assert!(app.has_class("dropdown-recent-primary", "button-demo-selected"));

        app.tap("dropdown-options");
        app.tap("dropdown-option-compact");
        assert!(app.has_class("dropdown-export-primary", "button-compact"));
        assert!(app.has_class("dropdown-save-primary", "button-compact"));
        assert!(!app.has_class("dropdown-recent-primary", "button-compact"));

        app.tap("dropdown-options");
        app.tap("dropdown-option-loading");
        assert!(app.has("dropdown-save-loader"));
        assert!(app.try_tap("dropdown-save-primary").is_err());
        app.tap("dropdown-save-arrow");
        assert!(app.has("dropdown-save-menu"));

        app.tap("dropdown-options");
        app.tap("dropdown-option-disabled");
        assert_eq!(
            app.prop("dropdown-export-primary", PropId::ENABLED),
            Some("false")
        );
        assert_eq!(
            app.prop("dropdown-export-arrow", PropId::ENABLED),
            Some("false")
        );
        assert!(app.try_tap("dropdown-export-primary").is_err());
        assert!(app.try_tap("dropdown-export-arrow").is_err());
        let _ = app.node("dropdown-recent-pair").kind;
    }

    #[test]
    fn dropdown_button_explorer_local_and_server_flows_succeed() {
        verify_dropdown_explorer_flow::<false>();
        verify_dropdown_explorer_flow::<true>();
    }
}
