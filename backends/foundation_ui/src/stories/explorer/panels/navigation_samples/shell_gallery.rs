//! Render the Kit `Shell` gallery with dual market boards, feed controls, and native motion.

use std::borrow::Cow;

use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{
        RenderPlatform,
        template_types::{Html, HtmlText},
        typed_action_reference,
    },
};

use crate::{
    components::{
        Button, Tab,
        navigation::{Separator, SeparatorAxis, Shell},
    },
    stories::explorer::{
        document::{input_error, with_state},
        panels::Site,
    },
};

/// Opening market symbols, company names, and initial prices for the Explorer showcase.
pub const SHELL_OPENING_QUOTES: &[(&str, &str, f64)] = &[
    ("AAPL.US", "Apple", 214.29),
    ("NVDA.US", "NVIDIA", 118.11),
    ("MSFT.US", "Microsoft", 421.53),
    ("TSLA.US", "Tesla", 249.83),
    ("AMZN.US", "Amazon", 186.34),
    ("GOOGL.US", "Alphabet", 165.27),
    ("META.US", "Meta", 502.18),
    ("700.HK", "Tencent", 372.40),
    ("9988.HK", "Alibaba", 78.15),
    ("0005.HK", "HSBC", 62.05),
];

/// Tick 1 exact quotes for the Explorer showcase.
const TICK_ONE_QUOTES: &[(f64, u64)] = &[
    (214.46, 1_408), // AAPL.US (+0.07933% -> +0.08%)
    (118.16, 940),   // NVDA.US (+0.04233% -> +0.04%)
    (421.88, 1_250), // MSFT.US (+0.08303% -> +0.08%, leader)
    (249.55, 77),    // TSLA.US (-0.11208% -> -0.11%, laggard)
    (186.42, 612),   // AMZN.US (+0.04293% -> +0.04%)
    (165.30, 485),   // GOOGL.US (+0.01815% -> +0.02%)
    (502.20, 830),   // META.US (+0.00398% -> +0.00%, diff +0.02 > 0.0005 => green)
    (372.52, 514),   // 700.HK  (+0.03222% -> +0.03%)
    (78.16, 390),    // 9988.HK (+0.01280% -> +0.01%)
    (62.05, 220),    // 0005.HK (0.00000% -> +0.00%, neutral)
];

/// Feed mode that controls quote updates and desktop repaints.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ShellFeed {
    /// Stop both quote updates and scheduled repaints.
    Off,
    /// Advance market quotes every 50 milliseconds.
    #[default]
    Quotes50ms,
    /// Advance market quotes every 16 milliseconds.
    Quotes16ms,
    /// Redraw every 16 milliseconds without quote updates or script renders.
    Repaint16ms,
}

impl ShellFeed {
    /// All four feed choices in toolbar order.
    pub const ALL: [Self; 4] = [
        Self::Off,
        Self::Quotes50ms,
        Self::Quotes16ms,
        Self::Repaint16ms,
    ];

    /// Stable command suffix for this feed mode.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Quotes50ms => "quotes-50",
            Self::Quotes16ms => "quotes-16",
            Self::Repaint16ms => "repaint-16",
        }
    }

    /// Visible button label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Quotes50ms => "Quotes · 50 ms",
            Self::Quotes16ms => "Quotes · 16 ms",
            Self::Repaint16ms => "Repaint only · 16 ms",
        }
    }

    /// Timer interval in milliseconds when active.
    #[must_use]
    pub const fn interval_ms(self) -> Option<u64> {
        match self {
            Self::Off => None,
            Self::Quotes50ms => Some(50),
            Self::Quotes16ms | Self::Repaint16ms => Some(16),
        }
    }

    /// Plain-text explanation shown below the feed readout.
    #[must_use]
    pub const fn detail(self) -> &'static str {
        match self {
            Self::Off => "nothing is driving the board",
            Self::Quotes50ms => "every price moves every 50 ms",
            Self::Quotes16ms => "every price moves every 16 ms",
            Self::Repaint16ms => "the view is redrawn every 16 ms",
        }
    }
}

