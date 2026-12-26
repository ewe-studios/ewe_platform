//! Render the Kit `Shell` gallery with dual market boards, feed controls, and native motion.

use std::borrow::Cow;

use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{
        template_types::{Html, HtmlText},
        typed_action_reference, RenderPlatform,
    },
};

use crate::{
    components::{
        navigation::{
            Separator, SeparatorAxis, ShellDirection, ShellFeed, ShellMarket, ShellMotionMode,
            ShellMotionState, ShellQuote, ShellSummaryState,
        },
        Button, Tab,
    },
    stories::explorer::{
        document::{input_error, with_state},
        panels::Site,
    },
};

#[derive(Debug, Default)]
pub(in super::super) struct Gallery {
    market: ShellMarket,
}

struct LocalShell;
struct ServerShell;

#[foundation_ui_runtime::view_defaults(name = "change_explorer_shell")]
impl RenderPlatform for LocalShell {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The shell market state updates immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        handle::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerShell {
    type State = String;
    type Input = String;
    const NAME: &'static str = "change_explorer_shell";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The shell market state updates immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        handle::<true, _>(ctx, &event.state, &event)
    }
}

pub(in super::super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerShell)
    } else {
        actions.register(LocalShell)
    }
}

fn action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerShell, String>()
    } else {
        typed_action_reference::<LocalShell, String>()
    }
}

#[derive(Clone, Copy)]
enum ShellOp {
    RustPause,
    JsPause,
    ReloadScript,
    StartSummary,
    WatchAll,
    ClearWatches,
    MotionMode(ShellMotionMode),
    ToggleMotion,
    ReloadMotion,
    Tick,
    Repaint,
    FinishSummary,
    Watch(usize),
    Feed(ShellFeed),
}

fn parse_op<T>(
    site: Site,
    document: &crate::stories::explorer::document::Document,
    event: &Interaction<T>,
) -> Result<ShellOp, foundation_errstacks::ErrorTrace<foundation_ui_runtime::action::ActionError>> {
    let command = event.input_value.as_str();
    match command {
        "rust-pause" if site.owns(document, "shell-rust-pause", event) => Ok(ShellOp::RustPause),
        "js-pause" if site.owns(document, "shell-js-pause", event) => Ok(ShellOp::JsPause),
        "reload-script" if site.owns(document, "shell-reload-script", event) => {
            Ok(ShellOp::ReloadScript)
        }
        "js-summary" if site.owns(document, "shell-js-summary", event) => {
            Ok(ShellOp::StartSummary)
        }
        "watch-all"
            if site.owns(document, "shell-rust-watch-all", event)
                || site.owns(document, "shell-js-watch-all", event) =>
        {
            Ok(ShellOp::WatchAll)
        }
        "clear-watches"
            if site.owns(document, "shell-rust-clear", event)
                || site.owns(document, "shell-js-clear", event) =>
        {
            Ok(ShellOp::ClearWatches)
        }
        "motion:transition" if site.owns(document, "shell-motion-transition", event) => {
            Ok(ShellOp::MotionMode(ShellMotionMode::Transition))
        }
        "motion:spring" if site.owns(document, "shell-motion-spring", event) => {
            Ok(ShellOp::MotionMode(ShellMotionMode::Spring))
        }
        "motion:toggle" if site.owns(document, "shell-motion-run", event) => {
            Ok(ShellOp::ToggleMotion)
        }
        "reload-motion" if site.owns(document, "shell-reload-motion", event) => {
            Ok(ShellOp::ReloadMotion)
        }
        "timer:tick" if site.owns(document, "shell-feed-timer-step", event) => Ok(ShellOp::Tick),
        "timer:repaint" if site.owns(document, "shell-feed-timer-step", event) => {
            Ok(ShellOp::Repaint)
        }
        "timer:summary" if site.owns(document, "shell-summary-timer-step", event) => {
            Ok(ShellOp::FinishSummary)
        }
        _ => parse_prefixed_op(site, document, event, command),
    }
}

