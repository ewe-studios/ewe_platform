//! Define shared live `Shell` acceptance scenarios across Web, Android, and iOS.

use foundation_ui::stories::explorer::panels::shell_gallery::SHELL_OPENING_QUOTES;

use super::{
    live_dsl::{LiveShellSpec, Step},
    live_protocol::{Check, Input, LiveShellPanel},
};

pub(super) const THEME_TOGGLE_FLOW: &[Step] = &[
    Step {
        input: Input::Click("shell-feed-off"),
        checks: &[Check::IsDark(false), Check::Title("Shell")],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(true), Check::Title("Shell")],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(false), Check::Title("Shell")],
    },
];

pub(super) async fn run_all_sections_and_opening_structure<D: LiveShellPanel>(driver: &mut D) {
    let mut spec = LiveShellSpec::new(driver);
    spec.perform(Input::Click("shell-feed-off")).await;
    spec.verify_check(Check::Title("Shell")).await;
    spec.verify_check(Check::TextEquals("shell-rust-heading", "Rust"))
        .await;
    spec.verify_check(Check::TextEquals(
        "shell-js-heading",
        "JavaScript · gpui-shell",
    ))
    .await;
    spec.verify_check(Check::TextEquals("shell-freq-heading", "Render frequency"))
        .await;
    spec.verify_check(Check::TextEquals(
        "shell-motion-heading",
        "Native motion · gpui-shell",
    ))
    .await;
    spec.verify_check(Check::TextEquals(
        "shell-boundary-heading",
        "Where the boundary is",
    ))
    .await;
    spec.verify_check(Check::ElementHiddenOrAbsent("shell-activity"))
        .await;
    spec.verify_check(Check::ElementHiddenOrAbsent("shell-events"))
        .await;

    for (idx, &(symbol, company, _)) in SHELL_OPENING_QUOTES.iter().enumerate() {
        spec.verify_check(Check::TextEquals(rust_symbol_id(idx), symbol))
            .await;
        spec.verify_check(Check::TextEquals(rust_company_id(idx), company))
            .await;
        spec.verify_check(Check::TextEquals(js_symbol_id(idx), symbol))
            .await;
        spec.verify_check(Check::TextEquals(js_company_id(idx), company))
            .await;
    }
}

pub(super) async fn run_watchlist_sync_and_bulk_actions<D: LiveShellPanel>(driver: &mut D) {
    let mut spec = LiveShellSpec::new(driver);
    spec.perform(Input::Click("shell-feed-off")).await;

    spec.perform(Input::Click("shell-rust-row-0")).await;
    spec.verify_check(Check::TextEquals(
        "shell-rust-watched-count",
        "1 / 10 watched",
    ))
    .await;
    spec.verify_check(Check::TextEquals(
        "shell-js-watched-count",
        "1 / 10 watched",
    ))
    .await;
    spec.verify_check(Check::TextEquals(
        "shell-rust-footer-status",
        "1 / 10 watched",
    ))
    .await;

    spec.perform(Input::Click("shell-rust-watch-all")).await;
    spec.verify_check(Check::TextEquals(
        "shell-rust-watched-count",
        "10 / 10 watched",
    ))
    .await;
    spec.verify_check(Check::TextEquals(
        "shell-js-watched-count",
        "10 / 10 watched",
    ))
    .await;
    spec.verify_check(Check::Enabled("shell-rust-watch-all", false))
        .await;
    spec.verify_check(Check::Enabled("shell-js-watch-all", false))
        .await;
    spec.verify_check(Check::Enabled("shell-rust-clear", true))
        .await;

    spec.perform(Input::Click("shell-js-clear")).await;
    spec.verify_check(Check::TextEquals(
        "shell-rust-watched-count",
        "0 / 10 watched",
    ))
    .await;
    spec.verify_check(Check::TextEquals(
        "shell-js-watched-count",
        "0 / 10 watched",
    ))
    .await;
    spec.verify_check(Check::TextEquals(
        "shell-rust-footer-status",
        "Nothing on the watchlist",
    ))
    .await;
    spec.verify_check(Check::TextEquals(
        "shell-js-footer-status",
        "Nothing on the watchlist",
    ))
    .await;
    spec.verify_check(Check::Enabled("shell-rust-clear", false))
        .await;
    spec.verify_check(Check::Enabled("shell-js-clear", false))
        .await;
}

pub(super) async fn run_pause_resume_and_feed_modes<D: LiveShellPanel>(driver: &mut D) {
    let mut spec = LiveShellSpec::new(driver);
    spec.perform(Input::Click("shell-feed-off")).await;
    spec.verify_check(Check::TextEquals("shell-metric-feed-value", "Off"))
        .await;
    spec.verify_check(Check::TextEquals(
        "shell-metric-feed-detail",
        "nothing is driving the board",
    ))
    .await;
    spec.verify_check(Check::TextEquals(
        "shell-freq-note",
        "No feed: hovering the script panel draws frames and runs no script.",
    ))
    .await;

    spec.perform(Input::Click("shell-rust-pause")).await;
    spec.verify_check(Check::TextEquals("shell-rust-pause", "Resume"))
        .await;
    spec.verify_check(Check::TextEquals("shell-js-pause", "Pause"))
        .await;
    spec.verify_check(Check::TextEquals(
        "shell-rust-footer-status",
        "Paused · prices frozen",
    ))
    .await;
    spec.verify_check(Check::ElementVisible("shell-freq-pause-note"))
        .await;

    spec.perform(Input::Click("shell-rust-pause")).await;
    spec.verify_check(Check::TextEquals("shell-rust-pause", "Pause"))
        .await;
    spec.verify_check(Check::ElementHiddenOrAbsent("shell-freq-pause-note"))
        .await;

    spec.perform(Input::Click("shell-feed-repaint-16")).await;
    spec.verify_check(Check::TextEquals(
        "shell-metric-feed-value",
        "Repaint only · 16 ms",
    ))
    .await;
    spec.verify_check(Check::TextEquals(
        "shell-metric-feed-detail",
        "the view is redrawn every 16 ms",
    ))
    .await;

    spec.perform(Input::Click("shell-feed-quotes-16")).await;
    spec.verify_check(Check::TextEquals(
        "shell-metric-feed-value",
        "Quotes · 16 ms",
    ))
    .await;
    spec.verify_check(Check::TextEquals(
        "shell-metric-feed-detail",
        "every price moves every 16 ms",
    ))
    .await;

    spec.perform(Input::Click("shell-feed-off")).await;
}