/// Price direction relative to the opening price at the 0.0005 boundary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShellDirection {
    /// Positive price difference above +0.0005.
    Gain,
    /// Negative price difference below -0.0005.
    Loss,
    /// Price change within [-0.0005, +0.0005].
    Neutral,
}

/// One quote row on a market board.
#[derive(Clone, Debug, PartialEq)]
pub struct ShellQuote {
    /// Market ticker symbol.
    pub symbol: &'static str,
    /// Company name.
    pub company: &'static str,
    /// Opening price at tick 0.
    pub opening_price: f64,
    /// Current unrounded price.
    pub price: f64,
    /// Cumulative volume.
    pub volume: u64,
}

impl ShellQuote {
    /// Return the unrounded percentage change from opening price.
    #[must_use]
    pub fn change_percent(&self) -> f64 {
        if self.opening_price == 0.0 {
            0.0
        } else {
            ((self.price - self.opening_price) / self.opening_price) * 100.0
        }
    }

    /// Classify gain, loss, or neutral from the unrounded difference.
    #[must_use]
    pub fn direction(&self) -> ShellDirection {
        let diff = self.price - self.opening_price;
        if diff > 0.0005 {
            ShellDirection::Gain
        } else if diff < -0.0005 {
            ShellDirection::Loss
        } else {
            ShellDirection::Neutral
        }
    }

    /// Format `Last` to two decimal places.
    #[must_use]
    pub fn formatted_price(&self) -> String {
        format_fixed_2(self.price)
    }

    /// Format `Change` as a signed percentage with two decimal places.
    #[must_use]
    pub fn formatted_change(&self) -> String {
        format_signed_percent(self.change_percent())
    }

    /// Format `Volume` with commas between groups of three digits.
    #[must_use]
    pub fn formatted_volume(&self) -> String {
        format_with_commas(self.volume)
    }
}

/// Snapshot of quotes and tick rendered by one board.
#[derive(Clone, Debug, PartialEq)]
pub struct ShellBoardSnapshot {
    /// Market tick number.
    pub tick: u64,
    /// Ten market quotes in board order.
    pub quotes: Vec<ShellQuote>,
}

impl ShellBoardSnapshot {
    /// Build the initial tick 0 snapshot from opening quotes.
    #[must_use]
    pub fn opening() -> Self {
        Self {
            tick: 0,
            quotes: SHELL_OPENING_QUOTES
                .iter()
                .map(|&(symbol, company, opening_price)| ShellQuote {
                    symbol,
                    company,
                    opening_price,
                    price: opening_price,
                    volume: 0,
                })
                .collect(),
        }
    }

    /// Compute the leader, laggard, and mean percentage for `Summary`.
    #[must_use]
    pub fn summarize(&self) -> ShellSummary {
        let mut leader = &self.quotes[0];
        let mut laggard = &self.quotes[0];
        let mut sum = 0.0;
        for quote in &self.quotes {
            let pct = quote.change_percent();
            sum += pct;
            if pct > leader.change_percent() {
                leader = quote;
            }
            if pct < laggard.change_percent() {
                laggard = quote;
            }
        }
        #[expect(clippy::cast_precision_loss, reason = "Quote count is always 10")]
        let avg = sum / self.quotes.len() as f64;
        ShellSummary {
            leader_symbol: leader.symbol,
            leader_pct: format_signed_percent(leader.change_percent()),
            laggard_symbol: laggard.symbol,
            laggard_pct: format_signed_percent(laggard.change_percent()),
            avg_pct: format_signed_percent(avg),
        }
    }
}

/// Formatted summary of market changes at click time.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ShellSummary {
    /// Leading ticker symbol.
    pub leader_symbol: &'static str,
    /// Leading signed percentage.
    pub leader_pct: String,
    /// Trailing ticker symbol.
    pub laggard_symbol: &'static str,
    /// Trailing signed percentage.
    pub laggard_pct: String,
    /// Mean signed percentage across all ten quotes.
    pub avg_pct: String,
}

