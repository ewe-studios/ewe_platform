//! Run the shared `Picker` acceptance scenarios against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    live_protocol::{Check, Input, LivePickerPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;

struct IosPicker<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosPicker<'_> {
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
            if let Ok(state) = self
                .driver
                .read_element("picker-card-open-file-title")
                .await
            {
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
            "Scroll iOS #{id} into viewport before reading text"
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

impl LivePickerPanel for IosPicker<'_> {
    async fn act(&mut self, input: Input) {
        match input {
            Input::Observe => {}
            Input::Tap(id) | Input::SelectOption(id) => {
                assert!(
                    self.scroll_to_element(id, true).await,
                    "Locate hittable iOS {id}"
                );
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
            }
            Input::DismissDropdown => {
                if self
                    .scroll_to_element("picker-dropdown-dismiss", true)
                    .await
                {
                    self.driver
                        .tap("picker-dropdown-dismiss")
                        .await
                        .unwrap_or_else(|error| panic!("Tap iOS picker-dropdown-dismiss: {error}"));
                } else {
                    assert!(
                        self.scroll_to_element("picker-dropdown-trigger", true)
                            .await,
                        "Locate hittable iOS picker-dropdown-trigger"
                    );
                    self.driver
                        .tap("picker-dropdown-trigger")
                        .await
                        .unwrap_or_else(|error| {
                            panic!("Toggle iOS picker-dropdown-trigger: {error}")
                        });
                }
            }
            Input::ToggleTheme => {
                self.scroll_to_top().await;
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
            Check::Description(expected) => {
                self.wait_for_text("panel-description", expected).await;
            }
            Check::ElementVisible(id) => {
                let visible = self.scroll_to_element(id, false).await;
                assert!(visible, "Expected iOS element {id} to be visible");
            }
            Check::ElementPresent(id, expected) => {
                if expected {
                    assert!(
                        self.scroll_to_element(id, false).await,
                        "Expected iOS {id} visible in viewport"
                    );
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
            Check::TextEquals(id, expected) => self.wait_for_text(id, expected).await,
            Check::IsDark(expected) => {
                self.scroll_to_top().await;
                assert!(
                    self.scroll_to_element("ewe-appearance-toggle", false).await,
                    "Locate iOS ewe-appearance-toggle"
                );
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
            .open_panel("Picker")
            .await
            .expect("Open Picker panel on iOS");
        let mut panel = IosPicker {
            driver: &mut driver,
        };
        run_scenario(&mut panel, scenario).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_picker_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_nine_cards_and_defaults() {
                run_ios_case($mode, Scenario::AllNineCardsAndDefaults);
            }

            #[valtron_test]
            fn native_dropdown_selection_and_dismiss() {
                run_ios_case($mode, Scenario::NativeDropdownSelectionAndDismiss);
            }

            #[valtron_test]
            fn notifications_and_triggers() {
                run_ios_case($mode, Scenario::NotificationsAndTriggers);
            }

            #[valtron_test]
            fn theme_toggle() {
                run_ios_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

ios_picker_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_picker_scenarios!(on_device, VisualRenderMode::OnDevice);
