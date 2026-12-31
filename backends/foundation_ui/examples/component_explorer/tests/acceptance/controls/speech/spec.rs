//! Define the Speech acceptance scenarios shared across desktop modes.

use super::{
    dsl::SpeechSteps,
    protocol::{Input, SpeechPanel},
};

pub(super) struct SpeechSpec<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: SpeechPanel> SpeechSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open_speech(&mut self) {
        let mut s = SpeechSteps::new(self.panel);
        s.open().await;
        assert_eq!(
            s.placeholder("speech-custom-input").await.as_deref(),
            Some("Type or dictate")
        );
        assert_eq!(
            s.placeholder("speech-system-input").await.as_deref(),
            Some("Type or dictate")
        );
        assert_eq!(s.draft("speech-custom-input").await.as_deref(), Some(""));
        assert_eq!(s.draft("speech-system-input").await.as_deref(), Some(""));
        assert_eq!(s.enabled("speech-custom-mic").await, Some(true));
        assert_eq!(s.enabled("speech-system-mic").await, Some(false));
        let box_rect = s.bounds("speech-custom-box").await;
        assert!((box_rect.width - 512.0).abs() <= 2.0);
        assert!((box_rect.height - 32.0).abs() <= 2.0);
    }

    pub(super) async fn start_dictation(&mut self) {
        let mut s = SpeechSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("speech-custom-mic")).await);
        for _ in 0..8 {
            s.act(Input::AdvanceMs(300)).await;
        }
        s.expect_text(
            "speech-custom-transcript",
            "Speech input turns what you say into text.",
        )
        .await;
        assert_eq!(s.draft("speech-custom-input").await.as_deref(), Some(""));
    }

    pub(super) async fn continue_listening(&mut self) {
        let mut s = SpeechSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("speech-custom-mic")).await);
        for _ in 0..15 {
            s.act(Input::AdvanceMs(300)).await;
        }
        s.expect_text(
            "speech-custom-transcript",
            "Speech input turns what you say into text. Any recognizer plugs in through one trait.",
        )
        .await;
        assert_eq!(s.draft("speech-custom-input").await.as_deref(), Some(""));
    }

    pub(super) async fn stop_listening(&mut self) {
        let mut s = SpeechSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("speech-custom-mic")).await);
        for _ in 0..2 {
            s.act(Input::AdvanceMs(300)).await;
        }
        s.expect_text("speech-custom-transcript", "Speech input")
            .await;
        assert!(s.act(Input::Enter("speech-custom-mic")).await);
        assert_eq!(
            s.draft("speech-custom-input").await.as_deref(),
            Some("Speech input")
        );
        assert!(!s.has_node("speech-custom-transcript").await);
        assert!(!s.has_node("speech-custom-suffix-wave").await);
        assert!(!s.has_node("speech-custom-liquid-wave").await);
        s.act(Input::AdvanceMs(300)).await;
        assert_eq!(
            s.draft("speech-custom-input").await.as_deref(),
            Some("Speech input")
        );
    }

    pub(super) async fn stop_before_words(&mut self) {
        let mut s = SpeechSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::TypeText("speech-custom-input", "Plan")).await);
        assert!(s.act(Input::Enter("speech-custom-mic")).await);
        assert!(s.act(Input::Focus("speech-custom-input")).await);
        assert!(s.act(Input::Enter("speech-custom-mic")).await);
        assert_eq!(
            s.draft("speech-custom-input").await.as_deref(),
            Some("Plan")
        );
    }

    pub(super) async fn unavailable_system(&mut self) {
        let mut s = SpeechSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::TypeText("speech-custom-input", "Plan")).await);
        assert!(s.act(Input::TypeText("speech-system-input", "Notes")).await);
        assert!(!s.act(Input::Enter("speech-system-mic")).await);
        assert_eq!(
            s.draft("speech-custom-input").await.as_deref(),
            Some("Plan")
        );
        assert_eq!(
            s.draft("speech-system-input").await.as_deref(),
            Some("Notes")
        );
        assert!(!s.has_node("speech-system-suffix-wave").await);
    }

    pub(super) async fn microphone_semantics(&mut self) {
        let mut s = SpeechSteps::new(self.panel);
        s.open().await;
        let tree = s.accessibility_tree().await;
        assert!(tree.contains("Dictate"), "Missing Dictate in {tree}");
        assert!(
            tree.contains("Dictation unavailable"),
            "Missing Dictation unavailable in {tree}"
        );
        assert_eq!(s.enabled("speech-custom-mic").await, Some(true));
        assert_eq!(s.enabled("speech-system-mic").await, Some(false));
    }

    pub(super) async fn microphone_keyboard_access(&mut self) {
        let mut s = SpeechSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Focus("speech-custom-input")).await);
        s.act(Input::PressKey("tab")).await;
        assert_eq!(s.focused().await.as_deref(), Some("speech-custom-mic"));

        assert!(s.act(Input::Focus("speech-system-input")).await);
        s.act(Input::PressKey("tab")).await;
        assert_ne!(s.focused().await.as_deref(), Some("speech-system-mic"));

        assert!(s.act(Input::Enter("speech-custom-mic")).await);
        assert!(s.act(Input::Focus("speech-custom-mic")).await);
        assert!(s.has_node("speech-custom-mic-indicator-square").await);
        assert!(!s.has_node("speech-custom-mic-indicator-bars").await);
    }

    pub(super) async fn headings(&mut self) {
        let mut s = SpeechSteps::new(self.panel);
        s.open().await;
        s.expect_text(
            "panel-description",
            "Dictate text through the system recognizer or your own.",
        )
        .await;
        s.expect_text("speech-custom-section-heading", "With a custom recognizer")
            .await;
        s.expect_text(
            "speech-custom-section-description",
            "A recognizer defined in this story types a scripted sentence while it receives audio.",
        )
        .await;
        s.expect_text("speech-system-section-heading", "System recognizer")
            .await;
        s.expect_text(
            "speech-system-section-description",
            "Recognizes speech on macOS and Windows. Elsewhere, and in an app without the required usage descriptions, the button is disabled.",
        )
        .await;
    }

    pub(super) async fn partial_result(&mut self) {
        let mut s = SpeechSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::TypeText("speech-custom-input", "Plan")).await);
        assert!(s.act(Input::Enter("speech-custom-mic")).await);
        assert!(s.act(Input::Focus("speech-custom-input")).await);
        for _ in 0..3 {
            s.act(Input::AdvanceMs(300)).await;
        }
        s.expect_text("speech-custom-transcript", "Speech input turns")
            .await;
        assert_eq!(
            s.draft("speech-custom-input").await.as_deref(),
            Some("Plan")
        );
        let suffix = s.bounds("speech-custom-suffix-wave").await;
        assert!((suffix.width - 48.0).abs() <= 2.0);
        assert!((suffix.height - 12.0).abs() <= 2.0);
        let liquid = s.bounds("speech-custom-liquid-wave").await;
        assert!((liquid.height - 24.0).abs() <= 2.0);
        assert!(s.has_node("speech-custom-mic-indicator-bars").await);
    }

    pub(super) async fn final_transcript(&mut self) {
        let mut s = SpeechSteps::new(self.panel);
        s.open().await;
        assert!(s.act(Input::Enter("speech-custom-mic")).await);
        for _ in 0..8 {
            s.act(Input::AdvanceMs(300)).await;
        }
        s.expect_text(
            "speech-custom-transcript",
            "Speech input turns what you say into text.",
        )
        .await;
        assert!(s.act(Input::Enter("speech-custom-mic")).await);
        assert_eq!(
            s.draft("speech-custom-input").await.as_deref(),
            Some("Speech input turns what you say into text.")
        );
        assert!(!s.has_node("speech-custom-transcript").await);
    }
}
