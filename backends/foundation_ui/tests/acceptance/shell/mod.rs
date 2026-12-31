//! Verify `Shell` layout primitives, `ShellMarket` state, and Explorer `Shell` flows.

use foundation_ui::components::{
    navigation::{
        CardListPresentation, MasterDetailShell, NativeCardList, NativeDetailStyle, NavigationTab,
        Shell, ShellLayoutMode, SplitView, Tabs,
    },
    Tab,
};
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

fn text_node(id: &str, label: &str) -> Html {
    let mut text = Html::new();
    text.text = Some(label.to_owned().into());
    let mut node = Html::view_element("Text", vec![("id".into(), id.to_owned().into())], false);
    node.children.push(text);
    node
}

#[test]
fn shell_render_mounts_only_selected_panel_below_tabs() {
    let choices = [
        NavigationTab::new("activity", Tab::new("tab-activity", "Activity", "host:nav")),
        NavigationTab::new("events", Tab::new("tab-events", "Events", "host:nav")),
        NavigationTab::new("logs", Tab::new("tab-logs", "Logs", "host:nav")),
    ];
    let panels = [
        ("activity", text_node("panel-activity", "Activity content")),
        ("events", text_node("panel-events", "Events content")),
        ("logs", text_node("panel-logs", "Logs content")),
    ];

    let tabs_activity = Tabs::new("shell-tabs", "activity");
    let rendered = Shell::new("app-shell").render(&tabs_activity, &choices, &panels);
    assert_eq!(rendered.tag, Some(HtmlTag::from_name("Stack")));
    assert_eq!(attr(&rendered, "id"), Some("app-shell"));
    assert!(has_class(&rendered, "shell"));
    assert_eq!(rendered.children.len(), 2);
    assert!(find_by_id(&rendered, "shell-tabs").is_some());
    assert!(find_by_id(&rendered, "panel-activity").is_some());
    assert!(find_by_id(&rendered, "panel-events").is_none());
    assert!(find_by_id(&rendered, "panel-logs").is_none());

    let tabs_events = Tabs::new("shell-tabs", "events");
    let switched = Shell::new("app-shell").render(&tabs_events, &choices, &panels);
    assert_eq!(switched.children.len(), 2);
    assert!(find_by_id(&switched, "panel-activity").is_none());
    assert!(find_by_id(&switched, "panel-events").is_some());
    assert!(find_by_id(&switched, "panel-logs").is_none());

    let tabs_unknown = Tabs::new("shell-tabs", "missing-route");
    let empty_panel = Shell::new("app-shell").render(&tabs_unknown, &choices, &panels);
    assert_eq!(empty_panel.children.len(), 1);
    assert!(find_by_id(&empty_panel, "shell-tabs").is_some());
}

#[test]
fn shell_layout_primitives_render_containers_rows_sections_panes_and_workspace() {
    let bare = Shell::container("bare-box", "", vec![text_node("bare-child", "Item")]);
    assert_eq!(attr(&bare, "id"), Some("bare-box"));
    assert_eq!(attr(&bare, "class"), None);
    assert_eq!(attr(&bare, "axis"), None);
    assert_eq!(bare.children.len(), 1);

    let styled = Shell::container("styled-box", "pad-4 border", Vec::new());
    assert!(has_class(&styled, "pad-4"));
    assert!(has_class(&styled, "border"));

    let row = Shell::row(
        "header-row",
        "kit-row gap-2",
        vec![text_node("left", "Left"), text_node("right", "Right")],
    );
    assert_eq!(attr(&row, "id"), Some("header-row"));
    assert_eq!(attr(&row, "axis"), Some("horizontal"));
    assert!(has_class(&row, "kit-row"));
    assert_eq!(row.children.len(), 2);

    let bare_row = Shell::row("bare-row", "", Vec::new());
    assert_eq!(attr(&bare_row, "axis"), Some("horizontal"));
    assert_eq!(attr(&bare_row, "class"), None);

    let section = Shell::section(
        "metrics-section",
        "kit-section",
        text_node("metrics-hdr", "Metrics"),
        vec![
            text_node("metrics-body-1", "One"),
            text_node("metrics-body-2", "Two"),
        ],
    );
    assert_eq!(attr(&section, "id"), Some("metrics-section"));
    assert!(has_class(&section, "kit-section"));
    assert_eq!(section.children.len(), 3);
    assert_eq!(attr(&section.children[0], "id"), Some("metrics-hdr"));
    assert_eq!(attr(&section.children[2], "id"), Some("metrics-body-2"));

    let pane = Shell::pane(
        "sidebar-pane",
        "kit-pane",
        text_node("pane-hdr", "Navigation"),
        text_node("pane-content", "Routes"),
    );
    assert_eq!(attr(&pane, "id"), Some("sidebar-pane"));
    assert!(has_class(&pane, "kit-pane"));
    assert_eq!(pane.children.len(), 2);
    assert_eq!(attr(&pane.children[0], "id"), Some("pane-hdr"));
    assert_eq!(attr(&pane.children[1], "id"), Some("pane-content"));

    let ws_plain = Shell::new("ws-plain").workspace("", vec![pane]);
    assert_eq!(attr(&ws_plain, "id"), Some("ws-plain"));
    assert_eq!(attr(&ws_plain, "class"), Some("shell"));
    assert_eq!(ws_plain.children.len(), 1);

    let ws_styled = Shell::new("ws-styled").workspace("kit-shell-page", vec![section]);
    assert_eq!(attr(&ws_styled, "id"), Some("ws-styled"));
    assert!(has_class(&ws_styled, "shell"));
    assert!(has_class(&ws_styled, "kit-shell-page"));
}