fn parse_prefixed_op<T>(
    site: Site,
    document: &crate::stories::explorer::document::Document,
    event: &Interaction<T>,
    command: &str,
) -> Result<ShellOp, foundation_errstacks::ErrorTrace<foundation_ui_runtime::action::ActionError>> {
    if let Some(rest) = command.strip_prefix("watch:") {
        let idx = rest
            .parse::<usize>()
            .map_err(|_| input_error("Choose a valid market row"))?;
        let owns_row = site.owns(document, &format!("shell-rust-row-{idx}"), event)
            || site.owns(document, &format!("shell-js-row-{idx}"), event);
        if !owns_row {
            return Err(input_error("Activate a visible market row"));
        }
        return Ok(ShellOp::Watch(idx));
    }
    if let Some(key) = command.strip_prefix("feed:") {
        let feed = ShellFeed::ALL
            .into_iter()
            .find(|f| f.key() == key)
            .ok_or_else(|| input_error("Choose a feed mode"))?;
        if !site.owns(document, &format!("shell-feed-{key}"), event) {
            return Err(input_error("Activate a visible feed mode"));
        }
        return Ok(ShellOp::Feed(feed));
    }
    Err(input_error("Choose a Shell control"))
}

fn apply_op(market: &mut ShellMarket, op: ShellOp) -> bool {
    match op {
        ShellOp::RustPause => {
            market.toggle_rust_pause();
            true
        }
        ShellOp::JsPause => {
            market.toggle_js_pause();
            true
        }
        ShellOp::ReloadScript => {
            market.reload_script();
            true
        }
        ShellOp::StartSummary => market.start_summary(),
        ShellOp::WatchAll => market.watch_all(),
        ShellOp::ClearWatches => market.clear_watches(),
        ShellOp::MotionMode(mode) => market.select_motion_mode(mode),
        ShellOp::ToggleMotion => {
            market.toggle_motion();
            true
        }
        ShellOp::ReloadMotion => {
            market.reload_motion();
            true
        }
        ShellOp::Tick if matches!(market.feed, ShellFeed::Quotes50ms | ShellFeed::Quotes16ms) => {
            market.advance_feed_step();
            true
        }
        ShellOp::Repaint if market.feed == ShellFeed::Repaint16ms => {
            market.record_repaint_step();
            true
        }
        ShellOp::Tick | ShellOp::Repaint => false,
        ShellOp::FinishSummary => market.finish_summary(),
        ShellOp::Watch(idx) => market.toggle_watch(idx),
        ShellOp::Feed(feed) => market.select_feed(feed),
    }
}

fn handle<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Shell")?;
        if event.event_name != "tap" {
            return Err(input_error("Activate a Shell control"));
        }
        let op = parse_op(site, document, event)?;
        let market = &mut document.panel_state.navigation.shell_gallery.market;
        if apply_op(market, op) {
            site.replace::<SERVER>(ctx, document, "Shell")
        } else {
            Ok(())
        }
    })?
}

fn text_node(
    id: impl Into<HtmlText>,
    class: impl Into<HtmlText>,
    text: impl Into<HtmlText>,
) -> Html {
    let mut node = Html::view_element(
        "Text",
        vec![("id".into(), id.into()), ("class".into(), class.into())],
        false,
    );
    node.children.push(Html {
        text: Some(text.into()),
        ..Html::new()
    });
    node
}

fn stack(
    id: impl Into<HtmlText>,
    class: impl Into<HtmlText>,
    axis: Option<&'static str>,
    children: Vec<Html>,
) -> Html {
    let mut attrs = vec![("id".into(), id.into()), ("class".into(), class.into())];
    if let Some(axis) = axis {
        attrs.push(("axis".into(), axis.into()));
    }
    let mut node = Html::view_element("Stack", attrs, false);
    node.children = children;
    node
}

#[derive(Clone, Copy)]
struct ActionFlags {
    enabled: bool,
    selected: bool,
    attach_state: bool,
}

