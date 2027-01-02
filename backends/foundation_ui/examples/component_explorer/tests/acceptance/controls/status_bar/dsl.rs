//! Provide domain steps for the `StatusBar` acceptance specification.

use super::protocol::{Input, Rect, StatusBarPanel};

pub(super) struct StatusBarSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: StatusBarPanel> StatusBarSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(self.panel.act(Input::OpenStatusBar).await, "Open StatusBar");
    }

    pub(super) async fn click(&mut self, name: &'static str) {
        assert!(self.panel.act(Input::Click(name)).await, "Click {name}");
    }

    pub(super) async fn hover(&mut self, name: &'static str) {
        assert!(self.panel.act(Input::Hover(name)).await, "Hover {name}");
    }

    pub(super) async fn toggle_theme(&mut self) {
        assert!(
            self.panel.act(Input::ToggleTheme).await,
            "Toggle Explorer theme"
        );
    }

    pub(super) async fn redraw(&mut self) {
        assert!(self.panel.act(Input::Redraw).await, "Redraw StatusBar");
    }

    pub(super) async fn expect_text(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.text(name).await.as_deref(),
            Some(expected),
            "Text on {name}"
        );
    }

    pub(super) async fn expect_value(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.value(name).await.as_deref(),
            Some(expected),
            "Value on {name}"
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
}
