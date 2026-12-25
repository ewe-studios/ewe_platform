//! Provide domain steps for the Speech acceptance specification.

use super::protocol::{Input, Rect, SpeechPanel};

pub(super) struct SpeechSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: SpeechPanel> SpeechSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(self.panel.act(Input::OpenSpeech).await, "Open Speech");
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

    pub(super) async fn draft(&mut self, name: &str) -> Option<String> {
        self.panel.draft(name).await
    }

    pub(super) async fn placeholder(&mut self, name: &str) -> Option<String> {
        self.panel.placeholder(name).await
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

    pub(super) async fn accessibility_tree(&mut self) -> String {
        self.panel
            .accessibility_tree()
            .await
            .unwrap_or_else(|| panic!("Read accessibility tree"))
    }
}
