//! Provide domain steps for the `GridLayout` acceptance specification.

use super::protocol::{GridLayoutPanel, Input, Rect};

pub(super) struct GridLayoutSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: GridLayoutPanel> GridLayoutSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(
            self.panel.act(Input::OpenGridLayout).await,
            "Open GridLayout"
        );
    }

    pub(super) async fn act(&mut self, input: Input) -> bool {
        self.panel.act(input).await
    }

    pub(super) async fn expect_text(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.text(name).await.as_deref(),
            Some(expected),
            "Text on {name}"
        );
    }

    pub(super) async fn expect_report_contains(&mut self, needle: &str) {
        let actual = self
            .panel
            .text("grid-dash-report")
            .await
            .unwrap_or_else(|| panic!("Missing report"));
        assert!(
            actual.contains(needle),
            "Report {actual:?} missing {needle:?}"
        );
    }

    pub(super) async fn checked(&mut self, name: &str) -> Option<bool> {
        self.panel.checked(name).await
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
}