impl ActionFlags {
    const fn plain(attach_state: bool) -> Self {
        Self {
            enabled: true,
            selected: false,
            attach_state,
        }
    }
}

fn action_button(
    id: impl Into<Cow<'static, str>>,
    label: impl Into<HtmlText>,
    action: &str,
    value: impl Into<HtmlText>,
    class: &str,
    flags: ActionFlags,
) -> Html {
    let mut button = Button::new(id, label, action.to_owned())
        .with_value(value)
        .with_selected(flags.selected)
        .with_utility_classes(class.to_owned());
    if flags.attach_state {
        button = button.with_action_state();
    }
    button.render(flags.enabled)
}

#[derive(Clone, Copy)]
enum BoardKind {
    Rust,
    JavaScript,
}

impl BoardKind {
    const fn prefix(self) -> &'static str {
        match self {
            Self::Rust => "shell-rust",
            Self::JavaScript => "shell-js",
        }
    }

    const fn heading(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::JavaScript => "JavaScript · gpui-shell",
        }
    }

    const fn subtitle(self) -> &'static str {
        match self {
            Self::Rust => "Drawn by shell_story.rs · prices read from Entity<Market>",
            Self::JavaScript => "Drawn by main.js · prices imported from \"market\"",
        }
    }

    const fn is_script(self) -> bool {
        matches!(self, Self::JavaScript)
    }
}

fn render_board_header(kind: BoardKind, paused: bool, action: &str, attach_state: bool) -> Html {
    let prefix = kind.prefix();
    let pause_label = if paused { "Resume" } else { "Pause" };
    let pause_cmd = if kind.is_script() {
        "js-pause"
    } else {
        "rust-pause"
    };
    let mut header_actions = vec![action_button(
        format!("{prefix}-pause"),
        pause_label,
        action,
        pause_cmd,
        "kit-shell-outline-btn",
        ActionFlags::plain(attach_state),
    )];
    if kind.is_script() {
        header_actions.push(action_button(
            "shell-reload-script",
            "Reload script",
            action,
            "reload-script",
            "kit-shell-outline-btn",
            ActionFlags::plain(attach_state),
        ));
    }
    stack(
        format!("{prefix}-section-header"),
        "kit-shell-section-header",
        Some("horizontal"),
        vec![
            text_node(
                format!("{prefix}-heading"),
                "kit-alert-section-title",
                kind.heading(),
            ),
            stack(
                format!("{prefix}-header-actions"),
                "kit-shell-btn-group",
                Some("horizontal"),
                header_actions,
            ),
        ],
    )
}

fn render_board_top_and_headers(
    prefix: &'static str,
    subtitle: &'static str,
    watched_count: usize,
    tick: u64,
) -> (Html, Html) {
    let board_top = stack(
        format!("{prefix}-card-top"),
        "kit-shell-board-top",
        Some("horizontal"),
        vec![
            stack(
                format!("{prefix}-title-col"),
                "kit-shell-board-title-col",
                None,
                vec![
                    text_node(
                        format!("{prefix}-title"),
                        "kit-shell-board-title",
                        "Live quotes",
                    ),
                    text_node(
                        format!("{prefix}-subtitle"),
                        "kit-shell-board-subtitle",
                        subtitle,
                    ),
                ],
            ),
            stack(
                format!("{prefix}-meta-col"),
                "kit-shell-board-meta-col",
                None,
                vec![
                    text_node(
                        format!("{prefix}-watched-count"),
                        "kit-shell-board-meta",
                        format!("{watched_count} / 10 watched"),
                    ),
                    text_node(
                        format!("{prefix}-tick"),
                        "kit-shell-board-meta",
                        format!("tick {tick}"),
                    ),
                ],
            ),
        ],
    );
    let col_headers = stack(
        format!("{prefix}-col-headers"),
        "kit-shell-col-headers",
        Some("horizontal"),
        vec![
            text_node(
                format!("{prefix}-col-symbol"),
                "kit-shell-col-hdr kit-shell-w-symbol",
                "Symbol",
            ),
            text_node(
                format!("{prefix}-col-company"),
                "kit-shell-col-hdr kit-shell-w-company",
                "",
            ),
            text_node(
                format!("{prefix}-col-last"),
                "kit-shell-col-hdr kit-shell-w-last kit-shell-right",
                "Last",
            ),
            text_node(
                format!("{prefix}-col-change"),
                "kit-shell-col-hdr kit-shell-w-change kit-shell-right",
                "Change",
            ),
            text_node(
                format!("{prefix}-col-volume"),
                "kit-shell-col-hdr kit-shell-w-volume kit-shell-right",
                "Volume",
            ),
            stack(
                format!("{prefix}-col-dot-spacer"),
                "kit-shell-w-dot",
                None,
                Vec::new(),
            ),
        ],
    );
    (board_top, col_headers)
}

