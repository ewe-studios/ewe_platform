//! Define the `OtpInput` acceptance scenarios shared across desktop modes.

use super::{
    dsl::OtpInputSteps,
    protocol::{Input, OtpInputPanel, OtpSizeOption},
};

pub(super) struct OtpInputSpec<'a, P> {
    panel: &'a mut P,
}

impl<'a, P: OtpInputPanel> OtpInputSpec<'a, P> {
    pub(super) fn new(panel: &'a mut P) -> Self {
        Self { panel }
    }

    pub(super) async fn opening_and_initial_values(&mut self) {
        let mut s = OtpInputSteps::new(self.panel);
        s.open().await;
        s.expect_text("otp-input-size", "Size: Medium").await;
        s.expect_text("otp-input-options", "Options").await;
        s.expect_present("otp-input-completed", false).await;

        let mut masks = 0usize;
        for (row, count) in [
            ("otp-input-single", 6),
            ("otp-input-pairs", 6),
            ("otp-input-custom", 4),
            ("otp-input-locked", 6),
        ] {
            for idx in 1..=count {
                let mask_id = format!("{row}-cell-{idx}-mask");
                if s.panel.has_node(&mask_id).await {
                    assert_eq!(
                        s.panel.image_source(&mask_id).await.as_deref(),
                        Some("/explorer-media/asterisk.svg")
                    );
                    masks += 1;
                }
            }
        }
        assert_eq!(masks, 22);
        for idx in 1..=6 {
            s.expect_present(&format!("otp-input-code-cell-{idx}-mask"), false)
                .await;
            s.expect_present(&format!("otp-input-code-cell-{idx}-digit"), false)
                .await;
        }
        let custom = s.bounds("otp-input-custom-cell-1").await;
        assert!((custom.width - 55.0).abs() <= 1.0);
        assert!((custom.height - 55.0).abs() <= 1.0);
        let locked = s.bounds("otp-input-locked-cell-1").await;
        assert!((locked.width - 32.0).abs() <= 1.0);
        s.expect_present("otp-input-pairs-cell-3-mask", true).await;

        s.set_masked(false).await;
        s.expect_digits("otp-input-single", "123456").await;
        s.expect_digits("otp-input-pairs", "012345").await;
        s.expect_digits("otp-input-custom", "6543").await;
        s.expect_digits("otp-input-locked", "123456").await;
    }

    pub(super) async fn leading_zero_backspace_mask_and_reveal(&mut self) {
        let mut s = OtpInputSteps::new(self.panel);
        s.open().await;
        s.set_masked(false).await;
        s.act(Input::ClickCell("otp-input-code-cell-1")).await;
        s.act(Input::TypeKeys("012345")).await;
        s.expect_digits("otp-input-code", "012345").await;
        s.expect_text("otp-input-completed", "Value: 012345").await;

        s.act(Input::TypeKeys("9")).await;
        s.expect_digits("otp-input-code", "012345").await;

        s.act(Input::PressKey("backspace")).await;
        s.expect_digits("otp-input-code", "01234").await;
        s.expect_present("otp-input-code-cell-6-digit", false).await;
        s.expect_text("otp-input-completed", "Value: 012345").await;

        s.set_masked(true).await;
        for idx in 1..=5 {
            s.expect_present(&format!("otp-input-code-cell-{idx}-mask"), true)
                .await;
            s.expect_present(&format!("otp-input-code-cell-{idx}-digit"), false)
                .await;
        }
        s.expect_present("otp-input-code-cell-6-mask", false).await;

        s.set_masked(false).await;
        s.expect_digits("otp-input-code", "01234").await;
    }

    pub(super) async fn grouping_and_disabled(&mut self) {
        let mut s = OtpInputSteps::new(self.panel);
        s.open().await;
        s.set_masked(false).await;
        s.act(Input::ClickCell("otp-input-pairs-cell-1")).await;
        for _ in 0..4 {
            s.act(Input::PressKey("backspace")).await;
        }
        s.expect_present("otp-input-pairs-cell-3-digit", false)
            .await;
        s.act(Input::TypeKeys("2")).await;
        s.expect_text("otp-input-pairs-cell-3-digit", "2").await;
        s.expect_digits("otp-input-single", "123456").await;
        s.expect_digits("otp-input-locked", "123456").await;

        s.expect_enabled("otp-input-locked-cell-1", false).await;
        assert!(
            !s.panel
                .act(Input::ClickCell("otp-input-locked-cell-1"))
                .await
        );
        s.act(Input::PressKey("backspace")).await;
        s.act(Input::TypeKeys("9")).await;
        s.expect_digits("otp-input-locked", "123456").await;
    }

    pub(super) async fn full_width_paste_letter_and_sizes(&mut self) {
        let mut s = OtpInputSteps::new(self.panel);
        s.open().await;
        s.set_masked(false).await;
        s.act(Input::ClickCell("otp-input-code-cell-1")).await;
        s.act(Input::TypeKeys("１２３")).await;
        s.expect_digits("otp-input-code", "123").await;

        s.act(Input::TypeKeys("x")).await;
        s.expect_present("otp-input-code-cell-4-digit", false).await;

        for _ in 0..3 {
            s.act(Input::PressKey("backspace")).await;
        }
        s.act(Input::PasteInto("otp-input-code", "654321")).await;
        s.expect_present("otp-input-code-cell-1-digit", false).await;

        s.act(Input::TypeKeys("012345")).await;
        s.set_masked(true).await;
        for (option, expected_side) in [
            (OtpSizeOption::Large, 44.0),
            (OtpSizeOption::XSmall, 24.0),
            (OtpSizeOption::Small, 24.0),
            (OtpSizeOption::Medium, 32.0),
        ] {
            s.select_size(option).await;
            let cell = s.bounds("otp-input-code-cell-1").await;
            let custom = s.bounds("otp-input-custom-cell-1").await;
            assert!((cell.width - expected_side).abs() <= 1.0);
            assert!((custom.width - 55.0).abs() <= 1.0);
            s.expect_text("otp-input-completed", "Value: 012345").await;
        }
        s.set_masked(false).await;
        s.expect_digits("otp-input-code", "012345").await;
        s.act(Input::OpenSizeMenu).await;
        assert!(s.panel.menu_mark("otp-input-size-medium").await.is_some());
    }

    pub(super) async fn headings_and_descriptions(&mut self) {
        let mut s = OtpInputSteps::new(self.panel);
        s.open().await;
        s.expect_text("panel-title", "OtpInput").await;
        s.expect_text(
            "panel-description",
            "Enter short verification and recovery codes with clear grouping and masking controls.",
        )
        .await;
        s.expect_text("otp-input-default-heading", "Default").await;
        s.expect_text(
            "otp-input-default-description",
            "Six cells with masking and value updates.",
        )
        .await;
        s.expect_text("otp-input-grouping-heading", "Grouping")
            .await;
        s.expect_text(
            "otp-input-grouping-description",
            "Cells can be shown as one or several groups.",
        )
        .await;
        s.expect_text("otp-input-custom-heading", "Custom size")
            .await;
        s.expect_text("otp-input-custom-description", "Custom cell dimensions.")
            .await;
        s.expect_text("otp-input-disabled-heading", "Disabled")
            .await;
        s.expect_text(
            "otp-input-disabled-description",
            "Disabled input with a value.",
        )
        .await;
    }
}