pub(super) async fn run_native_motion_and_reload<D: LiveShellPanel>(driver: &mut D) {
    let mut spec = LiveShellSpec::new(driver);
    spec.perform(Input::Click("shell-feed-off")).await;
    spec.perform(Input::Click("shell-rust-row-0")).await;
    spec.perform(Input::Click("shell-motion-spring")).await;
    spec.verify_check(Check::TextEquals("shell-motion-spring", "Spring ✓"))
        .await;
    spec.verify_check(Check::TextEquals("shell-motion-transition", "Transition"))
        .await;
    spec.verify_check(Check::TextEquals("shell-motion-run", "Run motion"))
        .await;

    spec.perform(Input::Click("shell-motion-run")).await;
    spec.verify_check(Check::TextEquals("shell-motion-run", "Send back"))
        .await;

    spec.perform(Input::Click("shell-reload-motion")).await;
    spec.verify_check(Check::TextEquals("shell-motion-transition", "Transition ✓"))
        .await;
    spec.verify_check(Check::TextEquals("shell-motion-spring", "Spring"))
        .await;
    spec.verify_check(Check::TextEquals("shell-motion-run", "Run motion"))
        .await;
    spec.verify_check(Check::TextEquals(
        "shell-rust-watched-count",
        "1 / 10 watched",
    ))
    .await;
}

pub(super) async fn run_theme_toggle<D: LiveShellPanel>(driver: &mut D) {
    LiveShellSpec::new(driver)
        .run_steps(THEME_TOGGLE_FLOW)
        .await;
}

/// Enumerate every shared live `Shell` acceptance scenario.
#[derive(Clone, Copy, Debug)]
pub(super) enum Scenario {
    AllSectionsAndOpeningStructure,
    WatchlistSyncAndBulkActions,
    PauseResumeAndFeedModes,
    NativeMotionAndReload,
    ThemeToggle,
}

/// Execute one shared `Shell` scenario on `driver`.
pub(super) async fn run_scenario<D: LiveShellPanel>(driver: &mut D, scenario: Scenario) {
    match scenario {
        Scenario::AllSectionsAndOpeningStructure => {
            run_all_sections_and_opening_structure(driver).await;
        }
        Scenario::WatchlistSyncAndBulkActions => {
            run_watchlist_sync_and_bulk_actions(driver).await;
        }
        Scenario::PauseResumeAndFeedModes => run_pause_resume_and_feed_modes(driver).await,
        Scenario::NativeMotionAndReload => run_native_motion_and_reload(driver).await,
        Scenario::ThemeToggle => run_theme_toggle(driver).await,
    }
}

const fn rust_symbol_id(idx: usize) -> &'static str {
    match idx {
        0 => "shell-rust-row-0-symbol",
        1 => "shell-rust-row-1-symbol",
        2 => "shell-rust-row-2-symbol",
        3 => "shell-rust-row-3-symbol",
        4 => "shell-rust-row-4-symbol",
        5 => "shell-rust-row-5-symbol",
        6 => "shell-rust-row-6-symbol",
        7 => "shell-rust-row-7-symbol",
        8 => "shell-rust-row-8-symbol",
        9 => "shell-rust-row-9-symbol",
        _ => unreachable!(),
    }
}

const fn rust_company_id(idx: usize) -> &'static str {
    match idx {
        0 => "shell-rust-row-0-company",
        1 => "shell-rust-row-1-company",
        2 => "shell-rust-row-2-company",
        3 => "shell-rust-row-3-company",
        4 => "shell-rust-row-4-company",
        5 => "shell-rust-row-5-company",
        6 => "shell-rust-row-6-company",
        7 => "shell-rust-row-7-company",
        8 => "shell-rust-row-8-company",
        9 => "shell-rust-row-9-company",
        _ => unreachable!(),
    }
}

const fn js_symbol_id(idx: usize) -> &'static str {
    match idx {
        0 => "shell-js-row-0-symbol",
        1 => "shell-js-row-1-symbol",
        2 => "shell-js-row-2-symbol",
        3 => "shell-js-row-3-symbol",
        4 => "shell-js-row-4-symbol",
        5 => "shell-js-row-5-symbol",
        6 => "shell-js-row-6-symbol",
        7 => "shell-js-row-7-symbol",
        8 => "shell-js-row-8-symbol",
        9 => "shell-js-row-9-symbol",
        _ => unreachable!(),
    }
}

const fn js_company_id(idx: usize) -> &'static str {
    match idx {
        0 => "shell-js-row-0-company",
        1 => "shell-js-row-1-company",
        2 => "shell-js-row-2-company",
        3 => "shell-js-row-3-company",
        4 => "shell-js-row-4-company",
        5 => "shell-js-row-5-company",
        6 => "shell-js-row-6-company",
        7 => "shell-js-row-7-company",
        8 => "shell-js-row-8-company",
        9 => "shell-js-row-9-company",
        _ => unreachable!(),
    }
}