fn render_quote_row(
    prefix: &'static str,
    idx: usize,
    quote: &ShellQuote,
    is_watched: bool,
    action: &str,
    attach_state: bool,
) -> Html {
    let dir_class = match quote.direction() {
        ShellDirection::Gain => "kit-shell-gain",
        ShellDirection::Loss => "kit-shell-loss",
        ShellDirection::Neutral => "kit-shell-neutral",
    };
    let dot_class = if is_watched {
        "kit-shell-dot kit-shell-dot-active"
    } else {
        "kit-shell-dot"
    };
    let face = stack(
        format!("{prefix}-row-{idx}-face"),
        "kit-shell-row-face",
        Some("horizontal"),
        vec![
            text_node(
                format!("{prefix}-row-{idx}-symbol"),
                "kit-shell-cell-symbol kit-shell-w-symbol",
                quote.symbol,
            ),
            text_node(
                format!("{prefix}-row-{idx}-company"),
                "kit-shell-cell-company kit-shell-w-company",
                quote.company,
            ),
            text_node(
                format!("{prefix}-row-{idx}-last"),
                format!("kit-shell-cell-num kit-shell-w-last kit-shell-right {dir_class}"),
                quote.formatted_price(),
            ),
            text_node(
                format!("{prefix}-row-{idx}-change"),
                format!("kit-shell-cell-num kit-shell-w-change kit-shell-right {dir_class}"),
                quote.formatted_change(),
            ),
            text_node(
                format!("{prefix}-row-{idx}-volume"),
                "kit-shell-cell-vol kit-shell-w-volume kit-shell-right",
                quote.formatted_volume(),
            ),
            stack(format!("{prefix}-row-{idx}-dot"), dot_class, None, Vec::new()),
        ],
    );
    let mut row_btn = Button::new(
        format!("{prefix}-row-{idx}"),
        format!("Watch {}", quote.company),
        action.to_owned(),
    )
    .with_value(format!("watch:{idx}"))
    .with_utility_classes("hover-group kit-shell-row");
    if attach_state {
        row_btn = row_btn.with_action_state();
    }
    row_btn.render_with_content(face, true)
}