#[test]
fn split_view_renders_sidebar_navigation_divider_and_main_pane() {
    let split = SplitView::new("panel-detail-layout", "panel-side")
        .with_class("explorer-detail-layout")
        .with_side_class("explorer-detail-rail")
        .with_side_spacing("0")
        .with_side_a11y_label("Components")
        .with_navigation_class("explorer-detail-navigation")
        .with_divider("panel-side-divider", "explorer-detail-divider")
        .render(
            text_node("sidebar-tree", "Sidebar"),
            text_node("panel-detail-main", "Main"),
        );

    assert_eq!(split.tag, Some(HtmlTag::from_name("Stack")));
    assert_eq!(attr(&split, "id"), Some("panel-detail-layout"));
    assert_eq!(attr(&split, "axis"), Some("horizontal"));
    assert!(has_class(&split, "explorer-detail-layout"));
    assert_eq!(split.children.len(), 2);

    let side = find_by_id(&split, "panel-side").expect("sidebar pane");
    assert_eq!(attr(side, "axis"), Some("horizontal"));
    assert_eq!(attr(side, "spacing"), Some("0"));
    assert_eq!(attr(side, "a11y_label"), Some("Components"));
    assert!(has_class(side, "explorer-detail-rail"));
    assert_eq!(side.children.len(), 2);
    assert!(has_class(&side.children[0], "explorer-detail-navigation"));
    assert!(find_by_id(&side.children[0], "sidebar-tree").is_some());

    let divider = find_by_id(&split, "panel-side-divider").expect("divider");
    assert!(has_class(divider, "explorer-detail-divider"));
    assert!(find_by_id(&split, "panel-detail-main").is_some());
}

#[test]
fn native_card_list_adapts_between_ios_list_and_stack_presentations() {
    assert_eq!(
        CardListPresentation::for_native_list(true),
        CardListPresentation::NativeList
    );
    assert_eq!(
        CardListPresentation::for_native_list(false),
        CardListPresentation::Stack
    );

    let ios_list = NativeCardList::new("catalog-content", CardListPresentation::NativeList)
        .with_list_class("explorer-gallery explorer-results preserve-viewport")
        .with_stack_class("explorer-gallery")
        .with_align("start")
        .with_list_spacing("12")
        .with_stack_spacing("22")
        .render(vec![text_node("card-1", "Button")], None);
    assert_eq!(ios_list.tag, Some(HtmlTag::from_name("List")));
    assert_eq!(attr(&ios_list, "id"), Some("catalog-content"));
    assert!(has_class(&ios_list, "explorer-results"));
    assert!(has_class(&ios_list, "preserve-viewport"));
    assert_eq!(attr(&ios_list, "align"), Some("start"));
    assert_eq!(attr(&ios_list, "spacing"), Some("12"));
    assert_eq!(ios_list.children.len(), 1);

    let stack_list = NativeCardList::new("catalog-content", CardListPresentation::Stack)
        .with_list_class("explorer-gallery explorer-results")
        .with_stack_class("explorer-gallery")
        .with_align("start")
        .with_list_spacing("12")
        .with_stack_spacing("22")
        .render(Vec::new(), Some(text_node("empty-msg", "No matches")));
    assert_eq!(stack_list.tag, Some(HtmlTag::from_name("Stack")));
    assert_eq!(attr(&stack_list, "class"), Some("explorer-gallery"));
    assert_eq!(attr(&stack_list, "spacing"), Some("22"));
    assert!(find_by_id(&stack_list, "empty-msg").is_some());
}

