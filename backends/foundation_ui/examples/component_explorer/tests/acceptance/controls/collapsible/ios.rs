//! Run the shared `Collapsible` acceptance scenarios against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    live_protocol::{Check, Input, LiveCollapsiblePanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;

struct IosCollapsible<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosCollapsible<'_> {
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

    fn matches_checked(state: &IosElementState, expected: bool) -> bool {
        if !state.exists {
            return false;
        }
        if expected {
            state.selected || matches!(state.value.as_deref(), Some("1" | "true" | "on"))
        } else {
            !state.selected && matches!(state.value.as_deref(), None | Some("0" | "false" | "off"))
        }
    }

    async fn scroll_to_top(&mut self) {
        for _ in 0..MAX_SCROLL_STEPS {
            if let Ok(state) = self.driver.read_element("collapsible-basic-heading").await {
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
}

impl LiveCollapsiblePanel for IosCollapsible<'_> {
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
                self.driver
                    .wait_for_element(id, &format!("iOS {id} absent"), |state| !state.exists)
                    .await
                    .unwrap_or_else(|error| panic!("Expected iOS {id} absent: {error}"));
            }
            Check::Text(id, expected) => {
                self.wait_for_text(id, expected).await;
            }
            Check::Checked(id, expected) => {
                assert!(
                    self.scroll_to_element(id, false).await,
                    "Scroll iOS checkbox {id} into viewport"
                );
                let description = format!("iOS #{id} checked == {expected}");
                self.driver
                    .wait_for_element(id, &description, |state| {
                        Self::matches_checked(state, expected)
                    })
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
            .open_panel("Collapsible")
            .await
            .expect("Open Collapsible panel on iOS");
        let mut panel = IosCollapsible {
            driver: &mut driver,
        };
        run_scenario(&mut panel, scenario).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_collapsible_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_sections_and_initial_disclosures_render() {
                run_ios_case($mode, Scenario::AllSectionsAndInitialDisclosuresRender);
            }

            #[valtron_test]
            fn basic_faq_and_bottom_triggers_toggle() {
                run_ios_case($mode, Scenario::BasicFaqAndBottomTriggersToggle);
            }

            #[valtron_test]
            fn settings_checkboxes_and_row_actions_toggle() {
                run_ios_case($mode, Scenario::SettingsCheckboxesAndRowActionsToggle);
            }

            #[valtron_test]
            fn nested_tree_and_profile_preserve_state() {
                run_ios_case($mode, Scenario::NestedTreeAndProfilePreserveState);
            }

            #[valtron_test]
            fn theme_toggle_preserves_disclosures() {
                run_ios_case($mode, Scenario::ThemeTogglePreservesDisclosures);
            }
        }
    };
}

ios_collapsible_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_collapsible_scenarios!(on_device, VisualRenderMode::OnDevice);
