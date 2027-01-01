//! Run the shared `GroupBox` acceptance scenarios against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    live_protocol::{Check, Input, LiveGroupBoxPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;

struct IosGroupBox<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosGroupBox<'_> {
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

    async fn scroll_to_top(&mut self) {
        for _ in 0..MAX_SCROLL_STEPS {
            if let Ok(state) = self.driver.read_element("group-box-default-heading").await {
                if Self::is_visible_element(&state) {
                    return;
                }
            }
            let _ = self.driver.scroll("down", None).await;
            let _ = self.driver.wait_settled().await;
        }
    }

    async fn scroll_to_element(&mut self, id: &str, require_hittable: bool) -> bool {
        let ready = if require_hittable {
            Self::is_tappable_element
        } else {
            Self::is_visible_element
        };
        if let Ok(state) = self.driver.read_element(id).await {
            if ready(&state) {
                return true;
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let direction = match self.driver.read_element(id).await {
                Ok(state) if ready(&state) => return true,
                Ok(state) if state.exists && state.frame.is_some_and(|frame| frame.y < 0.0) => {
                    "down"
                }
                _ => "up",
            };
            let _ = self.driver.scroll(direction, None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if ready(&state) {
                    return true;
                }
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let _ = self.driver.scroll("down", None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if ready(&state) {
                    return true;
                }
            }
        }
        false
    }

    async fn wait_for_text(&mut self, id: &str, expected: &str) {
        assert!(
            self.scroll_to_element(id, false).await,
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

    async fn wait_for_checked(&mut self, id: &str, expected: bool) {
        assert!(
            self.scroll_to_element(id, false).await,
            "Scroll iOS control {id} into viewport"
        );
        let description = format!("iOS #{id} checked == {expected}");
        self.driver
            .wait_for_element(id, &description, |state| {
                if !state.exists {
                    return false;
                }
                let checked = state.selected
                    || matches!(
                        state.value.as_deref().map(str::trim),
                        Some("1" | "true" | "on" | "On" | "Selected")
                    );
                checked == expected
            })
            .await
            .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
    }
}

impl LiveGroupBoxPanel for IosGroupBox<'_> {
    async fn act(&mut self, input: Input) {
        match input {
            Input::Click(id) => {
                assert!(
                    self.scroll_to_element(id, true).await,
                    "Scroll iOS element {id} into tappable viewport"
                );
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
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
                    self.scroll_to_element(id, false).await,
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
            Check::Checked(id, expected) => {
                self.wait_for_checked(id, expected).await;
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
            .open_panel("GroupBox")
            .await
            .expect("Open GroupBox panel on iOS");
        let mut panel = IosGroupBox {
            driver: &mut driver,
        };
        run_scenario(&mut panel, scenario).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_group_box_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_sections_and_initial_states_render() {
                run_ios_case($mode, Scenario::AllSectionsAndInitialStatesRender);
            }

            #[valtron_test]
            fn default_checkboxes_and_save_preserve_independent_state() {
                run_ios_case(
                    $mode,
                    Scenario::DefaultCheckboxesAndSavePreserveIndependentState,
                );
            }

            #[valtron_test]
            fn filled_and_without_title_switches_operate_independently() {
                run_ios_case(
                    $mode,
                    Scenario::FilledAndWithoutTitleSwitchesOperateIndependently,
                );
            }

            #[valtron_test]
            fn outlined_appearance_radios_switch_exclusively() {
                run_ios_case($mode, Scenario::OutlinedAppearanceRadiosSwitchExclusively);
            }

            #[valtron_test]
            fn theme_toggle_preserves_group_box_sections() {
                run_ios_case($mode, Scenario::ThemeTogglePreservesGroupBoxSections);
            }
        }
    };
}

ios_group_box_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_group_box_scenarios!(on_device, VisualRenderMode::OnDevice);
