//! Define the twelve Shimmer acceptance scenarios shared across desktop modes.

use super::{
    dsl::ShimmerSteps,
    protocol::{Input, ShimmerPanel},
};

pub(super) struct ShimmerSpec<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: ShimmerPanel> ShimmerSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open_shimmer(&mut self) {
        let mut s = ShimmerSteps::new(self.panel);
        s.open().await;
        s.act(Input::SetReducedMotion(false)).await;
        s.expect_text("shimmer-default-0", "Thinking…").await;
        s.expect_text("shimmer-default-1", "Searching the current project…")
            .await;

        let auto = s.sweep("shimmer-color-0").await.expect("Auto sweep");
        let primary = s.sweep("shimmer-color-1").await.expect("Primary sweep");
        let success = s.sweep("shimmer-color-2").await.expect("Success sweep");
        assert!(auto.color[2] > auto.color[0] && auto.color[2] > auto.color[1]);
        assert!(
            (primary.color[0] - primary.color[1]).abs() <= 0.02
                && (primary.color[1] - primary.color[2]).abs() <= 0.02
        );
        assert!(success.color[1] > success.color[0] && success.color[1] > success.color[2]);
    }

    pub(super) async fn four_seconds(&mut self) {
        let mut s = ShimmerSteps::new(self.panel);
        s.open().await;
        s.act(Input::SetReducedMotion(false)).await;
        let q0 = s.sweep("shimmer-duration-0").await.expect("Quick sweep");
        let b0 = s.bounds("shimmer-duration-0").await;
        let b1 = s.bounds("shimmer-duration-1").await;
        let b2 = s.bounds("shimmer-duration-2").await;

        s.act(Input::AdvanceMs(400)).await;
        let q1 = s
            .sweep("shimmer-duration-0")
            .await
            .expect("Quick sweep 400ms");
        let d2 = s
            .sweep("shimmer-duration-1")
            .await
            .expect("Default sweep 400ms");
        let r4 = s
            .sweep("shimmer-duration-2")
            .await
            .expect("Relaxed sweep 400ms");
        assert!(q1.bounds.left > q0.bounds.left);

        let frac_q = (q1.bounds.left - b0.left) / b0.width;
        let frac_d = (d2.bounds.left - b1.left) / b1.width;
        let frac_r = (r4.bounds.left - b2.left) / b2.width;
        assert!(frac_q > frac_d && frac_d > frac_r);
    }

    pub(super) async fn band_widths(&mut self) {
        let mut s = ShimmerSteps::new(self.panel);
        s.open().await;
        s.act(Input::SetReducedMotion(false)).await;
        s.act(Input::AdvanceMs(500)).await;
        let narrow = s.sweep("shimmer-spread-0").await.expect("Narrow sweep");
        let default = s.sweep("shimmer-spread-1").await.expect("Default sweep");
        let wide = s.sweep("shimmer-spread-2").await.expect("Wide sweep");
        let fixed = s.sweep("shimmer-spread-3").await.expect("Fixed sweep");
        assert!(
            narrow.bounds.width < default.bounds.width && default.bounds.width < wide.bounds.width
        );
        assert!((fixed.bounds.width - 96.0).abs() <= 2.0);
    }

    pub(super) async fn opposite_directions(&mut self) {
        let mut s = ShimmerSteps::new(self.panel);
        s.open().await;
        s.act(Input::SetReducedMotion(false)).await;
        let fwd_text_0 = s.bounds("shimmer-direction-0").await;
        let rev_text_0 = s.bounds("shimmer-direction-1").await;
        let fwd_0 = s.sweep("shimmer-direction-0").await.expect("Forward t0");
        let rev_0 = s.sweep("shimmer-direction-1").await.expect("Reverse t0");
        s.act(Input::AdvanceMs(500)).await;
        let fwd_1 = s.sweep("shimmer-direction-0").await.expect("Forward t1");
        let rev_1 = s.sweep("shimmer-direction-1").await.expect("Reverse t1");
        let fwd_text_1 = s.bounds("shimmer-direction-0").await;
        let rev_text_1 = s.bounds("shimmer-direction-1").await;
        assert!(fwd_1.bounds.left > fwd_0.bounds.left);
        assert!(rev_1.bounds.left < rev_0.bounds.left);
        assert!((fwd_text_0.left - fwd_text_1.left).abs() <= 0.5);
        assert!((rev_text_0.left - rev_text_1.left).abs() <= 0.5);
    }

    pub(super) async fn replay(&mut self) {
        let mut s = ShimmerSteps::new(self.panel);
        s.open().await;
        s.act(Input::SetReducedMotion(false)).await;
        assert!(s.sweep("shimmer-play-once-label").await.is_none());
        s.act(Input::Replay).await;
        let s0 = s
            .sweep("shimmer-play-once-label")
            .await
            .expect("Replay starts sweep");
        s.act(Input::AdvanceMs(400)).await;
        let s1 = s
            .sweep("shimmer-play-once-label")
            .await
            .expect("Replay advances");
        assert!(s1.bounds.left > s0.bounds.left);
    }

    pub(super) async fn narrow_window(&mut self) {
        let mut s = ShimmerSteps::new(self.panel);
        s.open().await;
        let compact_before = s.bounds("shimmer-typography-compact").await;
        let prominent_before = s.bounds("shimmer-typography-prominent").await;
        s.act(Input::Resize(640.0, 1400.0)).await;
        let compact_after = s.bounds("shimmer-typography-compact").await;
        let prominent_after = s.bounds("shimmer-typography-prominent").await;
        let wrapped = s.bounds("shimmer-typography-long").await;
        assert!((compact_before.height - compact_after.height).abs() <= 1.0);
        assert!((prominent_before.height - prominent_after.height).abs() <= 1.0);
        assert!(wrapped.height > compact_after.height);
        s.expect_text("shimmer-marker-text", "Generating an answer…")
            .await;
        s.expect_text("shimmer-attachment-title", "meeting-transcript.pdf")
            .await;
        s.expect_text(
            "shimmer-attachment-subtitle",
            "Extracting key discussion points",
        )
        .await;
    }

    pub(super) async fn headings(&mut self) {
        let mut s = ShimmerSteps::new(self.panel);
        s.open().await;
        s.expect_text(
            "panel-description",
            "Reusable, theme-aware text loading effects with composable timing and appearance.",
        )
        .await;
        let pairs = [
            (
                "shimmer-default",
                "Default",
                "A readable, theme-aware highlight crosses the existing text.",
            ),
            (
                "shimmer-color",
                "Color",
                "Highlight colors come from semantic theme roles.",
            ),
            (
                "shimmer-duration",
                "Duration",
                "Each duration controls one complete sweep.",
            ),
            (
                "shimmer-spread",
                "Spread",
                "Spread is a relative or absolute highlight half-width.",
            ),
            (
                "shimmer-direction",
                "Direction",
                "Reverse changes movement without replacing text or layout.",
            ),
            (
                "shimmer-play-once",
                "Play once",
                "A stable explicit identity controls one-shot playback and replay.",
            ),
            (
                "shimmer-reusable",
                "Reusable style",
                "One ShimmerStyle can be shared by independent status labels.",
            ),
            (
                "shimmer-typography",
                "Typography and wrapping",
                "Text inherits typography, color, and the surrounding layout.",
            ),
            (
                "shimmer-marker",
                "Marker",
                "Marker applies the same reusable style to its text content.",
            ),
            (
                "shimmer-attachment",
                "Attachment",
                "An uploading or processing title can share its loading style.",
            ),
        ];
        for (id, heading, description) in pairs {
            s.expect_text(&format!("{id}-heading"), heading).await;
            s.expect_text(&format!("{id}-description"), description)
                .await;
        }
    }

    pub(super) async fn shared_style(&mut self) {
        let mut s = ShimmerSteps::new(self.panel);
        s.open().await;
        s.act(Input::SetReducedMotion(false)).await;
        for id in [
            "shimmer-reusable-0",
            "shimmer-reusable-1",
            "shimmer-marker-text",
            "shimmer-attachment-title",
        ] {
            let box_rect = s.bounds(id).await;
            let sweep = s
                .sweep(id)
                .await
                .unwrap_or_else(|| panic!("Shared sweep on {id}"));
            let ratio = sweep.bounds.width / box_rect.width;
            assert!((ratio - 0.42).abs() <= 0.03, "Ratio {ratio} on {id}");
            assert!(
                (sweep.color[0] - sweep.color[1]).abs() <= 0.02
                    && (sweep.color[1] - sweep.color[2]).abs() <= 0.02,
                "Primary highlight on {id}"
            );
        }
        assert!(s.sweep("shimmer-attachment-subtitle").await.is_none());
    }

    pub(super) async fn independent_replay(&mut self) {
        let mut s = ShimmerSteps::new(self.panel);
        s.open().await;
        s.act(Input::SetReducedMotion(false)).await;
        let first_before = s
            .sweep("shimmer-reusable-0")
            .await
            .expect("Reusable first initial");
        s.act(Input::Replay).await;
        let once_start = s
            .sweep("shimmer-play-once-label")
            .await
            .expect("One-shot starts on Replay");
        s.act(Input::AdvanceMs(400)).await;
        let once_mid = s
            .sweep("shimmer-play-once-label")
            .await
            .expect("One-shot moves");
        let first_mid = s
            .sweep("shimmer-reusable-0")
            .await
            .expect("Reusable first advances");
        assert!(once_mid.bounds.left > once_start.bounds.left);
        assert!(first_mid.bounds.left > first_before.bounds.left);

        s.act(Input::AdvanceMs(2000)).await;
        s.act(Input::Replay).await;
        let once_restarted = s
            .sweep("shimmer-play-once-label")
            .await
            .expect("One-shot restarts on second Replay");
        assert!(once_restarted.bounds.left < once_mid.bounds.left);
        assert!(s.sweep("shimmer-reusable-1").await.is_some());
    }

    pub(super) async fn ordered_labels(&mut self) {
        let mut s = ShimmerSteps::new(self.panel);
        s.open().await;
        let expected = [
            ("shimmer-default-0", "Thinking…"),
            ("shimmer-default-1", "Searching the current project…"),
            ("shimmer-color-0", "Automatic theme-aware highlight"),
            ("shimmer-color-1", "Primary highlight"),
            ("shimmer-color-2", "Success highlight"),
            ("shimmer-duration-0", "Quick sweep · 1 second"),
            ("shimmer-duration-1", "Default sweep · 2 seconds"),
            ("shimmer-duration-2", "Relaxed sweep · 4 seconds"),
            ("shimmer-spread-0", "Narrow highlight · 0.12"),
            ("shimmer-spread-1", "Default highlight · 0.30"),
            ("shimmer-spread-2", "Wide highlight · 0.60"),
            ("shimmer-spread-3", "Fixed highlight · 48px"),
            ("shimmer-direction-0", "Forward · left to right"),
            ("shimmer-direction-1", "Reverse · right to left"),
            (
                "shimmer-play-once-label",
                "A single sweep completes and then stops",
            ),
            ("shimmer-replay", "Replay"),
            ("shimmer-reusable-0", "Analyzing source files…"),
            ("shimmer-reusable-1", "Preparing a response…"),
            ("shimmer-typography-compact", "Compact supporting status"),
            ("shimmer-typography-prominent", "Prominent status"),
            (
                "shimmer-typography-long",
                "Long loading messages remain readable as the surrounding region becomes narrower.",
            ),
            ("shimmer-marker-text", "Generating an answer…"),
            ("shimmer-attachment-title", "meeting-transcript.pdf"),
            (
                "shimmer-attachment-subtitle",
                "Extracting key discussion points",
            ),
        ];
        let mut previous_top = f32::NEG_INFINITY;
        for (id, label) in expected {
            s.expect_text(id, label).await;
            let box_rect = s.bounds(id).await;
            assert!(box_rect.top >= previous_top, "Order for {id}");
            previous_top = box_rect.top;
        }
        assert!(!s.has_node("shimmer-motion").await);
    }

    pub(super) async fn typography(&mut self) {
        let mut s = ShimmerSteps::new(self.panel);
        s.open().await;
        let compact = s.bounds("shimmer-typography-compact").await;
        let prominent = s.bounds("shimmer-typography-prominent").await;
        let wrap_box = s.bounds("shimmer-typography-wrap-box").await;
        assert!(prominent.height > compact.height);
        assert!((wrap_box.width - 384.0).abs() <= 1.0);
    }

    pub(super) async fn reduced_motion(&mut self) {
        let mut s = ShimmerSteps::new(self.panel);
        s.open().await;
        s.act(Input::SetReducedMotion(true)).await;
        s.act(Input::Replay).await;
        s.act(Input::AdvanceMs(400)).await;
        assert!(s.sweep("shimmer-default-0").await.is_none());
        assert!(s.sweep("shimmer-play-once-label").await.is_none());
        s.expect_text("shimmer-default-0", "Thinking…").await;
        s.expect_text("shimmer-default-1", "Searching the current project…")
            .await;
    }
}
