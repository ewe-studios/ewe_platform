use foundation_ui::components::{
    navigation::{
        NavigationTab, RevealTabFocus, RevealTabFocusField, Separator, SeparatorAxis, Shell,
        StatusBar, Tabs, Welcome, WELCOME_ECOSYSTEM_ROWS, WELCOME_FEATURES, WELCOME_LAYER_ROWS,
        WELCOME_LINKS,
    },
    Tab,
};
use foundation_ui_traits::Html;

fn find_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if node
        .attributes
        .iter()
        .any(|(name, value)| name.name() == Some("id") && value.as_ref() == id)
    {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_id(child, id))
}

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn collect_text(node: &Html, out: &mut String) {
    if let Some(text) = &node.text {
        out.push_str(text);
    }
    for child in &node.children {
        collect_text(child, out);
    }
}

#[test]
fn reveal_tab_focus_nested_form_places_fields_5_through_10_inside_inner_scroll() {
    let fields = (1..=14)
        .map(|n| {
            RevealTabFocusField::numbered(
                n,
                format!("reveal-tab-focus-field-{n}"),
                if n == 10 { "Draft" } else { "" },
            )
        })
        .collect::<Vec<_>>();
    let outer = RevealTabFocus::new("outer").with_utility_classes("kit-reveal-outer");
    let inner = RevealTabFocus::new("inner").with_utility_classes("kit-reveal-inner");
    let rendered = outer.render_nested_form(
        &inner,
        &fields,
        "host:change",
        false,
        ["kit-reveal-input", "kit-reveal-row", "kit-reveal-label"],
    );
    assert_eq!(rendered.children.len(), 9);
    let inner_node = find_id(&rendered, "inner").expect("inner scroll present");
    assert_eq!(inner_node.children.len(), 6);
    assert!(find_id(inner_node, "reveal-tab-focus-field-5").is_some());
    assert!(find_id(inner_node, "reveal-tab-focus-field-10").is_some());
    assert!(find_id(inner_node, "reveal-tab-focus-field-4").is_none());
    assert!(find_id(inner_node, "reveal-tab-focus-field-11").is_none());
    let f10 = find_id(&rendered, "reveal-tab-focus-field-10").unwrap();
    assert_eq!(attr(f10, "value"), Some("Draft"));
    assert_eq!(attr(f10, "placeholder"), Some("Value 10"));
}

#[test]
fn separator_renders_axis_dash_and_label_attributes_without_actions() {
    let sep = Separator::new("sep-1", SeparatorAxis::Horizontal, true)
        .with_utility_classes("kit-separator-rule")
        .with_label_classes("kit-separator-label")
        .render(Some("Dashed With Label".into()));
    assert_eq!(attr(&sep, "axis"), Some("horizontal"));
    assert!(attr(&sep, "class")
        .unwrap()
        .contains("separator-horizontal separator-dashed"));
    assert!(attr(&sep, "ewe:on:tap").is_none());
    let label = find_id(&sep, "sep-1-label").unwrap();
    let mut text = String::new();
    collect_text(label, &mut text);
    assert_eq!(text, "Dashed With Label");
}

#[test]
fn status_bar_renders_regions_passive_metrics_commands_and_ring() {
    let cmd = StatusBar::command(
        "sb-branch",
        "main",
        Some(("sb-icon", "/explorer-media/github.svg", "kit-status-icon")),
        "host:sb",
        "branch",
        Some(("sb-tip".into(), "Git branch".into())),
        "kit-status-cmd",
        "kit-status-cmd-face",
        "kit-status-cmd-text",
        false,
    );
    let metric = StatusBar::passive_item(
        "sb-ok",
        None,
        "sb-ok-count",
        "0",
        "kit-status-metric",
        "kit-status-text",
    );
    let ring = StatusBar::progress_item(
        "sb-sync",
        "sb-ring",
        45,
        "sb-sync-label",
        "Syncing…",
        "kit-status-region",
        "kit-status-ring",
        "kit-status-text",
    );
    let bar = StatusBar::new("sb")
        .with_utility_classes("kit-status-bar")
        .render(Some(metric), Some(ring), Some(cmd));
    assert!(attr(&bar, "class")
        .unwrap()
        .contains("status-bar-both-ends"));
    let ok = find_id(&bar, "sb-ok-count").unwrap();
    assert!(attr(ok, "ewe:on:tap").is_none());
    let ring_node = find_id(&bar, "sb-ring").unwrap();
    assert_eq!(attr(ring_node, "value"), Some("45"));
    assert!(find_id(&bar, "sb-branch").is_some());
    assert!(find_id(&bar, "sb-tip").is_some());
}