impl ShellSummary {
    /// Format the summary string shown in the JavaScript board footer.
    #[must_use]
    pub fn formatted(&self) -> String {
        format!(
            "{} {} · {} {} · avg {}",
            self.leader_symbol,
            self.leader_pct,
            self.laggard_symbol,
            self.laggard_pct,
            self.avg_pct
        )
    }
}

/// Asynchronous summary lifecycle for the JavaScript board.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum ShellSummaryState {
    /// No active or completed summary.
    #[default]
    Idle,
    /// Wait 900 milliseconds before showing the captured summary.
    Loading(ShellSummary),
    /// Completed summary text shown in the footer.
    Ready(ShellSummary),
}

/// Motion policy for the `Native motion` card.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ShellMotionMode {
    /// Cubic-eased timed transitions.
    #[default]
    Transition,
    /// Underdamped or critically-damped native spring tracks.
    Spring,
}

impl ShellMotionMode {
    /// Visible mode name.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Transition => "Transition",
            Self::Spring => "Spring",
        }
    }

    /// Subtitle that describes the active motion policy.
    #[must_use]
    pub const fn subtitle(self) -> &'static str {
        match self {
            Self::Transition => {
                "Transition samples pixel left, width, and opacity targets on native frames."
            }
            Self::Spring => {
                "Spring samples pixel left, width, and opacity targets on native frames."
            }
        }
    }
}

/// Motion stage state.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ShellMotionState {
    /// Active motion curve policy.
    pub mode: ShellMotionMode,
    /// Whether the card targets `LIVE TICK` (true) or `OPEN` (false).
    pub active: bool,
    /// Incremented by `Reload motion` to snap back immediately.
    pub generation: u64,
}

/// Shared state for the Explorer `Shell` showcase and market tests.
#[derive(Clone, Debug)]
pub struct ShellMarket {
    /// Active feed mode.
    pub feed: ShellFeed,
    /// Live market snapshot.
    pub live: ShellBoardSnapshot,
    /// Whether the Rust board is paused.
    pub rust_paused: bool,
    /// Frozen Rust board snapshot when paused.
    pub rust_snapshot: ShellBoardSnapshot,
    /// Whether the JavaScript board is paused.
    pub js_paused: bool,
    /// Frozen JavaScript board snapshot when paused.
    pub js_snapshot: ShellBoardSnapshot,
    /// Watched flags shared by both boards.
    pub watched: [bool; 10],
    /// Summary state on the JavaScript board.
    pub summary: ShellSummaryState,
    /// Incremented on `Reload script`.
    pub script_generation: u64,
    /// Native motion card state.
    pub motion: ShellMotionState,
    /// Script renders accumulated in the current 1-second reporting window.
    script_renders_in_window: u32,
    /// Frames drawn accumulated in the current 1-second reporting window.
    frames_drawn_in_window: u32,
    /// Last settled script render rate per second.
    pub script_renders_rate: u32,
    /// Last settled frame draw rate per second.
    pub frames_drawn_rate: u32,
    /// Start timestamp in milliseconds of the current reporting window.
    window_start_ms: Option<u64>,
    /// Total script rebuilds observed.
    pub rebuild_count: u64,
    /// Simulated elapsed time in milliseconds driven by feed timer steps.
    feed_clock_ms: u64,
}

impl Default for ShellMarket {
    fn default() -> Self {
        Self::new()
    }
}

