//! Render the Kit `Shell` gallery with dual market boards, feed controls, and native motion.

use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use crate::{
    components::navigation::{Shell, ShellFeed, ShellMarket, ShellMotionMode},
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

impl Gallery {
    pub(in super::super) fn render<const SERVER: bool>(&self) -> Html {
        Shell::new("shell-sample").render_market_gallery(&self.market, &action::<SERVER>(), SERVER)
    }
}