fn render_board_footer(
    kind: BoardKind,
    market: &ShellMarket,
    watched_count: usize,
    paused: bool,
    action: &str,
    attach_state: bool,
) -> Html {
    let prefix = kind.prefix();
    let footer_text = if kind.is_script() {
        match &market.summary {
            ShellSummaryState::Idle if watched_count == 0 => "Nothing on the watchlist".to_owned(),
            ShellSummaryState::Idle => format!("{watched_count} / 10 watched"),
            ShellSummaryState::Loading(_) => "Reading the session…".to_owned(),
            ShellSummaryState::Ready(s) => s.formatted(),
        }
    } else if paused {
        "Paused · prices frozen".to_owned()
    } else if watched_count == 0 {
        "Nothing on the watchlist".to_owned()
    } else {
        format!("{watched_count} / 10 watched")
    };

    let mut footer_buttons = Vec::new();
    if kind.is_script() {
        footer_buttons.push(action_button(
            "shell-js-summary",
            "Summary",
            action,
            "js-summary",
            "kit-shell-outline-btn",
            ActionFlags {
                enabled: !matches!(market.summary, ShellSummaryState::Loading(_)),
                selected: false,
                attach_state,
            },
        ));
    }
    footer_buttons.push(action_button(
        format!("{prefix}-watch-all"),
        "Watch all",
        action,
        "watch-all",
        "kit-shell-outline-btn",
        ActionFlags {
            enabled: watched_count < 10,
            selected: false,
            attach_state,
        },
    ));
    footer_buttons.push(action_button(
        format!("{prefix}-clear"),
        "Clear",
        action,
        "clear-watches",
        "kit-shell-outline-btn",
        ActionFlags {
            enabled: watched_count > 0,
            selected: false,
            attach_state,
        },
    ));

    stack(
        format!("{prefix}-footer"),
        "kit-shell-board-footer",
        Some("horizontal"),
        vec![
            text_node(
                format!("{prefix}-footer-status"),
                "kit-shell-footer-status",
                footer_text,
            ),
            stack(
                format!("{prefix}-footer-actions"),
                "kit-shell-btn-group",
                Some("horizontal"),
                footer_buttons,
            ),
        ],
    )
}

fn render_board(kind: BoardKind, market: &ShellMarket, action: &str, attach_state: bool) -> Html {
    let prefix = kind.prefix();
    let (snapshot, paused) = if kind.is_script() {
        (market.js_board(), market.js_paused)
    } else {
        (market.rust_board(), market.rust_paused)
    };
    let watched_count = market.watched_count();
    let section_header = render_board_header(kind, paused, action, attach_state);
    let (board_top, col_headers) =
        render_board_top_and_headers(prefix, kind.subtitle(), watched_count, snapshot.tick);
    let top_rule =
        Separator::new(format!("{prefix}-top-rule"), SeparatorAxis::Horizontal, false).render(None);
    let rows = snapshot
        .quotes
        .iter()
        .enumerate()
        .map(|(idx, quote)| {
            render_quote_row(
                prefix,
                idx,
                quote,
                market.watched[idx],
                action,
                attach_state,
            )
        })
        .collect::<Vec<_>>();
    let rows_stack = stack(format!("{prefix}-rows"), "kit-shell-rows", None, rows);
    let bottom_rule =
        Separator::new(format!("{prefix}-bottom-rule"), SeparatorAxis::Horizontal, false)
            .render(None);
    let footer = render_board_footer(kind, market, watched_count, paused, action, attach_state);
    let card = stack(
        format!("{prefix}-card"),
        "kit-shell-board-card",
        None,
        vec![
            board_top,
            col_headers,
            top_rule,
            rows_stack,
            bottom_rule,
            footer,
        ],
    );
    stack(
        format!("{prefix}-column"),
        "kit-shell-board-column",
        None,
        vec![section_header, card],
    )
}