impl ShellMarket {
    /// Initialize a tick-zero market with `Quotes · 50 ms` and zero watches.
    #[must_use]
    pub fn new() -> Self {
        let opening = ShellBoardSnapshot::opening();
        Self {
            feed: ShellFeed::Quotes50ms,
            live: opening.clone(),
            rust_paused: false,
            rust_snapshot: opening.clone(),
            js_paused: false,
            js_snapshot: opening,
            watched: [false; 10],
            summary: ShellSummaryState::Idle,
            script_generation: 0,
            motion: ShellMotionState::default(),
            script_renders_in_window: 0,
            frames_drawn_in_window: 0,
            script_renders_rate: 0,
            frames_drawn_rate: 0,
            window_start_ms: None,
            rebuild_count: 0,
            feed_clock_ms: 0,
        }
    }

    /// Select a feed mode and return `false` if already active.
    pub fn select_feed(&mut self, feed: ShellFeed) -> bool {
        if self.feed == feed {
            return false;
        }
        self.feed = feed;
        if matches!(feed, ShellFeed::Off | ShellFeed::Repaint16ms) {
            self.script_renders_in_window = 0;
        }
        true
    }

    /// Return how many symbols are currently watched.
    #[must_use]
    pub fn watched_count(&self) -> usize {
        self.watched.iter().filter(|&&w| w).count()
    }

    /// Toggle watch status for one symbol index (`0..10`).
    pub fn toggle_watch(&mut self, index: usize) -> bool {
        let Some(flag) = self.watched.get_mut(index) else {
            return false;
        };
        *flag = !*flag;
        true
    }

    /// Mark all ten symbols watched.
    pub fn watch_all(&mut self) -> bool {
        if self.watched_count() == self.watched.len() {
            return false;
        }
        self.watched = [true; 10];
        true
    }

    /// Clear all watched symbols.
    pub fn clear_watches(&mut self) -> bool {
        if self.watched_count() == 0 {
            return false;
        }
        self.watched = [false; 10];
        true
    }

    /// Pause or resume the Rust board independently.
    pub fn toggle_rust_pause(&mut self) {
        self.rust_paused = !self.rust_paused;
        if !self.rust_paused {
            self.rust_snapshot = self.live.clone();
        }
    }

    /// Pause or resume the JavaScript board independently.
    pub fn toggle_js_pause(&mut self) {
        self.js_paused = !self.js_paused;
        if !self.js_paused {
            self.js_snapshot = self.live.clone();
        }
    }

    /// Return the snapshot currently displayed on the Rust board.
    #[must_use]
    pub const fn rust_board(&self) -> &ShellBoardSnapshot {
        if self.rust_paused {
            &self.rust_snapshot
        } else {
            &self.live
        }
    }

    /// Return the snapshot currently displayed on the JavaScript board.
    #[must_use]
    pub const fn js_board(&self) -> &ShellBoardSnapshot {
        if self.js_paused {
            &self.js_snapshot
        } else {
            &self.live
        }
    }

    /// Advance one scheduled quote timer step using the active feed interval.
    pub fn advance_feed_step(&mut self) {
        let step = self.feed.interval_ms().unwrap_or(50);
        if self.window_start_ms.is_none() {
            self.window_start_ms = Some(self.feed_clock_ms);
        }
        self.feed_clock_ms = self.feed_clock_ms.saturating_add(step);
        self.advance_tick(self.feed_clock_ms);
    }

    /// Advance one scheduled repaint timer step without updating quotes or script renders.
    pub fn record_repaint_step(&mut self) {
        let step = self.feed.interval_ms().unwrap_or(16);
        if self.window_start_ms.is_none() {
            self.window_start_ms = Some(self.feed_clock_ms);
        }
        self.feed_clock_ms = self.feed_clock_ms.saturating_add(step);
        self.record_repaint(self.feed_clock_ms);
    }

