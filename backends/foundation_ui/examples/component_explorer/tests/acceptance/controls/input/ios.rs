//! Run the shared `Input` acceptance scenarios against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    live_protocol::{Check, Input, LiveInputPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;

const SIZE_IDS: [&str; 4] = [
    "input-story-size-xsmall",
    "input-story-size-small",
    "input-story-size-medium",
    "input-story-size-large",
];

fn placeholder_for(id: &str) -> Option<&'static str> {
    match id {
        "input-default-2" => Some("Enter text here..."),
        "input-state-password" => Some("Enter your password..."),
        "input-prefix" => Some("Search some thing..."),
        "input-both" => Some("This input have prefix and suffix."),
        "input-suffix" => Some("This input only support [a-zA-Z0-9] characters."),
        "input-complete" => Some("Search account..."),
        "input-escape" => Some("Enter text and clear it by pressing ESC"),
        _ => None,
    }
}

struct IosInput<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosInput<'_> {
    fn is_on_screen(state: &IosElementState) -> bool {
        state.exists
            && (state.hittable || !state.enabled)
            && state.frame.is_some_and(|frame| {
                frame.y >= 0.0
                    && frame.y < MAX_VIEWPORT_HEIGHT
                    && frame.width > 0.0
                    && frame.height > 0.0
            })
    }

    async fn scroll_to_element(&mut self, id: &str) -> bool {
        if let Ok(state) = self.driver.read_element(id).await {
            if Self::is_on_screen(&state) {
                return true;
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let direction = match self.driver.read_element(id).await {
                Ok(state) if Self::is_on_screen(&state) => return true,
                Ok(state) if state.exists && state.frame.is_some_and(|frame| frame.y < 0.0) => {
                    "down"
                }
                _ => "up",
            };
            let _ = self.driver.scroll(direction, None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_on_screen(&state) {
                    return true;
                }
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let _ = self.driver.scroll("down", None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_on_screen(&state) {
                    return true;
                }
            }
        }
        false
    }

    async fn wait_for_text(&mut self, id: &str, expected: &str) {
        let _ = self.scroll_to_element(id).await;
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
        let _ = self.scroll_to_element(menu_id).await;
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
}

impl LiveInputPanel for IosInput<'_> {
    async fn act(&mut self, input: Input) {
        match input {
            Input::Observe => {}
            Input::OpenSizes => {
                let _ = self.scroll_to_element("input-story-size").await;
                self.driver
                    .tap("input-story-size")
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS input-story-size: {error}"));
            }
            Input::ChooseSize(size) => {
                let id = size.id();
                let _ = self.scroll_to_element(id).await;
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
            }
            Input::Tap(id) => {
                let _ = self.scroll_to_element(id).await;
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
            }
            Input::TypeText(id, text) => {
                let _ = self.scroll_to_element(id).await;
                let _ = self.driver.clear_text(id).await;
                self.driver
                    .type_text(id, text)
                    .await
                    .unwrap_or_else(|error| panic!("Type into iOS {id}: {error}"));
            }
            Input::SubmitText(id, text) => {
                let _ = self.scroll_to_element(id).await;
                let _ = self.driver.clear_text(id).await;
                self.driver
                    .type_text(id, text)
                    .await
                    .unwrap_or_else(|error| panic!("Type into iOS {id}: {error}"));
                self.driver
                    .press_key("enter")
                    .await
                    .unwrap_or_else(|error| panic!("Press Enter on iOS {id}: {error}"));
            }
            Input::ToggleTheme => {
                let _ = self.scroll_to_element("ewe-appearance-toggle").await;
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
            Check::SizeLabel(expected) => self.wait_for_text("input-story-size", expected).await,
            Check::ElementVisible(id) => {
                let visible = self.scroll_to_element(id).await;
                assert!(visible, "Expected iOS element {id} to be visible");
            }
            Check::ElementAbsent(id) => {
                let description = format!("iOS {id} absent");
                self.driver
                    .wait_for_element(id, &description, |state| !state.exists)
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::SizesMenu(expected) => {
                self.verify_checkable_menu("input-story-size-menu", &SIZE_IDS, expected)
                    .await;
            }
            Check::SizeMenuClosed => {
                self.driver
                    .wait_for_element(
                        "input-story-size-menu",
                        "iOS input-story-size-menu closed",
                        |state| !state.exists,
                    )
                    .await
                    .unwrap_or_else(|error| panic!("Expected iOS size menu closed: {error}"));
            }
            Check::TextEquals(id, expected) => self.wait_for_text(id, expected).await,
            Check::TextContains(id, expected) => {
                let _ = self.scroll_to_element(id).await;
                let description = format!("iOS #{id} contains {expected:?}");
                self.driver
                    .wait_for_element(id, &description, |state| {
                        state.exists
                            && (state.label.contains(expected)
                                || state
                                    .value
                                    .as_deref()
                                    .is_some_and(|val| val.contains(expected)))
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::FieldValue(id, expected) => {
                let _ = self.scroll_to_element(id).await;
                let description = format!("iOS #{id} value == {expected:?}");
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
            Check::FieldEnabled(id, expected) => {
                let _ = self.scroll_to_element(id).await;
                let description = format!("iOS {id} enabled == {expected}");
                self.driver
                    .wait_for_element(id, &description, |state| {
                        state.exists && state.enabled == expected
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::FieldMasked(id, _) | Check::FieldReadOnly(id, _) => {
                let visible = self.scroll_to_element(id).await;
                assert!(visible, "Expected iOS element {id} to be visible");
            }
            Check::FieldPlaceholder(id, expected) => {
                let _ = self.scroll_to_element(id).await;
                let description = format!("iOS #{id} placeholder == {expected:?}");
                self.driver
                    .wait_for_element(id, &description, |state| {
                        state.exists
                            && (state.value.as_deref() == Some(expected) || state.label == expected)
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::IsDark(expected) => {
                let _ = self.scroll_to_element("ewe-appearance-toggle").await;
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
            .open_panel("Input")
            .await
            .expect("Open Input panel on iOS");
        let mut panel = IosInput {
            driver: &mut driver,
        };
        run_scenario(&mut panel, scenario).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_input_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_cards_and_variants_render() {
                run_ios_case($mode, Scenario::AllCardsAndVariants);
            }

            #[valtron_test]
            fn toolbar_size_menu_switches_every_size() {
                run_ios_case($mode, Scenario::ToolbarSizes);
            }

            #[valtron_test]
            fn default_clear_typing_and_password_reveal() {
                run_ios_case($mode, Scenario::DefaultClearAndPassword);
            }

            #[valtron_test]
            fn prefix_format_validation_and_escape_clear() {
                run_ios_case($mode, Scenario::PrefixFormatAndEscape);
            }

            #[valtron_test]
            fn context_menu_tokens_list_and_completion() {
                run_ios_case($mode, Scenario::ContextTokensAndMenus);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_ios_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

ios_input_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_input_scenarios!(on_device, VisualRenderMode::OnDevice);