#[test]
fn welcome_renders_canonical_links_features_and_tables() {
    let html = Welcome::new("welcome-root", "welcome-scroll")
        .with_utility_classes("kit-welcome-page")
        .render_introduction("host:link", false, Some("https://gpui-kit.com"));
    assert_eq!(WELCOME_LINKS.len(), 8);
    assert_eq!(WELCOME_FEATURES.len(), 15);
    assert_eq!(WELCOME_LAYER_ROWS.len(), 3);
    assert_eq!(WELCOME_ECOSYSTEM_ROWS.len(), 3);
    assert!(find_id(&html, "welcome-brand-title").is_some());
    assert!(find_id(&html, "welcome-deps-block").is_some());
    assert!(find_id(&html, "welcome-layer-table").is_some());
    assert!(find_id(&html, "welcome-ecosystem-table").is_some());
    assert!(find_id(&html, "welcome-dev-desktop-gallery").is_some());
    let status = find_id(&html, "welcome-link-destination").unwrap();
    let mut text = String::new();
    collect_text(status, &mut text);
    assert_eq!(text, "Link destination: https://gpui-kit.com");
}

#[test]
fn shell_headless_layout_primitives_render_selected_panel_and_containers() {
    let tabs = Tabs::new("shell-tabs", "rust");
    let choices = [
        NavigationTab::new("rust", Tab::new("shell-tab-rust", "Rust", "host:tab")),
        NavigationTab::new("js", Tab::new("shell-tab-js", "JS", "host:tab")),
    ];
    let rust_panel =
        Html::view_element("Text", vec![("id".into(), "shell-rust-card".into())], false);
    let js_panel = Html::view_element("Text", vec![("id".into(), "shell-js-card".into())], false);
    let html =
        Shell::new("shell").render(&tabs, &choices, &[("rust", rust_panel), ("js", js_panel)]);
    assert!(find_id(&html, "shell-rust-card").is_some());
    assert!(find_id(&html, "shell-js-card").is_none());

    let pane = Shell::pane(
        "shell-pane",
        "pane-class",
        Html::view_element("Text", vec![("id".into(), "pane-hdr".into())], false),
        Html::view_element("Text", vec![("id".into(), "pane-body".into())], false),
    );
    let row = Shell::row("shell-row", "row-class", vec![pane]);
    let workspace = Shell::new("shell-root").workspace("page-class", vec![row]);
    assert_eq!(attr(&workspace, "class"), Some("shell page-class"));
    let row_node = find_id(&workspace, "shell-row").expect("row present");
    assert_eq!(attr(row_node, "axis"), Some("horizontal"));
    assert!(find_id(&workspace, "pane-hdr").is_some());
    assert!(find_id(&workspace, "pane-body").is_some());
}

