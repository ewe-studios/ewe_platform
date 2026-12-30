//! Provide domain steps for the `TimeField` acceptance specification.

use super::protocol::{Input, Rect, SizeChoice, TimeFieldPanel};

pub(super) struct TimeFieldSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: TimeFieldPanel> TimeFieldSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(self.panel.act(Input::OpenTimeField).await, "Open TimeField");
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

    pub(super) async fn enabled(&mut self, name: &str) -> Option<bool> {
        self.panel.enabled(name).await
    }

    pub(super) async fn focused(&mut self) -> Option<String> {
        self.panel.focused().await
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

    pub(super) async fn border_color(&mut self, name: &str) -> [f32; 4] {
        self.panel
            .border_color(name)
            .await
            .unwrap_or_else(|| panic!("Read border color on {name}"))
    }

    pub(super) async fn menu_checked(&mut self, choice: SizeChoice) -> bool {
        self.panel.menu_checked(choice).await.unwrap_or(false)
    }
}
