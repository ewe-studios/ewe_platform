//! Verify all 15 `Shell` acceptance scenarios against the Kit specification.

use super::{dsl::ShellSteps, protocol::ShellPanel};
use foundation_ui::stories::explorer::panels::shell_gallery::SHELL_OPENING_QUOTES;

pub(super) struct ShellSpec<'a, P> {
    steps: ShellSteps<'a, P>,
}

impl<'a, P: ShellPanel> ShellSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self {
            steps: ShellSteps::new(panel),
        }
    }

    pub(super) async fn open_shell(&mut self) {
        self.steps.open().await;
        self.steps.expect_text("shell-rust-heading", "Rust").await;
        self.steps
            .expect_text("shell-js-heading", "JavaScript · gpui-shell")
            .await;
        self.steps.expect_text("shell-rust-tick", "tick 0").await;
        self.steps.expect_text("shell-js-tick", "tick 0").await;
        self.steps
            .expect_selected("shell-feed-quotes-50", true)
            .await;
        self.steps
            .expect_text("shell-freq-heading", "Render frequency")
            .await;
        self.steps
            .expect_text("shell-motion-heading", "Native motion · gpui-shell")
            .await;
        self.steps
            .expect_text("shell-boundary-heading", "Where the boundary is")
            .await;
        let freq = self.steps.bounds("shell-freq-heading").await;
        let motion = self.steps.bounds("shell-motion-heading").await;
        let boundary = self.steps.bounds("shell-boundary-heading").await;
        assert!(freq.top < motion.top && motion.top < boundary.top);
        assert!(!self.steps.has_node("shell-activity").await);
        assert!(!self.steps.has_node("shell-events").await);
    }

    pub(super) async fn read_the_company_and_symbol_pairs(&mut self) {
        self.steps.open().await;
        for (idx, &(symbol, company, _)) in SHELL_OPENING_QUOTES.iter().enumerate() {
            self.steps
                .expect_text(&format!("shell-rust-row-{idx}-symbol"), symbol)
                .await;
            self.steps
                .expect_text(&format!("shell-rust-row-{idx}-company"), company)
                .await;
            self.steps
                .expect_text(&format!("shell-js-row-{idx}-symbol"), symbol)
                .await;
            self.steps
                .expect_text(&format!("shell-js-row-{idx}-company"), company)
                .await;
        }
    }

    pub(super) async fn compare_each_quote(&mut self) {
        self.steps.open().await;
        self.steps.advance_ms(55).await;
        self.steps.expect_text("shell-rust-tick", "tick 1").await;
        self.steps.expect_text("shell-js-tick", "tick 1").await;
        self.steps
            .expect_text("shell-rust-row-0-last", "214.46")
            .await;
        self.steps
            .expect_text("shell-rust-row-0-change", "+0.08%")
            .await;
        self.steps
            .expect_text("shell-rust-row-0-volume", "1,408")
            .await;
        self.steps
            .expect_text("shell-rust-row-3-last", "249.55")
            .await;
        self.steps
            .expect_text("shell-rust-row-3-change", "-0.11%")
            .await;
        self.steps
            .expect_text("shell-rust-row-3-volume", "77")
            .await;
        assert!(!self.steps.has_node("shell-rust-col-amount").await);

        let aapl_color = self.steps.text_color("shell-rust-row-0-change").await;
        let meta_color = self.steps.text_color("shell-rust-row-6-change").await;
        assert!(aapl_color.is_some());
        assert_eq!(
            meta_color, aapl_color,
            "META.US +0.00% stays green on tick 1"
        );

        for idx in 0..SHELL_OPENING_QUOTES.len() {
            let r_last = self.steps.text(&format!("shell-rust-row-{idx}-last")).await;
            let j_last = self.steps.text(&format!("shell-js-row-{idx}-last")).await;
            let r_chg = self
                .steps
                .text(&format!("shell-rust-row-{idx}-change"))
                .await;
            let j_chg = self.steps.text(&format!("shell-js-row-{idx}-change")).await;
            let r_vol = self
                .steps
                .text(&format!("shell-rust-row-{idx}-volume"))
                .await;
            let j_vol = self.steps.text(&format!("shell-js-row-{idx}-volume")).await;
            assert_eq!(r_last, j_last);
            assert_eq!(r_chg, j_chg);
            assert_eq!(r_vol, j_vol);
        }
    }

    pub(super) async fn watch_apple(&mut self) {
        self.steps.open().await;
        self.steps.click("shell-rust-row-0").await;
        self.steps
            .expect_text("shell-rust-watched-count", "1 / 10 watched")
            .await;
        self.steps
            .expect_text("shell-js-watched-count", "1 / 10 watched")
            .await;
        self.steps
            .expect_text("shell-rust-footer-status", "1 / 10 watched")
            .await;
        assert!(self.steps.has_node("shell-rust-row-0-dot").await);
        assert!(self.steps.has_node("shell-js-row-0-dot").await);
    }

    pub(super) async fn choose_watch_all(&mut self) {
        self.steps.open().await;
        self.steps.click("shell-rust-row-0").await;
        self.steps.click("shell-rust-watch-all").await;
        self.steps
            .expect_text("shell-rust-watched-count", "10 / 10 watched")
            .await;
        self.steps
            .expect_text("shell-js-watched-count", "10 / 10 watched")
            .await;
        self.steps
            .expect_enabled("shell-rust-watch-all", false)
            .await;
        self.steps.expect_enabled("shell-js-watch-all", false).await;
        self.steps.expect_enabled("shell-rust-clear", true).await;
    }

    pub(super) async fn choose_clear(&mut self) {
        self.steps.open().await;
        self.steps.click("shell-rust-watch-all").await;
        self.steps.click("shell-js-clear").await;
        self.steps
            .expect_text("shell-rust-watched-count", "0 / 10 watched")
            .await;
        self.steps
            .expect_text("shell-js-watched-count", "0 / 10 watched")
            .await;
        self.steps
            .expect_text("shell-rust-footer-status", "Nothing on the watchlist")
            .await;
        self.steps
            .expect_text("shell-js-footer-status", "Nothing on the watchlist")
            .await;
        self.steps.expect_enabled("shell-rust-clear", false).await;
        self.steps.expect_enabled("shell-js-clear", false).await;
    }

    pub(super) async fn pause_the_board(&mut self) {
        self.steps.open().await;
        self.steps.click("shell-rust-pause").await;
        self.steps.expect_text("shell-rust-pause", "Resume").await;
        self.steps.expect_text("shell-js-pause", "Pause").await;
        self.steps.advance_steps(2, 55).await;
        self.steps.expect_text("shell-rust-tick", "tick 0").await;
        self.steps
            .expect_text("shell-rust-row-0-last", "214.29")
            .await;
        let js_tick = self.steps.text("shell-js-tick").await;
        assert_ne!(js_tick, "tick 0");
    }

    pub(super) async fn choose_resume(&mut self) {
        self.steps.open().await;
        self.steps.click("shell-rust-pause").await;
        self.steps.advance_steps(2, 55).await;
        self.steps.click("shell-rust-pause").await;
        self.steps.expect_text("shell-rust-pause", "Pause").await;
        let js_tick = self.steps.text("shell-js-tick").await;
        self.steps.expect_text("shell-rust-tick", &js_tick).await;
        let js_price = self.steps.text("shell-js-row-0-last").await;
        self.steps
            .expect_text("shell-rust-row-0-last", &js_price)
            .await;
    }

    pub(super) async fn choose_off(&mut self) {
        self.steps.open().await;
        self.steps.advance_ms(55).await;
        self.steps.click("shell-feed-off").await;
        let frozen_tick = self.steps.text("shell-rust-tick").await;
        let frozen_price = self.steps.text("shell-rust-row-0-last").await;
        self.steps.advance_steps(3, 60).await;
        self.steps
            .expect_text("shell-rust-tick", &frozen_tick)
            .await;
        self.steps
            .expect_text("shell-rust-row-0-last", &frozen_price)
            .await;
        self.steps
            .expect_text("shell-metric-feed-detail", "nothing is driving the board")
            .await;
        self.steps
            .expect_text(
                "shell-freq-note",
                "No feed: hovering the script panel draws frames and runs no script.",
            )
            .await;
    }

    pub(super) async fn choose_repaint_only_at_16_milliseconds(&mut self) {
        self.steps.open().await;
        self.steps.click("shell-feed-off").await;
        let tick = self.steps.text("shell-rust-tick").await;
        let price = self.steps.text("shell-rust-row-0-last").await;
        self.steps.click("shell-feed-repaint-16").await;
        self.steps.advance_steps(68, 17).await;
        self.steps.expect_text("shell-rust-tick", &tick).await;
        self.steps
            .expect_text("shell-rust-row-0-last", &price)
            .await;
        let frames = self.steps.text("shell-metric-frames-rate").await;
        assert_ne!(frames, "0/s");
    }

    pub(super) async fn choose_quotes_at_16_milliseconds(&mut self) {
        self.steps.open().await;
        self.steps.click("shell-feed-repaint-16").await;
        let tick_before = self.steps.text("shell-rust-tick").await;
        self.steps.click("shell-feed-quotes-16").await;
        self.steps
            .expect_selected("shell-feed-quotes-16", true)
            .await;
        self.steps
            .expect_selected("shell-feed-repaint-16", false)
            .await;
        self.steps.advance_ms(20).await;
        let tick_after = self.steps.text("shell-rust-tick").await;
        assert_ne!(tick_after, tick_before);
        self.steps.click("shell-feed-quotes-16").await;
        assert!(self.steps.has_node("shell-rust-card").await);
        assert!(self.steps.has_node("shell-js-card").await);
    }

    pub(super) async fn reload_script(&mut self) {
        self.steps.open().await;
        self.steps.click("shell-rust-row-0").await;
        self.steps.advance_ms(55).await;
        self.steps.click("shell-feed-off").await;
        self.steps.expect_text("shell-rust-tick", "tick 1").await;
        self.steps.click("shell-js-summary").await;
        self.steps.advance_ms(950).await;
        self.steps
            .expect_text(
                "shell-js-footer-status",
                "MSFT.US +0.08% · TSLA.US -0.11% · avg +0.02%",
            )
            .await;
        self.steps.click("shell-reload-script").await;
        self.steps
            .expect_text("shell-js-footer-status", "1 / 10 watched")
            .await;
        self.steps.expect_text("shell-rust-tick", "tick 1").await;
        self.steps.expect_text("shell-js-tick", "tick 1").await;
        self.steps
            .expect_text("shell-rust-watched-count", "1 / 10 watched")
            .await;
    }

    pub(super) async fn reload_motion(&mut self) {
        self.steps.open().await;
        self.steps.click("shell-rust-row-0").await;
        self.steps.click("shell-motion-spring").await;
        self.steps.click("shell-motion-run").await;
        self.steps.advance_ms(500).await;
        let stage = self.steps.bounds("shell-motion-stage").await;
        let moved = self.steps.bounds("shell-motion-card").await;
        assert!(moved.left > stage.left + 120.0);

        self.steps.click("shell-reload-motion").await;
        self.steps
            .expect_text("shell-motion-transition", "Transition ✓")
            .await;
        self.steps
            .expect_text("shell-motion-spring", "Spring")
            .await;
        self.steps
            .expect_text("shell-motion-run", "Run motion")
            .await;
        let reset = self.steps.bounds("shell-motion-card").await;
        assert!((reset.left - (stage.left + 20.0)).abs() <= 4.0);
        assert!((reset.width - 132.0).abs() <= 4.0);
        self.steps
            .expect_text("shell-rust-watched-count", "1 / 10 watched")
            .await;
    }

    pub(super) async fn change_the_motion_mode(&mut self) {
        self.steps.open().await;
        self.steps.click("shell-motion-spring").await;
        self.steps
            .expect_text("shell-motion-spring", "Spring ✓")
            .await;
        self.steps
            .expect_text("shell-motion-transition", "Transition")
            .await;
        self.steps
            .expect_text("shell-motion-run", "Run motion")
            .await;
        self.steps
            .expect_selected("shell-feed-quotes-50", true)
            .await;
    }

    pub(super) async fn read_settled_repaint_counters(&mut self) {
        self.steps.open().await;
        self.steps.click("shell-feed-repaint-16").await;
        self.steps.advance_steps(68, 17).await;
        self.steps
            .expect_text("shell-metric-script-rate", "0/s")
            .await;
        let frames = self.steps.text("shell-metric-frames-rate").await;
        assert_ne!(frames, "0/s");
        self.steps
            .expect_text(
                "shell-metric-feed-detail",
                "the view is redrawn every 16 ms",
            )
            .await;
    }
}
