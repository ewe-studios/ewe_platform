//! Provide domain steps for the Questionnaire acceptance specification.

use super::protocol::{Input, QuestionnairePanel, Rect, SizeChoice};

pub(super) struct QuestionnaireSteps<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: QuestionnairePanel> QuestionnaireSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(
            self.panel.act(Input::OpenQuestionnaire).await,
            "Open Questionnaire"
        );
    }

    pub(super) async fn act(&mut self, input: Input) -> bool {
        self.panel.act(input).await
    }

    pub(super) async fn text(&mut self, name: &str) -> Option<String> {
        self.panel.text(name).await
    }

    pub(super) async fn expect_text(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.text(name).await.as_deref(),
            Some(expected),
            "Text on {name}"
        );
    }

    pub(super) async fn expect_contains(&mut self, name: &str, needle: &str) {
        let actual = self
            .panel
            .text(name)
            .await
            .unwrap_or_else(|| panic!("Missing text on {name}"));
        assert!(
            actual.contains(needle),
            "Expected {name} ({actual:?}) to contain {needle:?}"
        );
    }

    pub(super) async fn draft(&mut self, name: &str) -> Option<String> {
        self.panel.draft(name).await
    }

    pub(super) async fn enabled(&mut self, name: &str) -> Option<bool> {
        self.panel.enabled(name).await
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

    pub(super) async fn menu_checked(&mut self, choice: SizeChoice) -> bool {
        self.panel.menu_checked(choice).await.unwrap_or(false)
    }
}