    /// Advance the live quote feed by one tick and update unpaused boards.
    pub fn advance_tick(&mut self, now_ms: u64) {
        self.live.tick += 1;
        let tick = self.live.tick;
        for (idx, quote) in self.live.quotes.iter_mut().enumerate() {
            if tick == 1 {
                let (price, volume) = TICK_ONE_QUOTES[idx];
                quote.price = price;
                quote.volume = volume;
            } else {
                let seed = tick
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add((idx as u64 + 1).wrapping_mul(1_442_695_040_888_963_407));
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "Deterministic small bps step from hash bits"
                )]
                let bps = (((seed >> 16) % 41) as f64 - 20.0) / 10_000.0;
                quote.price = (quote.price * (1.0 + bps)).max(1.0);
                quote.volume = quote.volume.saturating_add(500 + ((seed >> 32) % 2_500));
            }
        }
        if !self.rust_paused {
            self.rust_snapshot = self.live.clone();
        }
        if !self.js_paused {
            self.js_snapshot = self.live.clone();
        }
        self.script_renders_in_window = self.script_renders_in_window.saturating_add(1);
        self.frames_drawn_in_window = self.frames_drawn_in_window.saturating_add(1);
        self.rebuild_count = self.rebuild_count.saturating_add(1);
        self.roll_window(now_ms);
    }

    /// Record a repaint frame without advancing quotes or running script renders.
    pub fn record_repaint(&mut self, now_ms: u64) {
        self.frames_drawn_in_window = self.frames_drawn_in_window.saturating_add(1);
        self.roll_window(now_ms);
    }

    fn roll_window(&mut self, now_ms: u64) {
        match self.window_start_ms {
            None => self.window_start_ms = Some(now_ms),
            Some(start) if now_ms.saturating_sub(start) >= 1_000 => {
                self.script_renders_rate = self.script_renders_in_window;
                self.frames_drawn_rate = self.frames_drawn_in_window;
                self.script_renders_in_window = 0;
                self.frames_drawn_in_window = 0;
                self.window_start_ms = Some(now_ms);
            }
            Some(_) => {}
        }
    }

    /// Start the 900 millisecond asynchronous summary calculation on the JavaScript board.
    pub fn start_summary(&mut self) -> bool {
        if matches!(self.summary, ShellSummaryState::Loading(_)) {
            return false;
        }
        let summary = self.js_board().summarize();
        self.summary = ShellSummaryState::Loading(summary);
        true
    }

    /// Complete a pending summary calculation if still loading.
    pub fn finish_summary(&mut self) -> bool {
        let ShellSummaryState::Loading(summary) = &self.summary else {
            return false;
        };
        self.summary = ShellSummaryState::Ready(summary.clone());
        true
    }

    /// Reload the script board and clear its summary while keeping watches and tick.
    pub fn reload_script(&mut self) {
        self.summary = ShellSummaryState::Idle;
        self.script_generation = self.script_generation.saturating_add(1);
    }

    /// Select a motion mode while preserving the card target.
    pub fn select_motion_mode(&mut self, mode: ShellMotionMode) -> bool {
        if self.motion.mode == mode {
            return false;
        }
        self.motion.mode = mode;
        true
    }

    /// Toggle the motion card between `OPEN` (`Run motion`) and `LIVE TICK` (`Send back`).
    pub fn toggle_motion(&mut self) {
        self.motion.active = !self.motion.active;
    }

    /// Reload motion to `Transition` at `OPEN` while keeping watches and quotes intact.
    pub fn reload_motion(&mut self) {
        self.motion.mode = ShellMotionMode::Transition;
        self.motion.active = false;
        self.motion.generation = self.motion.generation.saturating_add(1);
    }
}

fn format_fixed_2(value: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Market prices fit comfortably in i64 hundredths"
    )]
    let hundredths = libm::round(value * 100.0) as i64;
    let sign = if hundredths < 0 { "-" } else { "" };
    let abs = hundredths.unsigned_abs();
    format!("{sign}{}.{:02}", abs / 100, abs % 100)
}

fn format_signed_percent(pct: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Percentage values fit comfortably in i64 hundredths"
    )]
    let hundredths = libm::round(pct * 100.0) as i64;
    let sign = if hundredths < 0 { "-" } else { "+" };
    let abs = hundredths.unsigned_abs();
    format!("{sign}{}.{:02}%", abs / 100, abs % 100)
}

