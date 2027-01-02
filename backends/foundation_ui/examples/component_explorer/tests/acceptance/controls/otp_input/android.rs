//! Run the shared `OtpInput` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

use super::{
    live_protocol::{Check, Input, LiveOtpInputPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::AndroidExplorerDriver;

const ANDROID_SCROLL_STEPS: usize = 8;

struct AndroidOtpInput {
    driver: AndroidExplorerDriver,
}

impl AndroidOtpInput {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("OtpInput")
            .unwrap_or_else(|error| panic!("Open OtpInput panel on Android: {error}"));
        Self { driver }
    }

    fn is_in_viewport(node: &AndroidUiNode) -> bool {
        node.is_visible() && node.bounds.top >= 0 && node.bounds.bottom < 2240
    }

    fn scroll_to_top(&self) {
        for _ in 0..ANDROID_SCROLL_STEPS {
            if let Some(node) = self
                .driver
                .node("otp-input-size")
                .unwrap_or_else(|error| panic!("Read Android otp-input-size: {error}"))
            {
                if Self::is_in_viewport(&node) {
                    return;
                }
            }
            self.driver
                .scroll_up()
                .unwrap_or_else(|error| panic!("Scroll Android OtpInput up: {error}"));
            self.driver
                .wait_for_settled()
                .unwrap_or_else(|error| panic!("Wait for Android OtpInput settle: {error}"));
        }
    }

    fn find_in_viewport(&self, id: &str) -> Option<AndroidUiNode> {
        if let Some(node) = self
            .driver
            .node(id)
            .unwrap_or_else(|error| panic!("Read Android {id}: {error}"))
        {
            if Self::is_in_viewport(&node) {
                return Some(node);
            }
            if node.is_visible() && node.bounds.top < 0 {
                for _ in 0..ANDROID_SCROLL_STEPS {
                    self.driver
                        .scroll_up()
                        .unwrap_or_else(|error| panic!("Scroll Android up for {id}: {error}"));
                    self.driver
                        .wait_for_settled()
                        .unwrap_or_else(|error| panic!("Wait for Android {id} settle: {error}"));
                    if let Some(updated) = self
                        .driver
                        .node(id)
                        .unwrap_or_else(|error| panic!("Read Android {id}: {error}"))
                    {
                        if Self::is_in_viewport(&updated) {
                            return Some(updated);
                        }
                    }
                }
            }
        }
        let mut node = self
            .driver
            .scroll_to(id)
            .unwrap_or_else(|error| panic!("Scroll Android {id} into view: {error}"));
        for _ in 0..4 {
            if Self::is_in_viewport(&node) {
                return Some(node);
            }
            let dy = if node.bounds.top < 0 {
                -((340 - node.bounds.top).clamp(160, 800))
            } else {
                (node.bounds.top - 340).clamp(160, 800)
            };
            self.driver
                .ui()
                .swipe(540, 1400, 540, 1400 - dy, 650)
                .unwrap_or_else(|error| panic!("Adjust Android viewport for {id}: {error}"));
            self.driver
                .wait_for_settled()
                .unwrap_or_else(|error| panic!("Wait for Android {id} settle: {error}"));
            if let Some(updated) = self
                .driver
                .node(id)
                .unwrap_or_else(|error| panic!("Read Android {id}: {error}"))
            {
                if updated.is_visible() {
                    node = updated;
                }
            }
        }
        Self::is_in_viewport(&node).then_some(node)
    }

    fn ensure_visible(&self, id: &str) -> AndroidUiNode {
        self.find_in_viewport(id).unwrap_or_else(|| {
            panic!("Android element {id} could not be scrolled into viewport [0, 2240)")
        })
    }

    fn tap_id(&self, id: &str) {
        let node = self.ensure_visible(id);
        let (cx, cy) = node.bounds.center();
        self.driver
            .ui()
            .tap_point(cx, cy)
            .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
        self.driver
            .wait_for_settled()
            .unwrap_or_else(|error| panic!("Wait for Android settle after {id}: {error}"));
    }
}

impl LiveOtpInputPanel for AndroidOtpInput {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Tap(id) | Input::TryTapDisabled(id) => self.tap_id(id),
            Input::TypeDigits(input_id, digits) => {
                for (index, ch) in digits.chars().enumerate() {
                    let keycode = format!("KEYCODE_{ch}");
                    let digit_id = format!("{input_id}-cell-{}-digit", index + 1);
                    let mask_id = format!("{input_id}-cell-{}-mask", index + 1);
                    self.driver
                        .press_key(&keycode)
                        .unwrap_or_else(|error| panic!("Press {keycode} on Android: {error}"));
                    self.driver
                        .wait_for(
                            &format!("Android OTP cell {} populated", index + 1),
                            |hierarchy| {
                                (hierarchy.by_id(&digit_id).is_some()
                                    || hierarchy.by_id(&mask_id).is_some())
                                .then_some(())
                            },
                        )
                        .unwrap_or_else(|error| {
                            panic!(
                                "Expected Android {digit_id} or {mask_id} after {keycode}: {error}"
                            )
                        });
                }
            }
            Input::Backspace(_input_id) => {
                self.driver
                    .press_key("KEYCODE_DEL")
                    .unwrap_or_else(|error| panic!("Press KEYCODE_DEL on Android: {error}"));
                self.driver
                    .wait_for_settled()
                    .unwrap_or_else(|error| panic!("Wait for Android backspace settle: {error}"));
            }
            Input::ToggleTheme => {
                self.scroll_to_top();
                let toggle = self
                    .driver
                    .wait_for_id("mobile-theme-toggle")
                    .expect("Locate mobile-theme-toggle");
                let (cx, cy) = toggle.bounds.center();
                self.driver
                    .ui()
                    .tap_point(cx, cy)
                    .expect("Tap Android mobile-theme-toggle");
                self.driver.wait_for_settled().unwrap_or_else(|error| {
                    panic!("Wait for Android theme toggle settle: {error}")
                });
            }
        }
        ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Visible(id) => {
                self.ensure_visible(id);
            }
            Check::Absent(id) => {
                self.driver
                    .wait_for_id_absent(id)
                    .unwrap_or_else(|error| panic!("Expected Android {id} absent: {error}"));
            }
            Check::Text(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(&format!("Android {id} text == {expected:?}"), |hierarchy| {
                        let text = hierarchy.by_id(id)?.effective_text();
                        (text.trim() == expected).then_some(())
                    })
                    .unwrap_or_else(|error| {
                        panic!("Expected Android {id} text {expected:?}: {error}")
                    });
            }
            Check::Disabled(id) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(&format!("Android {id} disabled"), |hierarchy| {
                        let node = hierarchy.by_id(id)?;
                        node.is_disabled().then_some(())
                    })
                    .unwrap_or_else(|error| panic!("Expected Android {id} disabled: {error}"));
            }
            Check::ThemeDark(expected) => {
                self.driver
                    .wait_for(&format!("Android theme dark == {expected}"), |hierarchy| {
                        let label = hierarchy.by_id("mobile-theme-toggle")?.effective_text();
                        let dark = label.trim() == "Light";
                        (dark == expected).then_some(())
                    })
                    .unwrap_or_else(|error| panic!("Verify Android dark={expected}: {error}"));
            }
        }
        ready(())
    }
}

