//! Verify all `Marker` acceptance scenarios against the Kit specification.

use super::{dsl::MarkerSteps, protocol::MarkerPanel};

pub(super) struct MarkerSpec<'a, P> {
    steps: MarkerSteps<'a, P>,
}

impl<'a, P: MarkerPanel> MarkerSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self {
            steps: MarkerSteps::new(panel),
        }
    }

    pub(super) async fn open_marker(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_text("marker-variants-plain-text", "Plain status update")
            .await;
        self.steps
            .expect_text("marker-variants-separator-text", "Earlier messages")
            .await;
        assert!(
            self.steps
                .has_node("marker-variants-separator-line-before")
                .await
        );
        assert!(
            self.steps
                .has_node("marker-variants-separator-line-after")
                .await
        );
        self.steps
            .expect_text("marker-variants-border-text", "Unread messages")
            .await;

        self.steps
            .expect_text("marker-align-leading-text", "Leading by default")
            .await;
        self.steps
            .expect_text(
                "marker-align-encrypted-text",
                "Messages are end-to-end encrypted",
            )
            .await;
        self.steps
            .expect_text("marker-align-failed-text", "The message could not be sent.")
            .await;
        self.steps.expect_text("marker-retry-send", "Retry").await;

        let leading = self.steps.bounds("marker-align-leading-text").await;
        let delivered = self.steps.bounds("marker-align-delivered-text").await;
        let today = self.steps.bounds("marker-align-today-text").await;
        assert!(delivered.left > leading.left + 200.0);
        assert!(today.left > leading.left + 200.0);
        assert!(self.steps.has_node("marker-align-today-line-before").await);
        assert!(!self.steps.has_node("marker-align-today-line-after").await);

        let stopped = self.steps.bounds("marker-align-stopped-text").await;
        assert!(stopped.height > 28.0, "Long alignment notice wraps");
        let encrypted = self.steps.bounds("marker-align-encrypted-text").await;
        let failed = self.steps.bounds("marker-align-failed-text").await;
        assert!(encrypted.top < stopped.top && stopped.top < failed.top);
    }

    pub(super) async fn read_the_four_states(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_text("marker-status-online-text", "Online")
            .await;
        self.steps
            .expect_icon_suffix("marker-status-online-icon", "circle-check.svg")
            .await;
        self.steps
            .expect_color("marker-status-online-text", "#22c55e")
            .await;

        self.steps
            .expect_text("marker-status-typing-text", "Alice is typing…")
            .await;
        assert!(self.steps.has_node("marker-status-typing-spinner").await);
        self.steps
            .expect_color("marker-status-typing-text", "#737373")
            .await;

        self.steps
            .expect_text("marker-status-unread-text", "Unread notifications")
            .await;
        self.steps
            .expect_icon_suffix("marker-status-unread-icon", "bell.svg")
            .await;
        self.steps
            .expect_color("marker-status-unread-text", "#737373")
            .await;

        self.steps
            .expect_text(
                "marker-status-failed-text",
                "Message could not be delivered",
            )
            .await;
        self.steps
            .expect_icon_suffix("marker-status-failed-icon", "info.svg")
            .await;
        self.steps
            .expect_color("marker-status-failed-text", "#ef4444")
            .await;

        let r1 = self.steps.bounds("marker-status-online").await;
        let r2 = self.steps.bounds("marker-status-typing").await;
        let r3 = self.steps.bounds("marker-status-unread").await;
        let r4 = self.steps.bounds("marker-status-failed").await;
        assert!(((r2.center_y() - r1.center_y()) - 33.0).abs() <= 2.0);
        assert!(((r3.center_y() - r2.center_y()) - 33.0).abs() <= 2.0);
        assert!(((r4.center_y() - r3.center_y()) - 33.0).abs() <= 2.0);
    }

    pub(super) async fn compare_with_icon(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_text("marker-icon-updated-text", "Conversation details updated")
            .await;
        self.steps
            .expect_icon_suffix("marker-icon-updated-icon", "info.svg")
            .await;
        self.steps
            .expect_text("marker-icon-pinned-text", "Pinned for your team")
            .await;
        self.steps
            .expect_icon_suffix("marker-icon-pinned-icon", "star.svg")
            .await;
        self.steps
            .expect_text("marker-icon-none-text", "No icon is required")
            .await;
        assert!(!self.steps.has_node("marker-icon-none-icon").await);
    }

    pub(super) async fn compare_loading_indicators(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_text(
                "marker-loading-spinner-text",
                "shadcn/ui · Loading messages…",
            )
            .await;
        assert!(self.steps.has_node("marker-loading-spinner-glyph").await);
        self.steps
            .expect_text("marker-loading-thinking-text", "ChatGPT · Thinking")
            .await;
        let thinking_0 = self
            .steps
            .sweep("marker-loading-thinking-text")
            .await
            .expect("Thinking shimmer sweep");
        self.steps
            .expect_text("marker-loading-exploring-text", "正在探索 4 个文件…")
            .await;
        self.steps
            .expect_icon_suffix("marker-loading-exploring-icon", "info.svg")
            .await;
        let custom_0 = self
            .steps
            .sweep("marker-loading-custom-text")
            .await
            .expect("Custom shimmer sweep");
        assert!(custom_0.color[0] < 0.15 && custom_0.color[1] < 0.15);

        self.steps.advance_ms(300).await;
        let thinking_1 = self
            .steps
            .sweep("marker-loading-thinking-text")
            .await
            .expect("Thinking shimmer advances");
        let custom_1 = self
            .steps
            .sweep("marker-loading-custom-text")
            .await
            .expect("Custom shimmer advances");
        assert!(thinking_1.bounds.left > thinking_0.bounds.left);
        assert!(custom_1.bounds.left < custom_0.bounds.left);

        let custom_b = self.steps.bounds("marker-loading-custom-text").await;
        let reusable_b = self.steps.bounds("marker-loading-reusable").await;
        assert!(custom_b.top < reusable_b.top);
    }

    pub(super) async fn compare_sweeps(&mut self) {
        self.steps.open().await;
        let faster_0 = self
            .steps
            .sweep("marker-shimmer-faster-text")
            .await
            .expect("Faster sweep");
        let wider_0 = self
            .steps
            .sweep("marker-shimmer-wider-text")
            .await
            .expect("Wider sweep");
        let reverse_0 = self
            .steps
            .sweep("marker-shimmer-reverse-text")
            .await
            .expect("Reverse sweep");
        let primary = self
            .steps
            .sweep("marker-shimmer-primary-text")
            .await
            .expect("Primary sweep");
        assert!(primary.color[0] < 0.15 && primary.color[2] < 0.15);

        let wider_box = self.steps.bounds("marker-shimmer-wider-text").await;
        let faster_box = self.steps.bounds("marker-shimmer-faster-text").await;
        let wider_frac = wider_0.bounds.width / wider_box.width;
        let faster_frac = faster_0.bounds.width / faster_box.width;
        assert!((wider_frac - 0.55).abs() <= 0.05);
        assert!((faster_frac - 0.30).abs() <= 0.05);

        self.steps.advance_ms(300).await;
        let faster_1 = self
            .steps
            .sweep("marker-shimmer-faster-text")
            .await
            .expect("Faster advances");
        let wider_1 = self
            .steps
            .sweep("marker-shimmer-wider-text")
            .await
            .expect("Wider advances");
        let reverse_1 = self
            .steps
            .sweep("marker-shimmer-reverse-text")
            .await
            .expect("Reverse advances");
        let faster_delta = (faster_1.bounds.left - faster_0.bounds.left) / faster_box.width;
        let wider_delta = (wider_1.bounds.left - wider_0.bounds.left) / wider_box.width;
        assert!(faster_delta > wider_delta);
        assert!(reverse_1.bounds.left < reverse_0.bounds.left);
    }

    pub(super) async fn continue_observing_playback(&mut self) {
        self.steps.open().await;
        self.steps.advance_ms(2200).await;
        let once_0 = self
            .steps
            .sweep("marker-shimmer-once-text")
            .await
            .expect("One-time sweep at rest");
        assert!(self
            .steps
            .sweep("marker-shimmer-disabled-text")
            .await
            .is_none());
        let repeat_0 = self
            .steps
            .sweep("marker-shimmer-faster-text")
            .await
            .expect("Repeating sweep");

        self.steps.advance_ms(250).await;
        let once_1 = self
            .steps
            .sweep("marker-shimmer-once-text")
            .await
            .expect("One-time stays still");
        assert!(self
            .steps
            .sweep("marker-shimmer-disabled-text")
            .await
            .is_none());
        let repeat_1 = self
            .steps
            .sweep("marker-shimmer-faster-text")
            .await
            .expect("Repeating keeps moving");
        assert!((once_1.bounds.left - once_0.bounds.left).abs() <= 0.1);
        assert!((repeat_1.bounds.left - repeat_0.bounds.left).abs() > 1.0);
    }

    pub(super) async fn read_separator_and_border(&mut self) {
        self.steps.open().await;
        let today_before = self.steps.bounds("marker-sep-today-line-before").await;
        let today_after = self.steps.bounds("marker-sep-today-line-after").await;
        assert!((today_before.width - today_after.width).abs() <= 2.0);
        assert!(today_before.right() < today_after.left);

        self.steps
            .expect_text("marker-sep-pinned-text", "Pinned messages")
            .await;
        self.steps
            .expect_icon_suffix("marker-sep-pinned-icon", "star.svg")
            .await;
        assert!(self.steps.has_node("marker-sep-pinned-line-before").await);
        assert!(self.steps.has_node("marker-sep-pinned-line-after").await);

        self.steps
            .expect_text("marker-border-unread-text", "3 unread messages")
            .await;
        self.steps
            .expect_icon_suffix("marker-border-unread-icon", "info.svg")
            .await;
        self.steps
            .expect_text(
                "marker-border-replies-text",
                "New replies since your last visit",
            )
            .await;
        assert!(
            !self
                .steps
                .has_node("marker-border-replies-line-before")
                .await
        );
        assert!(
            !self
                .steps
                .has_node("marker-border-replies-line-after")
                .await
        );
    }

    pub(super) async fn read_links_and_buttons(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_icon_suffix("marker-links-doc-icon", "info.svg")
            .await;
        self.steps
            .expect_text(
                "marker-documentation-link",
                "Open the component documentation",
            )
            .await;
        self.steps.click("marker-documentation-link").await;
        assert_eq!(self.steps.take_links().await, ["https://gpui-kit.com/"]);

        self.steps
            .expect_icon_suffix("marker-links-draft-icon", "star.svg")
            .await;
        self.steps
            .expect_text("marker-links-draft-text", "A saved draft is ready")
            .await;
        self.steps
            .expect_text("marker-open-draft", "Open draft")
            .await;
    }

    pub(super) async fn retry_a_failed_send(&mut self) {
        self.steps.open().await;
        self.steps.click("marker-retry-send").await;
        self.steps
            .expect_text("marker-align-failed-text", "The message could not be sent.")
            .await;
        assert_eq!(self.steps.take_links().await, Vec::<String>::new());
    }

    pub(super) async fn choose_open_draft(&mut self) {
        self.steps.open().await;
        self.steps.click("marker-open-draft").await;
        self.steps
            .expect_text("marker-links-draft-text", "A saved draft is ready")
            .await;
        assert_eq!(self.steps.take_links().await, Vec::<String>::new());
    }

    pub(super) async fn read_the_last_strip(&mut self) {
        self.steps.open().await;
        let icon = self.steps.bounds("marker-custom-pinned-icon").await;
        let text = self.steps.bounds("marker-custom-pinned-text").await;
        assert!(icon.right() < text.left);
        self.steps
            .expect_icon_suffix("marker-custom-pinned-icon", "star.svg")
            .await;
        self.steps
            .expect_text("marker-custom-pinned-text", "Pinned message")
            .await;
        assert!(
            !self
                .steps
                .has_node("marker-custom-pinned-line-before")
                .await
        );
        assert!(!self.steps.has_node("marker-custom-pinned-line-after").await);
    }

    pub(super) async fn compare_visible_headings_and_descriptions(&mut self) {
        self.steps.open().await;
        let pairs = [
            ("panel-title", "Marker"),
            (
                "panel-description",
                "A compact row for conversation status, notifications, and separators.",
            ),
            ("marker-variants-heading", "Variants"),
            (
                "marker-variants-description",
                "Choose a plain row, a centered separator, or a bordered boundary.",
            ),
            ("marker-alignment-heading", "Alignment"),
            (
                "marker-alignment-description",
                "Center a system notice or trail a delivery state; Separator centers by default.",
            ),
            ("marker-status-sec-heading", "Status"),
            (
                "marker-status-sec-description",
                "Compose icons, spinners, and labels without a fixed status model.",
            ),
            ("marker-with-icon-heading", "With icon"),
            (
                "marker-with-icon-description",
                "Icons can communicate sender activity, notices, and saved items.",
            ),
            ("marker-loading-heading", "Loading styles"),
            (
                "marker-loading-description",
                "Choose a spinner or a sweeping, ChatGPT-style text shimmer.",
            ),
            ("marker-shimmer-settings-heading", "Shimmer settings"),
            (
                "marker-shimmer-settings-description",
                "Customize timing, highlight width, direction, and playback independently.",
            ),
            ("marker-separator-heading", "Separator"),
            (
                "marker-separator-description",
                "Place a conversation boundary between two semantic lines.",
            ),
            ("marker-border-heading", "Border"),
            (
                "marker-border-description",
                "Use a bottom edge for an unread or section boundary.",
            ),
            ("marker-links-heading", "Links and buttons"),
            (
                "marker-links-description",
                "Keep external destinations and in-app commands semantically distinct.",
            ),
            ("marker-custom-heading", "Custom style"),
            (
                "marker-custom-description",
                "Caller refinements can replace spacing, color, and surface.",
            ),
        ];
        for (id, expected) in pairs {
            self.steps.expect_text(id, expected).await;
        }
    }

    pub(super) async fn compare_alignment_with_status(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_text("marker-align-failed-text", "The message could not be sent.")
            .await;
        assert!(self.steps.has_node("marker-retry-send").await);
        self.steps
            .expect_text(
                "marker-status-failed-text",
                "Message could not be delivered",
            )
            .await;
        self.steps
            .expect_color("marker-status-failed-text", "#ef4444")
            .await;
    }

    pub(super) async fn inspect_loading_crop_and_reusable_shimmer(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_text(
                "marker-loading-custom-text",
                "Custom color, width, and direction",
            )
            .await;
        self.steps
            .expect_text(
                "marker-loading-reusable",
                "Reusable shimmer without a Marker",
            )
            .await;
        let custom = self.steps.bounds("marker-loading-custom-text").await;
        let reusable = self.steps.bounds("marker-loading-reusable").await;
        assert!(custom.top < reusable.top);
    }

    pub(super) async fn read_the_shimmer_examples_in_order(&mut self) {
        self.steps.open().await;
        let expected = [
            ("marker-shimmer-faster-text", "Faster highlight sweep"),
            ("marker-shimmer-wider-text", "Wider highlight band"),
            ("marker-shimmer-reverse-text", "Right-to-left sweep"),
            ("marker-shimmer-primary-text", "Semantic primary highlight"),
            ("marker-shimmer-once-text", "Play the highlight once"),
            ("marker-shimmer-disabled-text", "Loading is disabled"),
        ];
        let mut prev_top = f32::NEG_INFINITY;
        for (id, text) in expected {
            self.steps.expect_text(id, text).await;
            let b = self.steps.bounds(id).await;
            assert!(b.top > prev_top, "Expected `{text}` below previous row");
            prev_top = b.top;
        }
    }

    pub(super) async fn read_loading_text_with_reduced_motion(&mut self) {
        self.steps.set_reduced_motion(true).await;
        self.steps.open().await;
        self.steps
            .expect_text("marker-loading-thinking-text", "ChatGPT · Thinking")
            .await;
        assert!(self
            .steps
            .sweep("marker-loading-thinking-text")
            .await
            .is_none());
    }
}