fn render_frequency_section(market: &ShellMarket, action: &str, attach_state: bool) -> Html {
    let strip_items = ShellFeed::ALL
        .into_iter()
        .map(|feed| {
            let selected = market.feed == feed;
            let class = if selected {
                "kit-shell-seg-btn kit-shell-seg-selected selected-face"
            } else {
                "kit-shell-seg-btn"
            };
            action_button(
                format!("shell-feed-{}", feed.key()),
                feed.label(),
                action,
                format!("feed:{}", feed.key()),
                class,
                ActionFlags {
                    enabled: true,
                    selected,
                    attach_state,
                },
            )
        })
        .collect::<Vec<_>>();
    let strip = Tab::render_strip("shell-feed-strip", "kit-shell-seg-strip", "0", strip_items);
    let header = stack(
        "shell-freq-header",
        "kit-shell-section-header kit-shell-freq-header",
        Some("horizontal"),
        vec![
            stack(
                "shell-freq-copy",
                "kit-shell-freq-copy",
                None,
                vec![
                    text_node(
                        "shell-freq-heading",
                        "kit-alert-section-title",
                        "Render frequency",
                    ),
                    text_node(
                        "shell-freq-description",
                        "kit-alert-caption",
                        "A script render and a GPUI frame are not the same event. Change the feed and watch the two counters come apart.",
                    ),
                ],
            ),
            strip,
        ],
    );
    let metrics_row = render_frequency_metrics(market);
    let note = if market.feed == ShellFeed::Off {
        "No feed: hovering the script panel draws frames and runs no script.".to_owned()
    } else {
        format!(
            "Slowest single script render this run: 0.42 ms\nShape repeated on {} of {} rebuilds (100%): the values moved and the structure did not.\nThe script reads the prices, so every tick invalidates its snapshot: script renders track the feed, not the frame rate.",
            market.rebuild_count, market.rebuild_count
        )
    };
    let card = stack(
        "shell-freq-card",
        "kit-shell-card",
        None,
        vec![
            metrics_row,
            text_node("shell-freq-note", "kit-shell-freq-note", note),
        ],
    );
    stack(
        "shell-freq-section",
        "kit-shell-section",
        None,
        vec![header, card],
    )
}

fn render_frequency_metrics(market: &ShellMarket) -> Html {
    stack(
        "shell-freq-metrics",
        "kit-shell-freq-metrics",
        Some("horizontal"),
        vec![
            stack(
                "shell-metric-script",
                "kit-shell-metric-col",
                None,
                vec![
                    text_node(
                        "shell-metric-script-label",
                        "kit-shell-metric-label",
                        "Script renders",
                    ),
                    text_node(
                        "shell-metric-script-rate",
                        "kit-shell-metric-value",
                        format!("{}/s", market.script_renders_rate),
                    ),
                    text_node(
                        "shell-metric-script-detail",
                        "kit-shell-metric-sub",
                        "0.04 ms describing · 0.01 ms in host calls",
                    ),
                ],
            ),
            stack(
                "shell-metric-frames",
                "kit-shell-metric-col",
                None,
                vec![
                    text_node(
                        "shell-metric-frames-label",
                        "kit-shell-metric-label",
                        "Frames drawn",
                    ),
                    text_node(
                        "shell-metric-frames-rate",
                        "kit-shell-metric-value",
                        format!("{}/s", market.frames_drawn_rate),
                    ),
                    text_node(
                        "shell-metric-frames-detail",
                        "kit-shell-metric-sub",
                        "0.46 ms each",
                    ),
                ],
            ),
            stack(
                "shell-metric-feed",
                "kit-shell-metric-col",
                None,
                vec![
                    text_node("shell-metric-feed-label", "kit-shell-metric-label", "Feed"),
                    text_node(
                        "shell-metric-feed-value",
                        "kit-shell-metric-value",
                        market.feed.label(),
                    ),
                    text_node(
                        "shell-metric-feed-detail",
                        "kit-shell-metric-sub",
                        market.feed.detail(),
                    ),
                ],
            ),
        ],
    )
}

fn render_motion_controls(motion: &ShellMotionState, action: &str, attach_state: bool) -> Html {
    let transition_selected = motion.mode == ShellMotionMode::Transition;
    let spring_selected = motion.mode == ShellMotionMode::Spring;
    let transition_label = if transition_selected {
        "Transition ✓"
    } else {
        "Transition"
    };
    let spring_label = if spring_selected {
        "Spring ✓"
    } else {
        "Spring"
    };
    stack(
        "shell-motion-controls",
        "kit-shell-motion-controls",
        Some("horizontal"),
        vec![
            Tab::render_strip(
                "shell-motion-mode-strip",
                "kit-shell-seg-strip",
                "0",
                vec![
                    action_button(
                        "shell-motion-transition",
                        transition_label,
                        action,
                        "motion:transition",
                        if transition_selected {
                            "kit-shell-seg-btn kit-shell-seg-selected selected-face"
                        } else {
                            "kit-shell-seg-btn"
                        },
                        ActionFlags {
                            enabled: true,
                            selected: transition_selected,
                            attach_state,
                        },
                    ),
                    action_button(
                        "shell-motion-spring",
                        spring_label,
                        action,
                        "motion:spring",
                        if spring_selected {
                            "kit-shell-seg-btn kit-shell-seg-selected selected-face"
                        } else {
                            "kit-shell-seg-btn"
                        },
                        ActionFlags {
                            enabled: true,
                            selected: spring_selected,
                            attach_state,
                        },
                    ),
                ],
            ),
            action_button(
                "shell-motion-run",
                if motion.active {
                    "Send back"
                } else {
                    "Run motion"
                },
                action,
                "motion:toggle",
                "kit-shell-motion-run-btn",
                ActionFlags::plain(attach_state),
            ),
        ],
    )
}