#[test]
fn master_detail_shell_adapts_across_desktop_ios_and_android_modes() {
    assert_eq!(
        ShellLayoutMode::for_surface(true, false),
        ShellLayoutMode::SplitPane
    );
    assert_eq!(
        ShellLayoutMode::for_surface(false, true),
        ShellLayoutMode::MobileList
    );
    assert_eq!(
        ShellLayoutMode::for_surface(false, false),
        ShellLayoutMode::MobileStack
    );

    let make_shell = |mode| {
        MasterDetailShell::new(
            "component-layout",
            "component-sidebar",
            "panel-region",
            mode,
        )
        .with_layout_class("explorer-panels")
        .with_master_classes(
            "gallery-layout remembered-view",
            "explorer-sidebar remembered-view",
        )
        .with_rail_wrapper_class("gallery-controls")
        .with_main_wrapper_class("gallery-main")
        .with_results_scroll(
            "component-results-scroll",
            "explorer-results preserve-viewport",
        )
        .with_mobile_controls("catalog-controls", "explorer-controls", "16")
        .with_desktop_detail_region_class("explorer-panel-region")
    };

    let desktop_shell = make_shell(ShellLayoutMode::SplitPane);
    let desktop = desktop_shell.render(
        true,
        Some(text_node("desktop-rail", "Rail")),
        Vec::new(),
        text_node("catalog-content", "Cards"),
        Some(text_node("detail-pane", "Detail")),
    );
    assert_eq!(attr(&desktop, "id"), Some("component-layout"));
    assert_eq!(attr(&desktop, "align"), None);
    let desktop_master = find_by_id(&desktop, "component-sidebar").expect("desktop master");
    assert_eq!(attr(desktop_master, "axis"), Some("horizontal"));
    assert_eq!(attr(desktop_master, "hidden"), Some("true"));
    assert!(has_class(desktop_master, "gallery-layout"));
    assert!(find_by_id(&desktop, "component-results-scroll").is_some());
    assert!(find_by_id(&desktop, "desktop-rail").is_some());
    let desktop_region = find_by_id(&desktop, "panel-region").expect("desktop detail region");
    assert_eq!(attr(desktop_region, "class"), Some("explorer-panel-region"));
    assert!(find_by_id(desktop_region, "detail-pane").is_some());
    let desktop_closed_region = desktop_shell.render_detail_region(None);
    assert_eq!(attr(&desktop_closed_region, "class"), Some(""));

    let ios_shell = make_shell(ShellLayoutMode::MobileList);
    let ios = ios_shell.render(
        false,
        None,
        vec![text_node("search-box", "Search")],
        text_node("catalog-content", "List"),
        None,
    );
    assert_eq!(attr(&ios, "align"), Some("start"));
    let ios_master = find_by_id(&ios, "component-sidebar").expect("ios master");
    assert_eq!(attr(ios_master, "hidden"), Some("false"));
    assert_eq!(attr(ios_master, "align"), Some("start"));
    assert!(has_class(ios_master, "explorer-sidebar"));
    assert!(find_by_id(&ios, "catalog-controls").is_some());
    assert!(find_by_id(&ios, "component-results-scroll").is_none());
    assert!(find_by_id(&ios, "catalog-content").is_some());

    let android_shell = make_shell(ShellLayoutMode::MobileStack);
    let android = android_shell.render(
        false,
        None,
        vec![text_node("search-box", "Search")],
        text_node("catalog-content", "Stack"),
        Some(text_node("android-detail", "Detail")),
    );
    assert!(find_by_id(&android, "component-results-scroll").is_some());
    let android_region = find_by_id(&android, "panel-region").expect("android detail region");
    assert_eq!(attr(android_region, "class"), Some(""));
    assert!(find_by_id(android_region, "android-detail").is_some());
}

