//! Run the shared `OtpInput` acceptance scenarios against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    live_protocol::{Check, Input, LiveOtpInputPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;

struct IosOtpInput<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosOtpInput<'_> {
    fn is_visible_element(state: &IosElementState) -> bool {
        state.exists
            && (state.hittable || !state.enabled)
            && state.frame.is_some_and(|frame| {
                frame.y >= 0.0
                    && frame.y < MAX_VIEWPORT_HEIGHT
                    && frame.width > 0.0
                    && frame.height > 0.0
            })
    }

    async fn scroll_to_top(&mut self) {
        for _ in 0..MAX_SCROLL_STEPS {
            if let Ok(state) = self.driver.read_element("otp-input-size").await {
                if Self::is_visible_element(&state) {
                    return;
                }
            }
            let _ = self.driver.scroll("down", None).await;
            let _ = self.driver.wait_settled().await;
        }
    }

    async fn scroll_to_element(&mut self, id: &str) -> bool {
        if let Ok(state) = self.driver.read_element(id).await {
            if Self::is_visible_element(&state) {
                return true;
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let direction = match self.driver.read_element(id).await {
                Ok(state) if Self::is_visible_element(&state) => return true,
                Ok(state) if state.exists && state.frame.is_some_and(|frame| frame.y < 0.0) => {
                    "down"
                }
                _ => "up",
            };
            let _ = self.driver.scroll(direction, None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_visible_element(&state) {
                    return true;
                }
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let _ = self.driver.scroll("down", None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_visible_element(&state) {
                    return true;
                }
            }
        }
        false
    }

    async fn wait_for_text(&mut self, id: &str, expected: &str) {
        assert!(
            self.scroll_to_element(id).await,
            "Scroll iOS element {id} into viewport"
        );
        let description = format!("iOS #{id} text == {expected:?}");
        self.driver
            .wait_for_element(id, &description, |state| {
                state.exists
                    && (state.label.trim() == expected
                        || state.value.as_deref().map(str::trim) == Some(expected))
            })
            .await
            .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
    }
}

impl LiveOtpInputPanel for IosOtpInput<'_> {
    async fn act(&mut self, input: Input) {
        match input {
            Input::Tap(id) => {
                assert!(
                    self.scroll_to_element(id).await,
                    "Scroll iOS element {id} into viewport before tapping"
                );
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
                let _ = self.driver.wait_settled().await;
            }
            Input::TryTapDisabled(id) => {
                assert!(
                    self.scroll_to_element(id).await,
                    "Scroll disabled iOS element {id} into viewport"
                );
                let _ = self.driver.tap(id).await;
                let _ = self.driver.wait_settled().await;
            }
            Input::TypeDigits(input_id, digits) => {
                for ch in digits.chars() {
                    let digit = ch.to_string();
                    self.driver
                        .type_text(input_id, &digit)
                        .await
                        .unwrap_or_else(|error| {
                            panic!("Type {digit:?} into iOS {input_id}: {error}")
                        });
                    let _ = self.driver.wait_settled().await;
                }
            }
            Input::Backspace(input_id) => {
                self.driver
                    .type_text(input_id, "\u{8}")
                    .await
                    .unwrap_or_else(|error| panic!("Backspace on iOS {input_id}: {error}"));
                let _ = self.driver.wait_settled().await;
            }
            Input::ToggleTheme => {
                self.scroll_to_top().await;
                self.driver
                    .tap("ewe-appearance-toggle")
                    .await
                    .expect("Tap iOS ewe-appearance-toggle");
                let _ = self.driver.wait_settled().await;
            }
        }
    }

    async fn verify(&mut self, check: Check) {
        match check {
            Check::Visible(id) => {
                assert!(
                    self.scroll_to_element(id).await,
                    "Expected iOS element {id} visible in viewport"
                );
            }
            Check::Absent(id) => {
                let description = format!("iOS #{id} absent");
                self.driver
                    .wait_for_element(id, &description, |state| !state.exists)
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::Text(id, expected) => {
                self.wait_for_text(id, expected).await;
            }
            Check::Disabled(id) => {
                assert!(
                    self.scroll_to_element(id).await,
                    "Scroll iOS element {id} into viewport to verify disabled"
                );
                let description = format!("iOS #{id} disabled");
                self.driver
                    .wait_for_element(id, &description, |state| state.exists && !state.enabled)
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::ThemeDark(expected) => {
                let description = format!("iOS theme dark == {expected}");
                self.driver
                    .wait_for_element("ewe-appearance-toggle", &description, |state| {
                        state.exists
                            && state.label.to_ascii_lowercase().contains("light") == expected
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
        }
    }
}

fn run_ios_case(mode: VisualRenderMode, scenario: Scenario) {
    block_on_future_scoped(async move {
        let mut driver = IosExplorerDriver::start(mode)
            .await
            .unwrap_or_else(|error| panic!("Start iOS Explorer ({mode:?}): {error}"));
        driver
            .open_panel("OtpInput")
            .await
            .expect("Open OtpInput panel on iOS");
        let mut panel = IosOtpInput {
            driver: &mut driver,
        };
        run_scenario(&mut panel, scenario).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_otp_input_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn initial_sections_and_masks_render() {
                run_ios_case($mode, Scenario::InitialSectionsAndMasksRender);
            }

            #[valtron_test]
            fn options_menu_toggles_masking_across_rows() {
                run_ios_case($mode, Scenario::OptionsMenuTogglesMaskingAcrossRows);
            }

            #[valtron_test]
            fn typing_digits_completes_default_code_and_backspace_edits() {
                run_ios_case(
                    $mode,
                    Scenario::TypingDigitsCompletesDefaultCodeAndBackspaceEdits,
                );
            }

            #[valtron_test]
            fn disabled_otp_row_rejects_interaction() {
                run_ios_case($mode, Scenario::DisabledOtpRowRejectsInteraction);
            }

            #[valtron_test]
            fn size_menu_switches_size_and_preserves_values() {
                run_ios_case($mode, Scenario::SizeMenuSwitchesSizeAndPreservesValues);
            }

            #[valtron_test]
            fn theme_toggle_preserves_otp_sections() {
                run_ios_case($mode, Scenario::ThemeTogglePreservesOtpSections);
            }
        }
    };
}

ios_otp_input_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_otp_input_scenarios!(on_device, VisualRenderMode::OnDevice);