#[cfg(feature = "stories")]
#[test]
fn shell_market_tick_pause_watch_summary_feed_and_motion_follow_kit_rules() {
    use foundation_ui::stories::explorer::panels::shell_gallery::{
        ShellDirection, ShellFeed, ShellMarket, ShellMotionMode, ShellSummary, ShellSummaryState,
    };

    let mut market = ShellMarket::new();
    assert_eq!(market.feed, ShellFeed::Quotes50ms);
    assert_eq!(market.live.tick, 0);
    assert!(!market.select_feed(ShellFeed::Quotes50ms));
    assert!(market.select_feed(ShellFeed::Quotes16ms));
    assert_eq!(market.feed, ShellFeed::Quotes16ms);

    // Pause Rust at tick 0; tick 1 advances JS only.
    market.toggle_rust_pause();
    assert!(market.rust_paused);
    market.advance_tick(16);
    assert_eq!(market.rust_board().tick, 0);
    assert_eq!(market.rust_board().quotes[0].formatted_price(), "214.29");
    assert_eq!(market.js_board().tick, 1);
    assert_eq!(market.js_board().quotes[0].formatted_price(), "214.46");
    assert_eq!(market.js_board().quotes[0].formatted_change(), "+0.08%");
    assert_eq!(market.js_board().quotes[0].formatted_volume(), "1,408");
    assert_eq!(market.js_board().quotes[3].formatted_price(), "249.55");
    assert_eq!(market.js_board().quotes[3].formatted_change(), "-0.11%");
    assert_eq!(market.js_board().quotes[3].formatted_volume(), "77");
    // Meta shows +0.00% in green at tick 1.
    assert_eq!(market.js_board().quotes[6].formatted_change(), "+0.00%");
    assert_eq!(
        market.js_board().quotes[6].direction(),
        ShellDirection::Gain
    );

    // Resume Rust syncs to live tick 1.
    market.toggle_rust_pause();
    assert_eq!(market.rust_board().tick, 1);
    assert_eq!(market.rust_board().quotes[0].formatted_price(), "214.46");

    // Watch Apple -> 1 / 10; Watch all -> 10 / 10; Clear -> 0 / 10.
    assert!(market.toggle_watch(0));
    assert_eq!(market.watched_count(), 1);
    assert!(market.watch_all());
    assert_eq!(market.watched_count(), 10);
    assert!(!market.watch_all());
    assert!(market.clear_watches());
    assert_eq!(market.watched_count(), 0);
    assert!(!market.clear_watches());

    // Summary captures click-time tick 1 changes even if market advances before completion.
    assert!(market.start_summary());
    assert!(!market.start_summary());
    market.advance_tick(32);
    assert!(market.finish_summary());
    assert_eq!(
        market.summary,
        ShellSummaryState::Ready(ShellSummary {
            leader_symbol: "MSFT.US",
            leader_pct: "+0.08%".into(),
            laggard_symbol: "TSLA.US",
            laggard_pct: "-0.11%".into(),
            avg_pct: "+0.02%".into(),
        })
    );
    if let ShellSummaryState::Ready(summary) = &market.summary {
        assert_eq!(
            summary.formatted(),
            "MSFT.US +0.08% · TSLA.US -0.11% · avg +0.02%"
        );
    }
    market.reload_script();
    assert_eq!(market.summary, ShellSummaryState::Idle);

    // Repaint only increments frames_drawn without changing tick or script_renders.
    assert!(market.select_feed(ShellFeed::Repaint16ms));
    let tick_before = market.live.tick;
    market.record_repaint(1_000);
    market.record_repaint(2_016);
    assert_eq!(market.live.tick, tick_before);
    assert_eq!(market.script_renders_rate, 0);
    assert!(market.frames_drawn_rate > 0);

    // Motion mode preserves active target, and Reload motion resets cleanly.
    market.toggle_motion();
    assert!(market.motion.active);
    assert!(market.select_motion_mode(ShellMotionMode::Spring));
    assert!(market.motion.active);
    market.reload_motion();
    assert!(!market.motion.active);
    assert_eq!(market.motion.mode, ShellMotionMode::Transition);
}

