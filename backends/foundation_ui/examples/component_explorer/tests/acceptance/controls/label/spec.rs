//! Verify all `Label` acceptance scenarios against the Kit specification.

use super::{dsl::LabelSteps, protocol::LabelPanel};

const LATIN_MASKED: &str = "•••••••••••••••••••••••••••";
const CJK_MASKED: &str = "•••••••";
const BALANCE_MASKED: &str = "•••••••••";

pub(super) struct LabelSpec<'a, P> {
    steps: LabelSteps<'a, P>,
}

impl<'a, P: LabelPanel> LabelSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self {
            steps: LabelSteps::new(panel),
        }
    }

    pub(super) async fn open_label(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_text("label-default-account", "Account details")
            .await;
        self.steps
            .expect_text("label-default-company", "Company address")
            .await;
        self.steps
            .expect_text("label-default-company-secondary", "Optional")
            .await;
        self.steps
            .expect_text("label-default-owner", "Workspace owner")
            .await;
        self.steps
            .expect_text("label-default-owner-secondary", "Administrator")
            .await;

        let default_sec = self.steps.bounds("label-default").await;
        let highlight_sec = self.steps.bounds("label-highlighting").await;
        let layout_sec = self.steps.bounds("label-layout").await;
        let masked_sec = self.steps.bounds("label-masked").await;
        assert!(default_sec.top < highlight_sec.top);
        assert!(highlight_sec.top < layout_sec.top);
        assert!(layout_sec.top < masked_sec.top);
        assert!(!self.steps.has_node("label-reset").await);
    }

    pub(super) async fn search_for_cjk(&mut self) {
        self.steps.open().await;
        self.steps.search("中文").await;
        self.steps
            .expect_highlights("label-highlight-cjk", &["中文"])
            .await;
        self.steps
            .expect_highlights("label-highlight-latin", &[])
            .await;
        self.steps
            .expect_accessible_contains("AAA中文BB", true)
            .await;
    }

    pub(super) async fn search_for_system_with_prefix_match(&mut self) {
        self.steps.open().await;
        self.steps.click("label-options").await;
        self.steps.click("label-option-prefix").await;
        self.steps.search("system").await;
        self.steps
            .expect_highlights("label-highlight-latin", &[])
            .await;
        self.steps
            .expect_text("label-highlight-latin", "Design system documentation")
            .await;
    }

    pub(super) async fn compare_alignment_and_wrapping(&mut self) {
        self.steps.open().await;
        let box_bounds = self.steps.bounds("label-layout-aligned-box").await;
        let start = self.steps.bounds("label-layout-start").await;
        let center = self.steps.bounds("label-layout-center").await;
        let end = self.steps.bounds("label-layout-end").await;
        assert!(start.top < center.top && center.top < end.top);
        assert!((start.left - (box_bounds.left + 16.0)).abs() <= 4.0);
        assert!(end.right() <= box_bounds.right() - 12.0);

        let wrap = self.steps.bounds("label-layout-wrap").await;
        assert!((wrap.width - 220.0).abs() <= 4.0);
        assert!(
            wrap.height >= 40.0,
            "Wrapped label spans two lines: {wrap:?}"
        );
        self.steps
            .expect_text(
                "label-layout-wrap",
                "Long labels wrap cleanly inside constrained layouts.",
            )
            .await;
    }

    pub(super) async fn reveal_the_balance(&mut self) {
        self.steps.open().await;
        self.steps.click("label-masked-toggle").await;
        self.steps
            .expect_text("label-masked-balance", BALANCE_MASKED)
            .await;
        self.steps
            .expect_icon_suffix("label-masked-eye-icon", "eye-off.svg")
            .await;

        let before = self.steps.bounds("label-masked-caption").await;
        self.steps.click("label-masked-toggle").await;
        self.steps
            .expect_text("label-masked-balance", "$9,182.10")
            .await;
        self.steps
            .expect_icon_suffix("label-masked-eye-icon", "eye.svg")
            .await;
        let after = self.steps.bounds("label-masked-caption").await;
        assert!((before.top - after.top).abs() <= 1.0);
    }

    pub(super) async fn mask_the_balance(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_text("label-masked-balance", "$9,182.10")
            .await;
        self.steps.click("label-masked-toggle").await;
        self.steps
            .expect_text("label-masked-balance", BALANCE_MASKED)
            .await;
        self.steps
            .expect_text("label-highlight-latin", LATIN_MASKED)
            .await;
        self.steps
            .expect_text("label-highlight-cjk", CJK_MASKED)
            .await;
        self.steps
            .expect_icon_suffix("label-masked-eye-icon", "eye-off.svg")
            .await;
        self.steps
            .expect_accessible_contains("$9,182.10", false)
            .await;
        self.steps
            .expect_accessible_contains("Design system documentation", false)
            .await;
        self.steps
            .expect_accessible_contains("AAA中文BB", false)
            .await;
    }

    pub(super) async fn compare_visible_headings_and_descriptions(&mut self) {
        self.steps.open().await;
        for (heading_id, heading, desc_id, desc) in [
            (
                "panel-title",
                "Label",
                "panel-description",
                "Display concise text with hierarchy, highlighting, and masking.",
            ),
            (
                "label-default-heading",
                "Default",
                "label-default-description",
                "Present primary text with optional supporting context.",
            ),
            (
                "label-highlighting-heading",
                "Highlighting",
                "label-highlighting-description",
                "Find matching text across Latin and CJK content.",
            ),
            (
                "label-layout-heading",
                "Layout",
                "label-layout-description",
                "Labels support alignment and natural wrapping.",
            ),
            (
                "label-masked-heading",
                "Masked",
                "label-masked-description",
                "Reveal or conceal sensitive values in place.",
            ),
        ] {
            self.steps.expect_text(heading_id, heading).await;
            self.steps.expect_text(desc_id, desc).await;
        }
    }

    pub(super) async fn read_initial_masking_and_matching_controls(&mut self) {
        self.steps.open().await;
        self.steps.expect_value("label-query", "").await;
        self.steps
            .expect_placeholder("label-query", "Search labels")
            .await;
        self.steps.expect_checked("label-mask", false).await;
        self.steps
            .expect_text("label-masked-balance", "$9,182.10")
            .await;
        self.steps.click("label-options").await;
        self.steps
            .expect_checked("label-option-prefix", false)
            .await;
    }

    pub(super) async fn search_for_system_as_substring(&mut self) {
        self.steps.open().await;
        self.steps.search("system").await;
        self.steps
            .expect_highlights("label-highlight-latin", &["system"])
            .await;
        self.steps
            .expect_highlights("label-highlight-cjk", &[])
            .await;
    }

    pub(super) async fn enable_prefix_match(&mut self) {
        self.steps.open().await;
        self.steps.search("system").await;
        self.steps
            .expect_highlights("label-highlight-latin", &["system"])
            .await;
        self.steps.click("label-options").await;
        self.steps.click("label-option-prefix").await;
        self.steps.expect_value("label-query", "system").await;
        self.steps
            .expect_highlights("label-highlight-latin", &[])
            .await;
    }

    pub(super) async fn search_for_design_with_prefix_match(&mut self) {
        self.steps.open().await;
        self.steps.click("label-options").await;
        self.steps.click("label-option-prefix").await;
        self.steps.search("Design").await;
        self.steps
            .expect_highlights("label-highlight-latin", &["Design"])
            .await;
        self.steps.clear_with_escape().await;
        self.steps.redraw().await;
        self.steps.expect_value("label-query", "").await;
        self.steps
            .expect_highlights("label-highlight-latin", &[])
            .await;
    }

    pub(super) async fn choose_mask_by_search_field(&mut self) {
        self.steps.open().await;
        self.steps.search("中文").await;
        self.steps
            .expect_highlights("label-highlight-cjk", &["中文"])
            .await;
        self.steps.click("label-mask").await;
        self.steps.expect_checked("label-mask", true).await;
        self.steps.expect_value("label-query", "中文").await;
        self.steps
            .expect_text("label-highlight-latin", LATIN_MASKED)
            .await;
        self.steps
            .expect_text("label-highlight-cjk", CJK_MASKED)
            .await;
        self.steps
            .expect_text("label-masked-balance", BALANCE_MASKED)
            .await;
        self.steps
            .expect_icon_suffix("label-masked-eye-icon", "eye-off.svg")
            .await;
        self.steps
            .expect_highlights("label-highlight-cjk", &[])
            .await;
    }

    pub(super) async fn choose_balance_eye(&mut self) {
        self.steps.open().await;
        self.steps.search("中文").await;
        self.steps.click("label-mask").await;
        self.steps.click("label-masked-toggle").await;
        self.steps.expect_checked("label-mask", false).await;
        self.steps
            .expect_text("label-masked-balance", "$9,182.10")
            .await;
        self.steps
            .expect_text("label-highlight-latin", "Design system documentation")
            .await;
        self.steps
            .expect_highlights("label-highlight-cjk", &["中文"])
            .await;
        self.steps
            .expect_icon_suffix("label-masked-eye-icon", "eye.svg")
            .await;
    }
}