#[test]
fn native_detail_style_applies_typed_defaults_and_preserves_caller_overrides() {
    let mut tree = Html::view_element("Stack", vec![("id".into(), "root".into())], false);
    tree.children = vec![
        Html::view_element(
            "TextInput",
            vec![
                ("id".into(), "name-input".into()),
                ("class".into(), "custom-field".into()),
            ],
            false,
        ),
        Html::view_element("TextInput", vec![("id".into(), "qty-input".into())], false),
        Html::view_element("Textarea", vec![("id".into(), "notes".into())], false),
        Html::view_element("SubmitButton", vec![("id".into(), "save".into())], false),
        Html::view_element("Button", vec![("id".into(), "secondary".into())], false),
        Html::view_element("CancelButton", vec![("id".into(), "cancel".into())], false),
    ];

    NativeDetailStyle::new()
        .with_form_flow(true)
        .with_compact_field_id("qty-input")
        .apply(&mut tree);

    assert_eq!(attr(&tree, "class"), Some("explorer-detail-flow"));
    assert_eq!(
        attr(find_by_id(&tree, "name-input").expect("name"), "class"),
        Some("explorer-detail-field custom-field")
    );
    assert_eq!(
        attr(find_by_id(&tree, "qty-input").expect("qty"), "class"),
        Some("explorer-detail-field-compact")
    );
    assert_eq!(
        attr(find_by_id(&tree, "notes").expect("notes"), "class"),
        Some("explorer-detail-textarea explorer-detail-field")
    );
    assert_eq!(
        attr(find_by_id(&tree, "save").expect("save"), "class"),
        Some("explorer-detail-primary")
    );
    assert_eq!(
        attr(find_by_id(&tree, "secondary").expect("secondary"), "class"),
        Some("explorer-detail-action")
    );
    assert_eq!(
        attr(find_by_id(&tree, "cancel").expect("cancel"), "class"),
        Some("explorer-detail-action")
    );

    let mut no_flow = Html::view_element("Stack", vec![("id".into(), "plain".into())], false);
    NativeDetailStyle::new()
        .with_form_flow(false)
        .apply(&mut no_flow);
    assert_eq!(attr(&no_flow, "class"), None);
}

#[cfg(feature = "stories")]
mod market_and_explorer {
    use std::{collections::BTreeMap, sync::Arc};

    use foundation_context::{
        env::{EntropySourceExt, Env},
        Ctx,
    };
    use foundation_core::valtron::block_on_future_scoped;
    use foundation_ui::stories::explorer::{
        self,
        panels::shell_gallery::{
            ShellDirection, ShellFeed, ShellMarket, ShellMotionMode, ShellSummaryState,
            SHELL_OPENING_QUOTES,
        },
    };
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

