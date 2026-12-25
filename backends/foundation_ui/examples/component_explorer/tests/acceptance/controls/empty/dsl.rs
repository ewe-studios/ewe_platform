//! Provide domain steps for the `Empty` acceptance specification.

use super::protocol::{EmptyPanel, Input, Rect};

pub(super) struct EmptySteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: EmptyPanel> EmptySteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(self.panel.act(Input::OpenEmpty).await, "Open Empty");
    }

    pub(super) async fn click(&mut self, name: &'static str) {
        assert!(self.panel.act(Input::Click(name)).await, "Click {name}");
    }

    pub(super) async fn type_into(&mut self, name: &'static str, text: &'static str) {
        assert!(
            self.panel.act(Input::TypeInto(name, text)).await,
            "Type into {name}"
        );
    }

    pub(super) async fn scroll_to(&mut self, name: &'static str) {
        assert!(
            self.panel.act(Input::ScrollTo(name)).await,
            "Scroll to {name}"
        );
    }

    pub(super) async fn expect_text(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.text(name).await.as_deref(),
            Some(expected),
            "Text on {name}"
        );
    }

    pub(super) async fn expect_draft(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.draft(name).await.as_deref(),
            Some(expected),
            "Draft on {name}"
        );
    }

    pub(super) async fn expect_placeholder(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.placeholder(name).await.as_deref(),
            Some(expected),
            "Placeholder on {name}"
        );
    }

    pub(super) async fn expect_icon_suffix(&mut self, name: &str, suffix: &str) {
        let src = self
            .panel
            .image_source(name)
            .await
            .unwrap_or_else(|| panic!("Icon source on {name}"));
        assert!(
            src.ends_with(suffix),
            "Expected icon {name} source `{src}` to end with `{suffix}`"
        );
    }

    pub(super) async fn has_node(&mut self, name: &str) -> bool {
        self.panel.has_node(name).await
    }

    pub(super) async fn bounds(&mut self, name: &str) -> Rect {
        self.panel
            .bounds(name)
            .await
            .unwrap_or_else(|| panic!("Measure {name}"))
    }

    pub(super) async fn expect_focused(&mut self, name: &str) {
        assert_eq!(
            self.panel.focused_name().await.as_deref(),
            Some(name),
            "Focus on {name}"
        );
    }

    pub(super) async fn expect_dashed(&mut self, name: &str) {
        assert!(
            self.panel.has_dashed_border(name).await,
            "Dashed border on {name}"
        );
    }

    pub(super) async fn expect_muted_fill(&mut self, name: &str) {
        assert!(
            self.panel.has_muted_fill(name).await,
            "Muted background on {name}"
        );
    }

    pub(super) async fn take_links(&mut self) -> Vec<String> {
        self.panel.take_links().await
    }
}
