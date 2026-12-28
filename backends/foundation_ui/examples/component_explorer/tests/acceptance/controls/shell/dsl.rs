//! Provide domain steps for the `Shell` acceptance specification.

use super::protocol::{Input, Rect, ShellPanel};

pub(super) struct ShellSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: ShellPanel> ShellSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(self.panel.act(Input::OpenShell).await, "Open Shell");
    }

    pub(super) async fn click(&mut self, name: &'static str) {
        assert!(self.panel.act(Input::Click(name)).await, "Click {name}");
    }

    pub(super) async fn advance_ms(&mut self, ms: u64) {
        assert!(
            self.panel.act(Input::AdvanceMs(ms)).await,
            "Advance {ms} ms"
        );
    }

    pub(super) async fn advance_steps(&mut self, count: u32, step_ms: u64) {
        assert!(
            self.panel.act(Input::AdvanceSteps(count, step_ms)).await,
            "Advance {count} steps of {step_ms} ms"
        );
    }

    pub(super) async fn text(&mut self, name: &str) -> String {
        self.panel
            .text(name)
            .await
            .unwrap_or_else(|| panic!("Missing text on {name}"))
    }

    pub(super) async fn expect_text(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.text(name).await.as_deref(),
            Some(expected),
            "Text on {name}"
        );
    }

    pub(super) async fn has_node(&mut self, name: &str) -> bool {
        self.panel.has_node(name).await
    }

    pub(super) async fn expect_enabled(&mut self, name: &str, expected: bool) {
        assert_eq!(
            self.panel.enabled(name).await,
            Some(expected),
            "Enabled flag on {name}"
        );
    }

    pub(super) async fn expect_selected(&mut self, name: &str, expected: bool) {
        assert_eq!(
            self.panel.selected(name).await,
            Some(expected),
            "Selected flag on {name}"
        );
    }

    pub(super) async fn bounds(&mut self, name: &str) -> Rect {
        self.panel
            .bounds(name)
            .await
            .unwrap_or_else(|| panic!("Measure {name}"))
    }

    pub(super) async fn text_color(&mut self, name: &str) -> Option<String> {
        self.panel.text_color(name).await
    }
}
