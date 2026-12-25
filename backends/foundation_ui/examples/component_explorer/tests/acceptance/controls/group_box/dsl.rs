//! Provide domain steps for the `GroupBox` acceptance specification.

use super::protocol::{GroupBoxPanel, Input, Rect};

pub(super) struct GroupBoxSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: GroupBoxPanel> GroupBoxSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(self.panel.act(Input::OpenGroupBox).await, "Open GroupBox");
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

    pub(super) async fn checked(&mut self, name: &str) -> Option<bool> {
        self.panel.checked(name).await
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

    pub(super) async fn is_dark(&mut self) -> bool {
        self.panel.is_dark().await
    }

    pub(super) async fn modal_open(&mut self) -> bool {
        self.panel.modal_open().await
    }
}
