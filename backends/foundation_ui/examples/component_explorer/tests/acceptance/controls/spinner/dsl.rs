//! Provide domain steps for the Spinner acceptance specification.

use super::protocol::{Input, PaintedSymbol, Rect, SizeChoice, SpinnerPanel};

pub(super) struct SpinnerSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: SpinnerPanel> SpinnerSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(self.panel.act(Input::OpenSpinner).await, "Open Spinner");
    }

    pub(super) async fn act(&mut self, input: Input) {
        assert!(self.panel.act(input).await, "Run {input:?}");
    }

    pub(super) async fn expect_text(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.text(name).await.as_deref(),
            Some(expected),
            "Text on {name}"
        );
    }

    pub(super) async fn bounds(&mut self, name: &str) -> Rect {
        self.panel
            .bounds(name)
            .await
            .unwrap_or_else(|| panic!("Measure {name}"))
    }

    pub(super) async fn symbol(&mut self, name: &str) -> PaintedSymbol {
        self.panel
            .symbol(name)
            .await
            .unwrap_or_else(|| panic!("Read symbol {name}"))
    }

    pub(super) async fn source(&mut self, name: &str) -> String {
        self.panel
            .image_source(name)
            .await
            .unwrap_or_else(|| panic!("Read source on {name}"))
    }

    pub(super) async fn has_node(&mut self, name: &str) -> bool {
        self.panel.has_node(name).await
    }

    pub(super) async fn menu_checked(&mut self, choice: SizeChoice) -> bool {
        self.panel
            .menu_checked(choice)
            .await
            .unwrap_or(false)
    }
}