#[test]
fn sidebar_mobile_drawer_renders_floating_edge_sheet_and_toggle() {
    use foundation_ui::components::{
        navigation::{Sidebar, SidebarEntry, SidebarGroup, SidebarMode, SidebarSide},
        Button,
    };

    let toggle = Button::new("sb-toggle", "Toggle sidebar", "host:toggle").with_value("toggle");
    let close = Button::cancel("sb-close", "Close sidebar", "host:close").with_value("close");
    let route = NavigationTab::new("inbox", Tab::new("sb-inbox", "Inbox", "host:nav"));
    let entries = vec![SidebarEntry::Group(SidebarGroup::new(
        "sb-mail",
        "Mail",
        vec![SidebarEntry::Route(route)],
    ))];
    let page = Html::view_element("Stack", vec![("id".into(), "sb-page".into())], false);

    let left_sidebar = Sidebar::new("sb", SidebarMode::Compact, toggle.clone())
        .with_side(SidebarSide::Left)
        .with_drawer_close(close.clone());

    let hamburger = left_sidebar.render_mobile_toggle(true);
    let toggle_btn = find_id(&hamburger, "sb-toggle").expect("hamburger toggle button present");
    assert_eq!(attr(toggle_btn, "checked"), Some("true"));
    let mut glyph = String::new();
    collect_text(&hamburger, &mut glyph);
    assert!(glyph.contains('☰'), "expected hamburger glyph in {glyph:?}");

    let open_view =
        left_sidebar.render_mobile_drawer(true, "inbox", &entries, None, None, page.clone());
    assert!(find_id(&open_view, "sb-page").is_some());
    let drawer = find_id(&open_view, "sb-drawer").expect("floating drawer sheet present");
    assert_eq!(
        drawer.tag.as_ref().and_then(|tag| tag.name()),
        Some("Modal")
    );
    let drawer_classes = attr(drawer, "class").unwrap_or("");
    assert!(drawer_classes.contains("sheet-left"));
    assert!(drawer_classes.contains("sheet-overlay"));
    assert!(drawer_classes.contains("sheet-overlay-closable"));
    assert!(drawer_classes.contains("sidebar-mobile-drawer"));
    let close_node = find_id(drawer, "sb-close").expect("drawer close button present");
    assert_eq!(
        close_node.tag.as_ref().and_then(|tag| tag.name()),
        Some("CancelButton")
    );
    assert!(find_id(drawer, "sb-inbox").is_some());

    let closed_view =
        left_sidebar.render_mobile_drawer(false, "inbox", &entries, None, None, page.clone());
    assert!(find_id(&closed_view, "sb-page").is_some());
    assert!(find_id(&closed_view, "sb-drawer").is_none());

    let right_sidebar = Sidebar::new("sb", SidebarMode::Compact, toggle)
        .with_side(SidebarSide::Right)
        .with_drawer_close(close);
    let right_view = right_sidebar.render_mobile_drawer(true, "inbox", &entries, None, None, page);
    let right_drawer = find_id(&right_view, "sb-drawer").expect("right floating drawer present");
    assert!(attr(right_drawer, "class")
        .unwrap_or("")
        .contains("sheet-right"));
}