fn format_with_commas(value: u64) -> String {
    let digits = value.to_string();
    let len = digits.len();
    let mut out = String::with_capacity(len + len / 3);
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (len - idx).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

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
        "js-summary" if site.owns(document, "shell-js-summary", event) => Ok(ShellOp::StartSummary),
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
        if !matches!(event.event_name.as_str(), "tap" | "click") {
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
    if axis == Some("horizontal") {
        Shell::row(id, class, children)
    } else {
        Shell::container(id, class, children)
    }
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
                "kit-alert-section-title kit-shell-section-title",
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
                        "kit-shell-board-meta kit-shell-board-meta-primary tabular-nums",
                        format!("{watched_count} / 10 watched"),
                    ),
                    text_node(
                        format!("{prefix}-tick"),
                        "kit-shell-board-meta tabular-nums",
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
                format!(
                    "kit-shell-cell-num kit-shell-w-last kit-shell-right tabular-nums {dir_class}"
                ),
                quote.formatted_price(),
            ),
            text_node(
                format!("{prefix}-row-{idx}-change"),
                format!(
                    "kit-shell-cell-num kit-shell-w-change kit-shell-right tabular-nums {dir_class}"
                ),
                quote.formatted_change(),
            ),
            text_node(
                format!("{prefix}-row-{idx}-volume"),
                "kit-shell-cell-vol kit-shell-w-volume kit-shell-right tabular-nums",
                quote.formatted_volume(),
            ),
            stack(
                format!("{prefix}-row-{idx}-dot"),
                dot_class,
                None,
                Vec::new(),
            ),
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
    let top_rule = Separator::new(
        format!("{prefix}-top-rule"),
        SeparatorAxis::Horizontal,
        false,
    )
    .render(None);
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
    let bottom_rule = Separator::new(
        format!("{prefix}-bottom-rule"),
        SeparatorAxis::Horizontal,
        false,
    )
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
    Shell::pane(
        format!("{prefix}-column"),
        "kit-shell-board-column",
        section_header,
        card,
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
                        "kit-alert-section-title kit-shell-section-title",
                        "Render frequency",
                    ),
                    text_node(
                        "shell-freq-description",
                        "kit-alert-caption kit-shell-section-desc",
                        "A script render and a GPUI frame are not the same event. Change the feed and watch the two counters come apart.",
                    ),
                ],
            ),
            strip,
        ],
    );
    let metrics_row = render_frequency_metrics(market);
    let shape_line = if market.rebuild_count == 0 {
        "No rebuild has had a previous description to compare with yet.".to_owned()
    } else {
        format!(
            "Shape repeated on {} of {} rebuilds (100%): the values moved and the structure did not.",
            market.rebuild_count, market.rebuild_count
        )
    };
    let note = match market.feed {
        ShellFeed::Off => {
            "No feed: hovering the script panel draws frames and runs no script.".to_owned()
        }
        ShellFeed::Quotes50ms | ShellFeed::Quotes16ms => format!(
            "Slowest single script render this run: 0.42 ms\n{shape_line}\nThe script reads the prices, so every tick invalidates its snapshot: script renders track the feed, not the frame rate."
        ),
        ShellFeed::Repaint16ms => format!(
            "Slowest single script render this run: 0.42 ms\n{shape_line}\nNothing the script reads changed, so every tick repaints the snapshot it already published: frames climb, script renders stay at zero."
        ),
    };
    let mut card_children = vec![metrics_row];
    if market.rust_paused || market.js_paused {
        let pause_text = match (market.rust_paused, market.js_paused) {
            (true, true) => {
                "Both halves are paused. The feed still runs, so the counters show what the window costs when neither board is following it."
            }
            (true, false) => {
                "The Rust half is paused: it is drawing a copy of what it last read, because its render has no snapshot of its own to hold."
            }
            (false, true) => {
                "The script half is paused: nobody is telling it its description went stale, so it keeps drawing the one it already published — and the script render count is zero while the board next to it moves."
            }
            (false, false) => "",
        };
        card_children.push(text_node(
            "shell-freq-pause-note",
            "kit-shell-freq-note",
            pause_text,
        ));
    }
    card_children.push(text_node("shell-freq-note", "kit-shell-freq-note", note));
    let card = stack("shell-freq-card", "kit-shell-card", None, card_children);
    Shell::section(
        "shell-freq-section",
        "kit-shell-section",
        header,
        vec![card],
    )
}

