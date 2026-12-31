//! Run the shared `Tooltip` acceptance scenarios against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    live_protocol::{Check, Input, LiveTooltipPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;

struct IosTooltip<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosTooltip<'_> {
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
}

impl LiveTooltipPanel for IosTooltip<'_> {
    async fn act(&mut self, input: Input) {
        match input {
            Input::Observe | Input::Hover(_) | Input::Focus(_) | Input::Blur(_) => {}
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
            Check::Description(expected) => {
                self.wait_for_text("panel-description", expected).await;
            }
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
            Check::TextEquals(id, expected) => self.wait_for_text(id, expected).await,
            Check::Checked(id, expected) => {
                let _ = self.scroll_to_element(id, false).await;
                let description = format!("iOS #{id} checked == {expected}");
                self.driver
                    .wait_for_element(id, &description, |state| {
                        Self::matches_checked(state, expected)
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::HintHiddenFromTouch(hint_id) => {
                self.driver
                    .wait_for_element(hint_id, &format!("iOS #{hint_id} hidden"), |state| {
                        !state.exists
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected iOS {hint_id} hidden: {error}"));
            }
            Check::HintRevealed { .. } | Check::HintHiddenOnWeb(_) => {}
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
            .open_panel("Tooltip")
            .await
            .expect("Open Tooltip panel on iOS");
        let mut panel = IosTooltip {
            driver: &mut driver,
        };
        run_scenario(&mut panel, scenario).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_tooltip_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_cards_and_variants_render() {
                run_ios_case($mode, Scenario::AllCardsAndVariants);
            }

            #[valtron_test]
            fn hover_and_focus_hints_stay_hidden_on_touch() {
                run_ios_case($mode, Scenario::HintsAndPlacements);
            }

            #[valtron_test]
            fn selection_toggles_and_clipboard_keep_working() {
                run_ios_case($mode, Scenario::SelectionTogglesAndClipboard);
            }

            #[valtron_test]
            fn removing_and_restoring_trigger_updates_view() {
                run_ios_case($mode, Scenario::RemoveAndRestoreTrigger);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_ios_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

ios_tooltip_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_tooltip_scenarios!(on_device, VisualRenderMode::OnDevice);