#[cfg(feature = "stories")]
#[test]
fn explorer_sidebar_dispatches_desktop_web_side_by_side_and_mobile_floating_drawer() {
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

    struct Harness {
        ctx: Ctx,
        registry: ActionRegistry,
        platform: Platform,
        surface: MountSurface,
        nodes: BTreeMap<u32, Node>,
    }

    impl Harness {
        fn new<const SERVER: bool>(platform: Platform) -> Self {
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
            let surface = if platform == Platform::Web {
                MountSurface::Web
            } else {
                MountSurface::Native
            };
            let mut nodes = BTreeMap::new();
            nodes.insert(1, Node::default());
            let mut harness = Self {
                ctx,
                registry,
                platform,
                surface,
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
                .unwrap_or_else(|| panic!("Missing node with id {id:?}"));
            &self.nodes[&node_id]
        }

        fn prop(&self, id: &str, prop: PropId) -> Option<&str> {
            self.node(id).props.get(&prop).map(String::as_str)
        }

        fn text(&self, id: &str) -> String {
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing node with id {id:?}"));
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
            let node_id = self
                .find_id(id)
                .unwrap_or_else(|| panic!("Missing node {id:?}"));
            let action = self.nodes[&node_id]
                .actions
                .get("TAP")
                .cloned()
                .unwrap_or_else(|| panic!("Node {id:?} lacks TAP action"));
            let input_value = self.nodes[&node_id]
                .props
                .get(&PropId::VALUE)
                .cloned()
                .map_or(RawInput::Missing, RawInput::Text);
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
            let parsed = ActionRef::parse(action).expect("Parse action reference");
            let runtime_surface = match self.surface {
                MountSurface::Web => Surface::Web,
                _ => Surface::Native,
            };
            let entry = self
                .registry
                .get(parsed.origin, parsed.name, runtime_surface)
                .expect("Lookup action");
            let state_body = if entry.requires_state() {
                state
                    .as_deref()
                    .map(|signed| verify_state(&self.ctx, signed).expect("Verify state"))
            } else {
                None
            };
            let call = Context::for_action_on_platform(
                self.ctx.clone(),
                self.surface,
                self.platform,
                Some(root_node),
            );
            let event = RawInteraction {
                node_id: root_node,
                event_name,
                input_value,
                state_body,
            };
            block_on_future_scoped(entry.call_raw(&call, event))
                .unwrap_or_else(|err| panic!("Action {action} failed: {err}"));
            let items = call.into_receiver().drain();
            let messages = prepare_messages(&self.ctx, items).expect("Prepare wire messages");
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
                        let text = match &v.value {
                            PropValueT::Text(t) => t.v.clone(),
                            PropValueT::Bool(b) => Some(b.v.to_string()),
                            _ => None,
                        };
                        if let Some(text) = text {
                            node.props.insert(v.prop, text);
                        } else {
                            node.props.remove(&v.prop);
                        }
                    }
                }
                UiOperationT::AppendChild(v) => self.insert_child(v.parent_id, v.child_id, None),
                UiOperationT::InsertBefore(v) => {
                    self.insert_child(v.parent_id, v.child_id, Some(v.before_id));
                }
                UiOperationT::Remove(v) => self.remove_subtree(v.node_id),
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

    fn verify_platform_dispatch<const SERVER: bool>() {
        // Desktop & Web keep the side-by-side workspace layout (sidebar-shell).
        for platform in [Platform::Desktop, Platform::Web] {
            let mut h = Harness::new::<SERVER>(platform);
            let entry = if h.find_id("Sidebar").is_some() {
                "Sidebar"
            } else {
                "gallery-side-Sidebar"
            };
            h.tap(entry);
            assert!(
                h.find_id("sidebar-shell").is_some(),
                "{platform:?} must render side-by-side sidebar-shell"
            );
            assert!(
                h.find_id("sidebar-sample-drawer").is_none(),
                "{platform:?} must not render mobile drawer sheet"
            );
        }

        // Android & iOS render full-width page + left-floating Sheet opened by default.
        for platform in [Platform::Android, Platform::Ios] {
            let mut h = Harness::new::<SERVER>(platform);
            let entry = if h.find_id("Sidebar").is_some() {
                "Sidebar"
            } else {
                "gallery-side-Sidebar"
            };
            h.tap(entry);
            assert!(
                h.find_id("sidebar-shell").is_none(),
                "{platform:?} must not render desktop side-by-side sidebar-shell"
            );
            let drawer = h.node("sidebar-sample-drawer");
            assert_eq!(drawer.kind, NodeKind::MODAL);
            let drawer_classes = h
                .prop("sidebar-sample-drawer", PropId::UTILITY_CLASSES)
                .unwrap_or("");
            assert!(drawer_classes.contains("sheet-left"));
            assert!(drawer_classes.contains("sheet-overlay"));
            assert!(drawer_classes.contains("sheet-overlay-closable"));
            assert_eq!(h.node("sidebar-close").kind, NodeKind::CANCEL_BUTTON);
            assert!(h.find_id("sidebar-toggle").is_some());
            assert!(h.find_id("sidebar-content").is_some());

            // Scrim / close button dismisses drawer, page behind stays visible.
            h.tap("sidebar-close");
            assert!(h.find_id("sidebar-sample-drawer").is_none());
            assert!(h.find_id("sidebar-toggle").is_some());
            assert!(h.find_id("sidebar-content").is_some());

            // Hamburger button reopens floating drawer.
            h.tap("sidebar-toggle");
            assert!(h.find_id("sidebar-sample-drawer").is_some());

            // Route tap updates active route on page behind and closes drawer.
            h.tap("sidebar-sales");
            assert!(
                h.find_id("sidebar-sample-drawer").is_none(),
                "selecting a route on {platform:?} must close the floating drawer"
            );
            assert_eq!(h.text("sidebar-current"), "Sales and Marketing");

            // Options -> Right Side moves floating drawer to sheet-right.
            h.tap("sidebar-options");
            h.tap("sidebar-right");
            h.tap("sidebar-toggle");
            let right_classes = h
                .prop("sidebar-sample-drawer", PropId::UTILITY_CLASSES)
                .unwrap_or("");
            assert!(right_classes.contains("sheet-right"));
        }
    }

    verify_platform_dispatch::<false>();
    verify_platform_dispatch::<true>();
}