fn render_motion_stage(motion: &ShellMotionState) -> Html {
    let spring_selected = motion.mode == ShellMotionMode::Spring;
    let card_class = format!(
        "shell-motion-card kit-shell-motion-card {} {} shell-motion-gen-{}",
        if motion.active {
            "shell-motion-active"
        } else {
            "shell-motion-resting"
        },
        if spring_selected {
            "shell-motion-spring"
        } else {
            "shell-motion-transition"
        },
        motion.generation
    );
    let motion_card = stack(
        "shell-motion-card",
        card_class,
        None,
        vec![
            stack(
                "shell-motion-card-top",
                "kit-shell-motion-card-top",
                Some("horizontal"),
                vec![
                    text_node("shell-motion-card-sym", "kit-shell-motion-sym", "AAPL"),
                    stack(
                        "shell-motion-card-dot",
                        "kit-shell-motion-accent-dot",
                        None,
                        Vec::new(),
                    ),
                    text_node("shell-motion-card-live", "kit-shell-motion-live", "Live"),
                ],
            ),
            text_node("shell-motion-card-price", "kit-shell-motion-price", "$228.26"),
            text_node("shell-motion-card-pct", "kit-shell-motion-pct", "+1.84%"),
        ],
    );
    stack(
        "shell-motion-stage",
        "shell-motion-stage kit-shell-motion-stage",
        None,
        vec![
            text_node(
                "shell-motion-open-label",
                "kit-shell-stage-label shell-pos-20-18",
                "OPEN",
            ),
            text_node(
                "shell-motion-live-label",
                "kit-shell-stage-label shell-pos-200-18",
                "LIVE TICK",
            ),
            stack(
                "shell-motion-track-line",
                "kit-shell-stage-line shell-pos-24-88",
                None,
                Vec::new(),
            ),
            stack(
                "shell-motion-dot-open",
                "kit-shell-stage-dot shell-pos-20-84",
                None,
                Vec::new(),
            ),
            stack(
                "shell-motion-dot-live",
                "kit-shell-stage-dot shell-pos-340-84",
                None,
                Vec::new(),
            ),
            motion_card,
            text_node(
                "shell-motion-stage-caption",
                "kit-shell-stage-caption shell-pos-20-144",
                "Native frames interpolate the card; JavaScript only changes its target.",
            ),
        ],
    )
}

fn render_motion_section(motion: &ShellMotionState, action: &str, attach_state: bool) -> Html {
    let header = stack(
        "shell-motion-header",
        "kit-shell-section-header",
        Some("horizontal"),
        vec![
            text_node(
                "shell-motion-heading",
                "kit-alert-section-title",
                "Native motion · gpui-shell",
            ),
            action_button(
                "shell-reload-motion",
                "Reload motion",
                action,
                "reload-motion",
                "kit-shell-outline-btn",
                ActionFlags::plain(attach_state),
            ),
        ],
    );
    let desc = text_node(
        "shell-motion-description",
        "kit-alert-caption",
        "A separate ScriptView with pixel targets. Clicking a control retargets transition or spring tracks; GPUI owns every in-between frame.",
    );
    let controls = render_motion_controls(motion, action, attach_state);
    let stage = render_motion_stage(motion);
    let card = stack(
        "shell-motion-panel",
        "kit-shell-card",
        None,
        vec![
            text_node("shell-motion-card-title", "kit-shell-board-title", "Native motion"),
            text_node(
                "shell-motion-card-subtitle",
                "kit-shell-board-subtitle",
                motion.mode.subtitle(),
            ),
            controls,
            stage,
        ],
    );
    stack(
        "shell-motion-section",
        "kit-shell-section",
        None,
        vec![header, desc, card],
    )
}

