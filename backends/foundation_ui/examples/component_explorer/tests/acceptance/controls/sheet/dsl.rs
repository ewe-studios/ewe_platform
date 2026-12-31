//! Provide domain steps for the Sheet acceptance specification.

use super::protocol::{Input, Rect, SheetPanel};

pub(super) struct SheetSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: SheetPanel> SheetSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open_panel(&mut self) {
        assert!(self.panel.act(Input::OpenSheetPanel).await, "Open Sheet");
    }

    pub(super) async fn act(&mut self, input: Input) {
        assert!(self.panel.act(input).await, "Run {input:?}");
    }

    pub(super) async fn expect_text(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.text(name).await.as_deref(),
            Some(expected),
            "Match text on {name}"
        );
    }

    pub(super) async fn expect_present(&mut self, name: &str, present: bool) {
        assert_eq!(
            self.panel.has_node(name).await,
            present,
            "Presence of {name}"
        );
    }

    pub(super) async fn expect_focused(&mut self, name: &str) {
        assert!(self.panel.is_focused(name).await, "Focus on {name}");
    }

    pub(super) async fn expect_checked(&mut self, name: &str, expected: bool) {
        assert_eq!(
            self.panel.is_checked(name).await,
            Some(expected),
            "Checked state on {name}"
        );
    }

    pub(super) async fn expect_input(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.input_value(name).await.as_deref(),
            Some(expected),
            "Input value on {name}"
        );
    }

    pub(super) async fn expect_count(&mut self, prefix: &str, expected: usize) {
        assert_eq!(
            self.panel.count_prefix(prefix).await,
            expected,
            "Count of {prefix}"
        );
    }

    pub(super) async fn bounds(&mut self, name: &str) -> Rect {
        self.panel
            .bounds(name)
            .await
            .unwrap_or_else(|| panic!("Measure {name}"))
    }

    pub(super) async fn viewport(&mut self) -> Rect {
        self.panel.viewport().await
    }

    pub(super) fn enforces_desktop_px(&self) -> bool {
        self.panel.enforces_desktop_px()
    }

    pub(super) fn supports_focus_restore(&self) -> bool {
        self.panel.supports_focus_restore()
    }

    pub(super) async fn expect_focus_restored(&mut self, name: &str) {
        if self.supports_focus_restore() {
            self.expect_focused(name).await;
        } else {
            self.expect_present(name, true).await;
        }
    }

    pub(super) async fn expect_count_at_least(&mut self, prefix: &str, min_expected: usize) {
        let actual = self.panel.count_prefix(prefix).await;
        assert!(
            actual >= min_expected,
            "Count of {prefix}: expected at least {min_expected}, got {actual}"
        );
    }
}
