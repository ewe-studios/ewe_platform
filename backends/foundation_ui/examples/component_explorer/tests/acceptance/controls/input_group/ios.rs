//! Run the shared `InputGroup` acceptance scenarios against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    live_protocol::{Check, Input, LiveInputGroupPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 20;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;

fn placeholder_for(id: &str) -> Option<&'static str> {
    match id {
        "input-group-default-search" => Some("Search components..."),
        "input-group-menu-filename" => Some("Enter file name"),
        "input-group-actions-project" => Some("Enter a project name"),
        "input-group-validation-email" => Some("you@example.com"),
        _ => None,
    }
}

struct IosInputGroup<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosInputGroup<'_> {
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
            if let Ok(state) = self
                .driver
                .read_element("input-group-default-heading")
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

impl LiveInputGroupPanel for IosInputGroup<'_> {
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
            Input::TypeText(id, text) => {
                assert!(
                    self.scroll_to_element(id).await,
                    "Scroll iOS element {id} into viewport before typing"
                );
                let _ = self.driver.clear_text(id).await;
                if !text.is_empty() {
                    self.driver
                        .type_text(id, text)
                        .await
                        .unwrap_or_else(|error| panic!("Type into iOS {id}: {error}"));
                }
                let _ = self.driver.wait_settled().await;
            }
            Input::SubmitText(id, text) => {
                assert!(
                    self.scroll_to_element(id).await,
                    "Scroll iOS element {id} into viewport before submitting"
                );
                let _ = self.driver.clear_text(id).await;
                if !text.is_empty() {
                    self.driver
                        .type_text(id, text)
                        .await
                        .unwrap_or_else(|error| panic!("Type into iOS {id}: {error}"));
                }
                self.driver
                    .press_key("enter")
                    .await
                    .unwrap_or_else(|error| panic!("Press Enter on iOS {id}: {error}"));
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
            Check::Draft(id, expected) => {
                assert!(
                    self.scroll_to_element(id).await,
                    "Scroll iOS element {id} into viewport to verify draft"
                );
                let description = format!("iOS #{id} draft == {expected:?}");
                self.driver
                    .wait_for_element(id, &description, |state| {
                        if !state.exists {
                            return false;
                        }
                        if expected.is_empty() {
                            return state.value.as_deref().is_none_or(|val| {
                                val.is_empty() || placeholder_for(id) == Some(val)
                            });
                        }
                        state.value.as_deref() == Some(expected) || state.label == expected
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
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
            Check::Enabled(id) => {
                assert!(
                    self.scroll_to_element(id).await,
                    "Scroll iOS element {id} into viewport to verify enabled"
                );
                let description = format!("iOS #{id} enabled");
                self.driver
                    .wait_for_element(id, &description, |state| state.exists && state.enabled)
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
            .open_panel("InputGroup")
            .await
            .expect("Open InputGroup panel on iOS");
        let mut panel = IosInputGroup {
            driver: &mut driver,
        };
        run_scenario(&mut panel, scenario).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_input_group_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn initial_sections_and_default_search_render() {
                run_ios_case($mode, Scenario::InitialSectionsAndDefaultSearchRender);
            }

            #[valtron_test]
            fn text_addons_and_buttons_work() {
                run_ios_case($mode, Scenario::TextAddonsAndButtonsWork);
            }

            #[valtron_test]
            fn dropdown_menus_and_popover_work() {
                run_ios_case($mode, Scenario::DropdownMenusAndPopoverWork);
            }

            #[valtron_test]
            fn actions_shortcut_validation_and_disabled_states() {
                run_ios_case($mode, Scenario::ActionsShortcutValidationAndDisabledStates);
            }

            #[valtron_test]
            fn composers_form_and_chat_work() {
                run_ios_case($mode, Scenario::ComposersFormAndChatWork);
            }

            #[valtron_test]
            fn theme_toggle_preserves_input_group_sections() {
                run_ios_case($mode, Scenario::ThemeTogglePreservesInputGroupSections);
            }
        }
    };
}

ios_input_group_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_input_group_scenarios!(on_device, VisualRenderMode::OnDevice);