    #[test]
    fn shell_market_handles_ticks_pauses_watches_summary_motion_and_repaint_window() {
        let mut market = ShellMarket::new();
        assert_eq!(market.feed, ShellFeed::Quotes50ms);
        assert_eq!(market.live.tick, 0);
        assert_eq!(market.live.quotes.len(), SHELL_OPENING_QUOTES.len());
        assert_eq!(market.watched_count(), 0);
        assert_eq!(market.summary, ShellSummaryState::Idle);
        assert_eq!(market.motion.mode, ShellMotionMode::Transition);
        assert!(!market.motion.active);

        // Selecting the active feed is a no-op; switching returns true.
        assert!(!market.select_feed(ShellFeed::Quotes50ms));
        assert!(market.select_feed(ShellFeed::Off));
        assert_eq!(market.feed.interval_ms(), None);
        assert_eq!(market.feed.detail(), "nothing is driving the board");
        assert!(market.select_feed(ShellFeed::Quotes50ms));
        assert_eq!(market.feed.interval_ms(), Some(50));

        // Tick 1 exact quotes and direction boundaries.
        market.advance_feed_step();
        assert_eq!(market.rust_board().tick, 1);
        assert_eq!(market.js_board().tick, 1);
        assert_eq!(market.live.quotes[0].formatted_price(), "214.46");
        assert_eq!(market.live.quotes[0].formatted_change(), "+0.08%");
        assert_eq!(market.live.quotes[0].formatted_volume(), "1,408");
        assert_eq!(market.live.quotes[0].direction(), ShellDirection::Gain);
        assert_eq!(market.live.quotes[3].formatted_price(), "249.55");
        assert_eq!(market.live.quotes[3].formatted_change(), "-0.11%");
        assert_eq!(market.live.quotes[3].direction(), ShellDirection::Loss);
        assert_eq!(market.live.quotes[6].direction(), ShellDirection::Gain);
        assert_eq!(market.live.quotes[9].direction(), ShellDirection::Neutral);

        // Summary captures tick 1 leader, laggard, and mean.
        assert!(market.start_summary());
        assert!(!market.start_summary());
        assert!(market.finish_summary());
        assert!(!market.finish_summary());
        match &market.summary {
            ShellSummaryState::Ready(summary) => {
                assert_eq!(
                    summary.formatted(),
                    "MSFT.US +0.08% · TSLA.US -0.11% · avg +0.02%"
                );
            }
            other => panic!("Expected Ready summary, got {other:?}"),
        }

        // Watches toggle, bulk-select, clear, and ignore out-of-bounds indices.
        assert!(!market.toggle_watch(99));
        assert!(market.toggle_watch(0));
        assert_eq!(market.watched_count(), 1);
        assert!(market.watch_all());
        assert!(!market.watch_all());
        assert_eq!(market.watched_count(), 10);
        assert!(market.clear_watches());
        assert!(!market.clear_watches());
        assert_eq!(market.watched_count(), 0);
        assert!(market.toggle_watch(2));

        // Independent pause freezes only that board and resume catches up.
        market.toggle_rust_pause();
        market.advance_feed_step();
        assert_eq!(market.rust_board().tick, 1);
        assert_eq!(market.js_board().tick, 2);
        market.toggle_rust_pause();
        assert_eq!(market.rust_board().tick, 2);

        // Reload script clears summary while preserving watches and tick.
        market.reload_script();
        assert_eq!(market.summary, ShellSummaryState::Idle);
        assert_eq!(market.script_generation, 1);
        assert_eq!(market.watched_count(), 1);
        assert_eq!(market.js_board().tick, 2);

        // Native motion mode and reload preserve watches.
        assert!(!market.select_motion_mode(ShellMotionMode::Transition));
        assert!(market.select_motion_mode(ShellMotionMode::Spring));
        market.toggle_motion();
        assert!(market.motion.active);
        market.reload_motion();
        assert_eq!(market.motion.mode, ShellMotionMode::Transition);
        assert!(!market.motion.active);
        assert_eq!(market.motion.generation, 1);
        assert_eq!(market.watched_count(), 1);

        // Repaint-only mode settles frames > 0 with zero script renders.
        assert!(market.select_feed(ShellFeed::Repaint16ms));
        for _ in 0..70 {
            market.record_repaint_step();
        }
        assert_eq!(market.script_renders_rate, 0);
        assert!(market.frames_drawn_rate > 0);
    }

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
            harness.tap("gallery-side-Shell");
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

