//! Reusable market quote board, render-frequency, and motion state for `Shell`.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

/// Opening market symbols, company names, and initial prices.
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

/// Tick 1 exact quotes matching the Kit specification (`AAPL.US 214.46 +0.08% 1,408`,
/// `TSLA.US 249.55 -0.11% 77`, `META.US +0.00%` green, `MSFT.US +0.08%`, `avg +0.02%`).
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

/// Feed mode controlling quote updates and desktop repaints.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ShellFeed {
    /// Stop both quote updates and scheduled repaints.
    Off,
    /// Advance market quotes every 50 milliseconds.
    #[default]
    Quotes50ms,
    /// Advance market quotes every 16 milliseconds.
    Quotes16ms,
    /// Redraw every 16 milliseconds without updating quotes or running script renders.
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

/// Price direction relative to the opening price using the 0.0005 boundary.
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
        #[expect(
            clippy::cast_precision_loss,
            reason = "Quote count is always 10"
        )]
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
            self.leader_symbol, self.leader_pct, self.laggard_symbol, self.laggard_pct, self.avg_pct
        )
    }
}

/// Async summary lifecycle for the JavaScript board.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum ShellSummaryState {
    /// No active or completed summary.
    #[default]
    Idle,
    /// Waiting 900 ms before displaying the captured summary.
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
    /// Underdamped/critically-damped native spring tracks.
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

    /// Subtitle describing the active motion policy.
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

/// Shared state for the `Shell` gallery and headless market tests.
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

    /// Select a feed mode. Return `false` if already active.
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

    /// Begin the 900 ms asynchronous summary calculation on the JavaScript board.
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

    /// Reload the script board, clearing its summary while keeping watches and tick.
    pub fn reload_script(&mut self) {
        self.summary = ShellSummaryState::Idle;
        self.script_generation = self.script_generation.saturating_add(1);
    }

    /// Select a motion mode while preserving the card's current target.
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

    /// Reload motion to `Transition` at `OPEN`, keeping watches and quotes intact.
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
