//! Provide domain steps for the `OtpInput` acceptance specification.

use super::protocol::{Input, OtpInputPanel, OtpSizeOption, Rect};

pub(super) struct OtpInputSteps<'a, P> {
    pub(super) panel: &'a mut P,
}

impl<'a, P: OtpInputPanel> OtpInputSteps<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn open(&mut self) {
        assert!(self.panel.act(Input::OpenOtpInput).await, "Open OtpInput");
    }

    pub(super) async fn act(&mut self, input: Input) {
        assert!(self.panel.act(input).await, "Run {input:?}");
    }

    pub(super) async fn set_masked(&mut self, masked: bool) {
        self.act(Input::OpenOptions).await;
        let current = self
            .panel
            .is_checked("otp-input-option-masked")
            .await
            .unwrap_or(false);
        if current != masked {
            self.act(Input::ToggleMasked).await;
        }
    }

    pub(super) async fn select_size(&mut self, option: OtpSizeOption) {
        self.act(Input::OpenSizeMenu).await;
        self.act(Input::SelectSize(option)).await;
    }

    pub(super) async fn expect_digits(&mut self, row: &str, expected: &str) {
        for (idx, ch) in expected.chars().enumerate() {
            let cell = format!("{row}-cell-{}-digit", idx + 1);
            assert_eq!(
                self.panel.text(&cell).await.as_deref(),
                Some(ch.encode_utf8(&mut [0u8; 4]) as &str),
                "Digit at {cell}"
            );
        }
    }

    pub(super) async fn expect_text(&mut self, name: &str, expected: &str) {
        assert_eq!(
            self.panel.text(name).await.as_deref(),
            Some(expected),
            "Match text on {name}"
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

    pub(super) async fn bounds(&mut self, name: &str) -> Rect {
        self.panel
            .bounds(name)
            .await
            .unwrap_or_else(|| panic!("Measure {name}"))
    }
}
