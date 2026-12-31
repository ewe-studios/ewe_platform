//! Provide domain steps for the `Separator` acceptance specification.

use super::protocol::{Input, Rect, SeparatorPanel};

pub(super) struct SeparatorSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: SeparatorPanel> SeparatorSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(
            self.panel.act(Input::Search("separator")).await,
            "Search separator"
        );
        assert!(
            self.panel.has_node("Separator").await,
            "Separator card listed"
        );
        assert!(
            !self.panel.has_node("separator-gallery").await,
            "Detail remains closed before opening"
        );
        assert!(self.panel.act(Input::OpenSeparator).await, "Open Separator");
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

    pub(super) async fn focus(&mut self, name: &str) -> bool {
        self.panel.focus(name).await
    }

    pub(super) async fn bounds(&mut self, name: &str) -> Rect {
        self.panel
            .bounds(name)
            .await
            .unwrap_or_else(|| panic!("Measure {name}"))
    }

    pub(super) async fn painted_strokes_in(&mut self, rect: Rect) -> Vec<Rect> {
        self.panel.painted_strokes_in(rect).await
    }

    pub(super) async fn has_reset_or_buttons(&mut self) -> bool {
        self.panel.has_reset_or_buttons().await
    }
}