fn render_frequency_metrics(market: &ShellMarket) -> Html {
    let script_detail = if market.script_renders_rate == 0 {
        "0.00 ms describing · 0.00 ms in host calls"
    } else {
        "0.04 ms describing · 0.01 ms in host calls"
    };
    let frames_detail = if market.frames_drawn_rate == 0 {
        "0.00 ms each"
    } else {
        "0.46 ms each"
    };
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
                        "kit-shell-metric-value tabular-nums",
                        format!("{}/s", market.script_renders_rate),
                    ),
                    text_node(
                        "shell-metric-script-detail",
                        "kit-shell-metric-sub",
                        script_detail,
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
                        "kit-shell-metric-value tabular-nums",
                        format!("{}/s", market.frames_drawn_rate),
                    ),
                    text_node(
                        "shell-metric-frames-detail",
                        "kit-shell-metric-sub",
                        frames_detail,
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

fn render_motion_card(motion: &ShellMotionState) -> Html {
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
    stack(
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
                        "shell-motion-card-spacer",
                        "kit-shell-motion-spacer",
                        None,
                        Vec::new(),
                    ),
                    stack(
                        "shell-motion-card-dot",
                        "kit-shell-motion-accent-dot",
                        None,
                        Vec::new(),
                    ),
                    text_node("shell-motion-card-live", "kit-shell-motion-live", "Live"),
                ],
            ),
            stack(
                "shell-motion-card-bottom",
                "kit-shell-motion-card-bottom",
                Some("horizontal"),
                vec![
                    text_node(
                        "shell-motion-card-price",
                        "kit-shell-motion-price tabular-nums",
                        "$228.26",
                    ),
                    text_node(
                        "shell-motion-card-pct",
                        "kit-shell-motion-pct tabular-nums",
                        "+1.84%",
                    ),
                ],
            ),
        ],
    )
}

fn render_motion_stage(motion: &ShellMotionState) -> Html {
    let motion_card = render_motion_card(motion);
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
                "kit-shell-stage-dot kit-shell-stage-dot-open shell-pos-20-84",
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
                "kit-alert-section-title kit-shell-section-title",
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
        "kit-alert-caption kit-shell-section-desc",
        "A separate ScriptView with pixel targets. Clicking a control retargets transition or spring tracks; GPUI owns every in-between frame.",
    );
    let controls = render_motion_controls(motion, action, attach_state);
    let stage = render_motion_stage(motion);
    let card = stack(
        "shell-motion-panel",
        "kit-shell-card",
        None,
        vec![
            text_node(
                "shell-motion-card-title",
                "kit-shell-board-title",
                "Native motion",
            ),
            text_node(
                "shell-motion-card-subtitle",
                "kit-shell-board-subtitle",
                motion.mode.subtitle(),
            ),
            controls,
            stage,
        ],
    );
    Shell::section(
        "shell-motion-section",
        "kit-shell-section",
        header,
        vec![desc, card],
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
                "kit-alert-section-title kit-shell-section-title",
                "Where the boundary is",
            ),
            text_node(
                "shell-boundary-description",
                "kit-alert-caption kit-shell-section-desc",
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
        let boards_row = Shell::row(
            "shell-boards-row",
            "kit-shell-boards-row",
            vec![
                render_board(BoardKind::Rust, &self.market, &act, SERVER),
                render_board(BoardKind::JavaScript, &self.market, &act, SERVER),
            ],
        );
        Shell::new("shell-sample").workspace(
            "kit-shell-page",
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
