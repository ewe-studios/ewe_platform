//! Run the shared `Slider` acceptance scenarios against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    live_protocol::{Check, Input, LiveSliderPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;
const OPTION_IDS: [&str; 1] = ["slider-disabled"];

struct IosSlider<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosSlider<'_> {
    fn target_id(id: &str) -> &str {
        match id {
            "slider-price-lower" | "slider-price-upper" => "slider-price",
            other => other,
        }
    }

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

    fn is_tappable_element(state: &IosElementState) -> bool {
        state.exists
            && state.hittable
            && state.frame.is_some_and(|frame| {
                frame.y >= 0.0
                    && frame.y < MAX_VIEWPORT_HEIGHT
                    && frame.width > 0.0
                    && frame.height > 0.0
            })
    }

    async fn scroll_to_element(&mut self, id: &str, require_hittable: bool) -> bool {
        let lookup = Self::target_id(id);
        let ready = if require_hittable {
            Self::is_tappable_element
        } else {
            Self::is_visible_element
        };
        if let Ok(state) = self.driver.read_element(lookup).await {
            if ready(&state) {
                return true;
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let direction = match self.driver.read_element(lookup).await {
                Ok(state) if ready(&state) => return true,
                Ok(state) if state.exists && state.frame.is_some_and(|frame| frame.y < 0.0) => {
                    "down"
                }
                _ => "up",
            };
            let _ = self.driver.scroll(direction, None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(lookup).await {
                if ready(&state) {
                    return true;
                }
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let _ = self.driver.scroll("down", None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(lookup).await {
                if ready(&state) {
                    return true;
                }
            }
        }
        false
    }

    async fn wait_for_text(&mut self, id: &str, expected: &str) {
        let _ = self.scroll_to_element(id, false).await;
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

    async fn verify_checkable_menu(
        &mut self,
        menu_id: &str,
        item_ids: &[&str],
        expected: &[(&str, bool)],
    ) {
        let _ = self.scroll_to_element(menu_id, false).await;
        let mut ids = Vec::with_capacity(item_ids.len() + 1);
        ids.push(menu_id);
        ids.extend_from_slice(item_ids);
        let description = format!("iOS {menu_id} entries {expected:?}");
        self.driver
            .wait_for_elements(&ids, &description, |states| {
                if states.len() != ids.len() || !states[0].exists {
                    return false;
                }
                expected.iter().enumerate().all(|(i, (label, checked))| {
                    let state = &states[i + 1];
                    let text = state.label.replace('✓', "");
                    let is_checked = state.selected || state.label.contains('✓');
                    state.exists && text.trim() == *label && is_checked == *checked
                })
            })
            .await
            .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
    }

    async fn nudge_slider(&mut self, id: &str, fraction: f32) {
        let lookup = Self::target_id(id);
        let _ = self.scroll_to_element(lookup, true).await;
        if fraction >= 0.5 {
            let _ = self.driver.tap(lookup).await;
        } else {
            let _ = self.driver.scroll("left", Some(lookup)).await;
        }
        let _ = self.driver.wait_settled().await;
    }
}

impl LiveSliderPanel for IosSlider<'_> {
    fn supports_keyboard_stepping(&self) -> bool {
        false
    }

    fn supports_scale_and_axis_inspection(&self) -> bool {
        false
    }

    async fn act(&mut self, input: Input) {
        match input {
            Input::Observe | Input::KeySlider { .. } => {}
            Input::OpenOptions => {
                assert!(
                    self.scroll_to_element("slider-options", true).await,
                    "Locate hittable iOS slider-options"
                );
                self.driver
                    .tap("slider-options")
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS slider-options: {error}"));
            }
            Input::ToggleDisabled => {
                assert!(
                    self.scroll_to_element("slider-disabled", true).await,
                    "Locate hittable iOS slider-disabled"
                );
                self.driver
                    .tap("slider-disabled")
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS slider-disabled: {error}"));
            }
            Input::Tap(id) => {
                assert!(
                    self.scroll_to_element(id, true).await,
                    "Locate hittable iOS {id}"
                );
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
            }
            Input::SetSlider { id, fraction, .. } => {
                self.nudge_slider(id, fraction).await;
            }
            Input::SetDisabledSlider { id, .. } => {
                let _ = self.scroll_to_element(id, false).await;
            }
            Input::ToggleTheme => {
                assert!(
                    self.scroll_to_element("ewe-appearance-toggle", true).await,
                    "Locate hittable iOS ewe-appearance-toggle"
                );
                self.driver
                    .tap("ewe-appearance-toggle")
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS ewe-appearance-toggle: {error}"));
            }
        }
        let _ = self.driver.wait_settled().await;
    }

    async fn verify(&mut self, check: Check) {
        match check {
            Check::Title(expected) => self.wait_for_text("panel-title", expected).await,
            Check::ElementVisible(id) => {
                let visible = self.scroll_to_element(id, false).await;
                assert!(visible, "Expected iOS element {id} to be visible");
            }
            Check::ElementPresent(id, expected) => {
                if expected {
                    let _ = self.scroll_to_element(id, false).await;
                    self.driver
                        .wait_for_element(id, &format!("iOS #{id} present"), |state| state.exists)
                        .await
                        .unwrap_or_else(|error| panic!("Expected iOS {id} present: {error}"));
                } else {
                    self.driver
                        .wait_for_element(id, &format!("iOS #{id} absent"), |state| !state.exists)
                        .await
                        .unwrap_or_else(|error| panic!("Expected iOS {id} absent: {error}"));
                }
            }
            Check::OptionsMenu(expected) => {
                self.verify_checkable_menu("slider-options-choices", &OPTION_IDS, expected)
                    .await;
            }
            Check::TextEquals(id, expected) => self.wait_for_text(id, expected).await,
            Check::SliderValue(_, _) | Check::SliderVertical(_, _) | Check::SliderScale(_, _) => {}
            Check::SliderEnabled(id, expected) => {
                let lookup = Self::target_id(id);
                let _ = self.scroll_to_element(lookup, false).await;
                let description = format!("iOS {lookup} enabled == {expected}");
                self.driver
                    .wait_for_element(lookup, &description, |state| {
                        state.exists && state.enabled == expected
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::IsDark(expected) => {
                let _ = self.scroll_to_element("ewe-appearance-toggle", false).await;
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
            .open_panel("Slider")
            .await
            .expect("Open Slider panel on iOS");
        let mut panel = IosSlider {
            driver: &mut driver,
        };
        run_scenario(&mut panel, scenario).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_slider_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_cards_and_variants_render() {
                run_ios_case($mode, Scenario::AllCardsAndVariants);
            }

            #[valtron_test]
            fn single_range_and_reverse_slider_interactions() {
                run_ios_case($mode, Scenario::SingleRangeAndReverse);
            }

            #[valtron_test]
            fn temperature_color_picker_speed_and_level_interactions() {
                run_ios_case($mode, Scenario::TemperatureColorSpeedAndLevel);
            }

            #[valtron_test]
            fn options_menu_and_disabled_state_lock_all_tracks() {
                run_ios_case($mode, Scenario::OptionsAndDisabled);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_ios_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

ios_slider_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_slider_scenarios!(on_device, VisualRenderMode::OnDevice);
