//! Provide domain steps for the Textarea acceptance specification.

use super::protocol::{Input, Rect, TextareaPanel};

pub(super) struct TextareaSteps<'a, P> {
    pub(super) panel: &'a mut P,
}

impl<'a, P: TextareaPanel> TextareaSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(self.panel.act(Input::OpenTextarea).await, "Open Textarea");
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

    pub(super) async fn expect_draft(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.draft(name).await.as_deref(),
            Some(expected),
            "Match draft on {name}"
        );
    }

    pub(super) async fn expect_placeholder(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.placeholder(name).await.as_deref(),
            Some(expected),
            "Match placeholder on {name}"
        );
    }

    pub(super) async fn expect_present(&mut self, name: &str, present: bool) {
        assert_eq!(
            self.panel.has_node(name).await,
            present,
            "Presence of {name}"
        );
    }

    pub(super) async fn expect_enabled(&mut self, name: &str, expected: bool) {
        assert_eq!(
            self.panel.enabled(name).await,
            Some(expected),
            "Enabled flag on {name}"
        );
    }

    pub(super) async fn expect_checked(&mut self, name: &str, expected: bool) {
        assert_eq!(
            self.panel.is_checked(name).await,
            Some(expected),
            "Checked state on {name}"
        );
    }

    pub(super) async fn bounds(&mut self, name: &str) -> Rect {
        self.panel
            .bounds(name)
            .await
            .unwrap_or_else(|| panic!("Measure {name}"))
    }
}
