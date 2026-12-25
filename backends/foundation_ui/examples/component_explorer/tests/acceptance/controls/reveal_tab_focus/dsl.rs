//! Provide domain steps for the `Reveal Tab Focus` acceptance specification.

use super::protocol::{Input, Rect, RevealTabFocusPanel};

pub(super) struct RevealTabFocusSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: RevealTabFocusPanel> RevealTabFocusSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(
            self.panel.act(Input::OpenRevealTabFocus).await,
            "Open RevealTabFocus"
        );
    }

    pub(super) async fn focus(&mut self, name: &'static str) {
        assert!(self.panel.act(Input::Focus(name)).await, "Focus {name}");
    }

    pub(super) async fn press(&mut self, key: &'static str) {
        assert!(self.panel.act(Input::PressKey(key)).await, "Press {key}");
    }

    pub(super) async fn type_text(&mut self, text: &'static str) {
        assert!(self.panel.act(Input::TypeText(text)).await, "Type {text}");
    }

    pub(super) async fn scroll_inner_down(&mut self) {
        assert!(
            self.panel.act(Input::ScrollInnerDown).await,
            "Scroll inner form down"
        );
    }

    pub(super) async fn expect_text(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.text(name).await.as_deref(),
            Some(expected),
            "Text on {name}"
        );
    }

    pub(super) async fn expect_placeholder(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.placeholder(name).await.as_deref(),
            Some(expected),
            "Placeholder on {name}"
        );
    }

    pub(super) async fn expect_draft(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.draft(name).await.as_deref(),
            Some(expected),
            "Draft on {name}"
        );
    }

    pub(super) async fn expect_focused(&mut self, expected: &str) {
        assert_eq!(
            self.panel.focused().await.as_deref(),
            Some(expected),
            "Focused control"
        );
    }

    pub(super) async fn row_visible(&mut self, name: &str) -> bool {
        self.panel.row_visible(name).await
    }

    pub(super) async fn expect_row_visible(&mut self, name: &str) {
        assert!(
            self.panel.row_visible(name).await,
            "{name} should be visible inside both scroll areas"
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