fn render_boundary_section() -> Html {
    let rows = [
        (
            "shell-boundary-market",
            "native(\"market\")",
            "quotes() · ticks() · watch(symbol) · watch_all(on)",
        ),
        (
            "shell-boundary-theme",
            "cx.theme()",
            "read-only semantic colors, spacing, radius and mode",
        ),
        (
            "shell-boundary-edit",
            "Editing main.js",
            "needs no rebuild: press Reload script above",
        ),
    ]
    .into_iter()
    .map(|(id, call, detail)| {
        stack(
            id,
            "kit-shell-boundary-row",
            Some("horizontal"),
            vec![
                text_node(format!("{id}-call"), "kit-shell-boundary-call", call),
                text_node(format!("{id}-detail"), "kit-shell-boundary-detail", detail),
            ],
        )
    })
    .collect::<Vec<_>>();
    let card = stack(
        "shell-boundary-card",
        "kit-shell-card kit-shell-boundary-card",
        None,
        rows,
    );
    stack(
        "shell-boundary-section",
        "kit-shell-section",
        None,
        vec![
            text_node(
                "shell-boundary-heading",
                "kit-alert-section-title",
                "Where the boundary is",
            ),
            text_node(
                "shell-boundary-description",
                "kit-alert-caption",
                "The script holds no host object. Market data crosses the one native module this story registered; appearance comes from gpui-shell's call-scoped context.",
            ),
            card,
        ],
    )
}

fn render_timers(market: &ShellMarket, action: &str, attach_state: bool) -> Html {
    let mut timers = Vec::new();
    if let Some(interval) = market.feed.interval_ms() {
        let cmd = if market.feed == ShellFeed::Repaint16ms {
            "timer:repaint"
        } else {
            "timer:tick"
        };
        let btn = action_button(
            "shell-feed-timer-step",
            "Feed step",
            action,
            cmd,
            "progress-step skip-tab",
            ActionFlags::plain(attach_state),
        );
        timers.push(stack(
            format!("shell-feed-clock-{}", market.feed.key()),
            format!("progress-interval-ms-{interval} kit-combo-commands"),
            None,
            vec![btn],
        ));
    }
    if matches!(market.summary, ShellSummaryState::Loading(_)) {
        let btn = action_button(
            "shell-summary-timer-step",
            "Finish summary",
            action,
            "timer:summary",
            "progress-step skip-tab",
            ActionFlags::plain(attach_state),
        );
        timers.push(stack(
            format!("shell-summary-clock-{}", market.script_generation),
            "progress-interval-ms-900 kit-combo-commands",
            None,
            vec![btn],
        ));
    }
    stack("shell-timers", "kit-combo-commands", None, timers)
}

impl Gallery {
    pub(in super::super) fn render<const SERVER: bool>(&self) -> Html {
        let act = action::<SERVER>();
        let boards_row = stack(
            "shell-boards-row",
            "kit-shell-boards-row",
            Some("horizontal"),
            vec![
                render_board(BoardKind::Rust, &self.market, &act, SERVER),
                render_board(BoardKind::JavaScript, &self.market, &act, SERVER),
            ],
        );
        stack(
            "shell-sample",
            "shell kit-shell-page",
            None,
            vec![
                boards_row,
                render_frequency_section(&self.market, &act, SERVER),
                render_motion_section(&self.market.motion, &act, SERVER),
                render_boundary_section(),
                render_timers(&self.market, &act, SERVER),
            ],
        )
    }
}
