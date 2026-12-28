use foundation_ui::components::{
    Tab,
    navigation::{
        NavigationTab, RevealTabFocus, RevealTabFocusField, Separator, SeparatorAxis, Shell,
        StatusBar, Tabs, WELCOME_ECOSYSTEM_ROWS, WELCOME_FEATURES, WELCOME_LAYER_ROWS,
        WELCOME_LINKS, Welcome,
    },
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
    assert!(
        attr(&sep, "class")
            .unwrap()
            .contains("separator-horizontal separator-dashed")
    );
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
    assert!(
        attr(&bar, "class")
            .unwrap()
            .contains("status-bar-both-ends")
    );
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