    #[test]
    fn explorer_shell_covers_boards_watches_pause_summary_feed_motion_and_theme_in_both_modes() {
        for server in [false, true] {
            let mut app = if server {
                ExplorerHarness::new::<true>()
            } else {
                ExplorerHarness::new::<false>()
            };

            assert_eq!(app.text("panel-title"), Some("Shell"));
            assert!(app.has("shell-sample"));
            assert!(app.has("shell-boards-row"));
            assert_eq!(app.text("shell-rust-heading"), Some("Rust"));
            assert_eq!(
                app.text("shell-js-heading"),
                Some("JavaScript · gpui-shell")
            );
            assert_eq!(app.text("shell-freq-heading"), Some("Render frequency"));
            assert_eq!(
                app.text("shell-motion-heading"),
                Some("Native motion · gpui-shell")
            );
            assert_eq!(
                app.text("shell-boundary-heading"),
                Some("Where the boundary is")
            );
            assert!(!app.has("shell-activity"));
            assert!(!app.has("shell-events"));

            for (idx, &(symbol, company, _)) in SHELL_OPENING_QUOTES.iter().enumerate() {
                assert_eq!(
                    app.text(&format!("shell-rust-row-{idx}-symbol")),
                    Some(symbol)
                );
                assert_eq!(
                    app.text(&format!("shell-rust-row-{idx}-company")),
                    Some(company)
                );
                assert_eq!(
                    app.text(&format!("shell-js-row-{idx}-symbol")),
                    Some(symbol)
                );
                assert_eq!(
                    app.text(&format!("shell-js-row-{idx}-company")),
                    Some(company)
                );
            }

            // Watch row 0, Watch all, and Clear sync across both boards.
            app.tap("shell-rust-row-0");
            assert_eq!(app.text("shell-rust-watched-count"), Some("1 / 10 watched"));
            assert_eq!(app.text("shell-js-watched-count"), Some("1 / 10 watched"));
            assert!(app.has_class("shell-rust-row-0-dot", "kit-shell-dot-active"));
            assert!(app.has_class("shell-js-row-0-dot", "kit-shell-dot-active"));

            app.tap("shell-rust-watch-all");
            assert_eq!(
                app.text("shell-rust-watched-count"),
                Some("10 / 10 watched")
            );
            assert_eq!(app.text("shell-js-watched-count"), Some("10 / 10 watched"));
            assert_eq!(
                app.prop("shell-rust-watch-all", PropId::ENABLED),
                Some("false")
            );
            assert_eq!(
                app.prop("shell-js-watch-all", PropId::ENABLED),
                Some("false")
            );
            assert_eq!(app.prop("shell-rust-clear", PropId::ENABLED), Some("true"));

            app.tap("shell-js-clear");
            assert_eq!(app.text("shell-rust-watched-count"), Some("0 / 10 watched"));
            assert_eq!(
                app.text("shell-rust-footer-status"),
                Some("Nothing on the watchlist")
            );
            assert_eq!(
                app.text("shell-js-footer-status"),
                Some("Nothing on the watchlist")
            );
            assert_eq!(app.prop("shell-rust-clear", PropId::ENABLED), Some("false"));

            // Pause Rust board independently, advance one tick, then resume.
            app.tap("shell-rust-pause");
            assert_eq!(app.text("shell-rust-pause"), Some("Resume"));
            assert_eq!(
                app.text("shell-rust-footer-status"),
                Some("Paused · prices frozen")
            );
            assert!(app.has("shell-freq-pause-note"));
            app.tap("shell-feed-timer-step");
            assert_eq!(app.text("shell-rust-tick"), Some("tick 0"));
            assert_eq!(app.text("shell-js-tick"), Some("tick 1"));
            assert_eq!(app.text("shell-js-row-0-last"), Some("214.46"));
            app.tap("shell-rust-pause");
            assert_eq!(app.text("shell-rust-pause"), Some("Pause"));
            assert_eq!(app.text("shell-rust-tick"), Some("tick 1"));
            assert!(!app.has("shell-freq-pause-note"));

            // Async summary lifecycle and Reload script.
            app.tap("shell-rust-row-0");
            app.tap("shell-js-summary");
            assert_eq!(
                app.text("shell-js-footer-status"),
                Some("Reading the session…")
            );
            assert_eq!(app.prop("shell-js-summary", PropId::ENABLED), Some("false"));
            assert!(app.has("shell-summary-timer-step"));
            app.tap("shell-summary-timer-step");
            assert_eq!(
                app.text("shell-js-footer-status"),
                Some("MSFT.US +0.08% · TSLA.US -0.11% · avg +0.02%")
            );
            app.tap("shell-reload-script");
            assert_eq!(app.text("shell-js-footer-status"), Some("1 / 10 watched"));
            assert_eq!(app.text("shell-rust-tick"), Some("tick 1"));

            // Feed mode switches update metric readouts and notes.
            app.tap("shell-feed-off");
            assert_eq!(app.text("shell-metric-feed-value"), Some("Off"));
            assert_eq!(
                app.text("shell-metric-feed-detail"),
                Some("nothing is driving the board")
            );
            app.tap("shell-feed-repaint-16");
            assert_eq!(
                app.text("shell-metric-feed-value"),
                Some("Repaint only · 16 ms")
            );
            app.tap("shell-feed-quotes-16");
            assert_eq!(app.text("shell-metric-feed-value"), Some("Quotes · 16 ms"));

            // Native motion mode, run toggle, and reload.
            app.tap("shell-motion-spring");
            assert_eq!(app.text("shell-motion-spring"), Some("Spring ✓"));
            assert!(app.has_class("shell-motion-card", "shell-motion-spring"));
            app.tap("shell-motion-run");
            assert_eq!(app.text("shell-motion-run"), Some("Send back"));
            assert!(app.has_class("shell-motion-card", "shell-motion-active"));
            app.tap("shell-reload-motion");
            assert_eq!(app.text("shell-motion-transition"), Some("Transition ✓"));
            assert_eq!(app.text("shell-motion-run"), Some("Run motion"));
            assert!(app.has_class("shell-motion-card", "shell-motion-resting"));
            assert!(app.has_class("shell-motion-card", "shell-motion-gen-1"));
            assert_eq!(app.text("shell-rust-watched-count"), Some("1 / 10 watched"));

            // Theme toggle switches appearance and restores.
            assert!(!app.has_class("component-catalog", "gallery-opposite"));
            app.tap("catalog-theme");
            assert!(app.has_class("component-catalog", "gallery-opposite"));
            app.tap("catalog-theme");
            assert!(!app.has_class("component-catalog", "gallery-opposite"));
        }
    }
}