fn run_android_case(mode: VisualRenderMode, scenario: Scenario) {
    block_on_future_scoped(async move {
        let mut panel = AndroidOtpInput::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after OtpInput scenario");
    });
}

macro_rules! android_otp_input_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn initial_sections_and_masks_render() {
                run_android_case($mode, Scenario::InitialSectionsAndMasksRender);
            }

            #[valtron_test]
            fn options_menu_toggles_masking_across_rows() {
                run_android_case($mode, Scenario::OptionsMenuTogglesMaskingAcrossRows);
            }

            #[valtron_test]
            fn typing_digits_completes_default_code_and_backspace_edits() {
                run_android_case(
                    $mode,
                    Scenario::TypingDigitsCompletesDefaultCodeAndBackspaceEdits,
                );
            }

            #[valtron_test]
            fn disabled_otp_row_rejects_interaction() {
                run_android_case($mode, Scenario::DisabledOtpRowRejectsInteraction);
            }

            #[valtron_test]
            fn size_menu_switches_size_and_preserves_values() {
                run_android_case($mode, Scenario::SizeMenuSwitchesSizeAndPreservesValues);
            }

            #[valtron_test]
            fn theme_toggle_preserves_otp_sections() {
                run_android_case($mode, Scenario::ThemeTogglePreservesOtpSections);
            }
        }
    };
}

android_otp_input_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_otp_input_scenarios!(on_device, VisualRenderMode::OnDevice);
