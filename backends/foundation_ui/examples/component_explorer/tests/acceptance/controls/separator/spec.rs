//! Verify all `Separator` acceptance scenarios against the Kit specification.

use super::{dsl::SeparatorSteps, protocol::SeparatorPanel};

pub(super) struct SeparatorSpec<'a, P> {
    steps: SeparatorSteps<'a, P>,
}

impl<'a, P: SeparatorPanel> SeparatorSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self {
            steps: SeparatorSteps::new(panel),
        }
    }

    pub(super) async fn open_separator(&mut self) {
        self.steps.open().await;
        self.steps.expect_text("panel-title", "Separator").await;
        let h = self.steps.bounds("separator-horizontal-section").await;
        let v = self.steps.bounds("separator-vertical-section").await;
        let c = self.steps.bounds("separator-context-section").await;
        assert!(h.top < v.top && v.top < c.top, "Sections ordered");
        assert!(
            !self.steps.has_reset_or_buttons().await,
            "Separator gallery has no buttons"
        );
        assert!(!self.steps.has_node("separator-result").await);
        assert!(!self.steps.has_node("separator-reset").await);
    }

    pub(super) async fn vertical_row(&mut self) {
        self.steps.open().await;
        let mut xs = Vec::new();
        for id in [
            "separator-v-solid",
            "separator-v-label",
            "separator-v-dashed",
            "separator-v-dashed-label",
        ] {
            let b = self.steps.bounds(id).await;
            assert!((b.height - 100.0).abs() <= 2.0, "{id} height={}", b.height);
            xs.push(b.left);
        }
        assert!(xs.windows(2).all(|w| w[0] < w[1]), "Ordered left to right");

        let solid_rule = self.steps.bounds("separator-v-label").await;
        let solid_label = self.steps.bounds("separator-v-label-label").await;
        assert!((solid_label.center_y() - solid_rule.center_y()).abs() <= 3.0);
        assert!((solid_label.center_x() - solid_rule.center_x()).abs() <= 3.0);

        let dashed_rule = self.steps.bounds("separator-v-dashed-label").await;
        let dashed_label = self.steps.bounds("separator-v-dashed-label-label").await;
        assert!((dashed_label.center_y() - dashed_rule.center_y()).abs() <= 3.0);
        assert!((dashed_label.center_x() - dashed_rule.center_x()).abs() <= 3.0);
    }

    pub(super) async fn compact_example(&mut self) {
        self.steps.open().await;
        let title = self.steps.bounds("separator-context-title").await;
        let body = self.steps.bounds("separator-context-body").await;
        let h_rule = self.steps.bounds("separator-context-h").await;
        let docs = self.steps.bounds("separator-context-docs").await;
        let v1 = self.steps.bounds("separator-context-v1").await;
        let github = self.steps.bounds("separator-context-github").await;
        let v2 = self.steps.bounds("separator-context-v2").await;
        let source = self.steps.bounds("separator-context-source").await;

        assert!(title.top < body.top && body.top < h_rule.top && h_rule.top < docs.top);
        assert!(docs.right() < v1.left && v1.right() < github.left);
        assert!(github.right() < v2.left && v2.right() < source.left);
        assert!(!self.steps.focus("separator-context-docs").await);
        assert!(!self.steps.focus("separator-context-github").await);
        assert!(!self.steps.focus("separator-context-source").await);
    }

    pub(super) async fn headings_and_descriptions(&mut self) {
        self.steps.open().await;
        for (heading_id, heading, desc_id, desc) in [
            (
                "panel-title",
                "Separator",
                "panel-description",
                "A separator that can be either vertical or horizontal.",
            ),
            (
                "separator-horizontal-heading",
                "Horizontal",
                "separator-horizontal-description",
                "Separates stacked content, with optional labels and dashed rules.",
            ),
            (
                "separator-vertical-heading",
                "Vertical",
                "separator-vertical-description",
                "Separates actions or values arranged in a row.",
            ),
            (
                "separator-context-heading",
                "In Context",
                "separator-context-description",
                "Horizontal and vertical rules can structure compact content.",
            ),
        ] {
            self.steps.expect_text(heading_id, heading).await;
            self.steps.expect_text(desc_id, desc).await;
        }
    }

    pub(super) async fn four_rules(&mut self) {
        self.steps.open().await;
        for id in [
            "separator-h-solid",
            "separator-h-label",
            "separator-h-dashed",
            "separator-h-dashed-label",
        ] {
            let b = self.steps.bounds(id).await;
            assert!((b.width - 520.0).abs() <= 2.0, "{id} width={}", b.width);
        }

        // Solid horizontal rule has 1 continuous stroke.
        let solid = self.steps.bounds("separator-h-solid").await;
        let solid_strokes = self.steps.painted_strokes_in(solid).await;
        assert!(!solid_strokes.is_empty(), "Horizontal solid rule painted");

        // Dashed horizontal rule has 4px dashes with 2px gaps.
        let dashed = self.steps.bounds("separator-h-dashed").await;
        let dashed_strokes = self.steps.painted_strokes_in(dashed).await;
        assert!(
            dashed_strokes.len() > 20,
            "Dashed horizontal rule draws multiple dashes"
        );
        assert!(
            (dashed_strokes[0].width - 4.0).abs() <= 0.5,
            "Dash width 4px, got {}",
            dashed_strokes[0].width
        );

        // Labeled rules leave clear padding without strokes behind label text.
        for (rule_id, label_id) in [
            ("separator-h-label", "separator-h-label-label"),
            ("separator-h-dashed-label", "separator-h-dashed-label-label"),
        ] {
            let rule = self.steps.bounds(rule_id).await;
            let label = self.steps.bounds(label_id).await;
            let strokes = self.steps.painted_strokes_in(rule).await;
            assert!(!strokes.is_empty(), "{rule_id} painted strokes");
            assert!(
                strokes
                    .iter()
                    .all(|s| s.right() <= label.left + 0.5 || s.left >= label.right() - 0.5),
                "No stroke painted behind {label_id}"
            );
        }
    }

    pub(super) async fn supporting_sentence(&mut self) {
        self.steps.open().await;
        self.steps
            .expect_text("separator-context-title", "Hello GPUI Component")
            .await;
        self.steps
            .expect_text(
                "separator-context-body",
                "GPUI Component is a Rust GUI components for building fantastic cross-platform desktop application by using GPUI.",
            )
            .await;
    }
}
