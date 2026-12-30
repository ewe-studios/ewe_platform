//! Run the shared `Button` acceptance scenarios against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    live_protocol::{Check, Input, LiveButtonPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;

const MENU_IDS: [&str; 2] = ["story-size-choices", "button-options-choices"];

const SIZE_IDS: [&str; 4] = [
    "button-size-xs",
    "button-size-small",
    "button-size-medium",
    "button-size-large",
];

const OPTION_IDS: [&str; 6] = [
    "button-option-disabled",
    "button-option-loading",
    "button-option-selected",
    "button-option-compact",
    "button-option-shadow",
    "button-option-multiple",
];

struct IosButton<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosButton<'_> {
    fn is_on_screen(state: &IosElementState) -> bool {
        state.exists
            && (state.hittable || !state.enabled)
            && state
                .frame
                .is_some_and(|frame| frame.y >= 0.0 && frame.width > 0.0 && frame.height > 0.0)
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
        self.driver
            .read_element(id)
            .await
            .is_ok_and(|state| state.exists)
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

    async fn verify_menus_closed(&mut self) {
        self.driver
            .wait_for_elements(&MENU_IDS, "all iOS Button menus closed", |states| {
                states.iter().all(|state| !state.exists)
            })
            .await
            .unwrap_or_else(|error| panic!("Expected all iOS Button menus closed: {error}"));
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

impl LiveButtonPanel for IosButton<'_> {
    async fn act(&mut self, input: Input) {
        match input {
            Input::Observe => {}
            Input::OpenSizes => {
                let _ = self.scroll_to_element("story-size").await;
                self.driver
                    .tap("story-size")
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS story-size: {error}"));
            }
            Input::ChooseSize(size) => {
                let id = size.id();
                let _ = self.scroll_to_element(id).await;
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
            }
            Input::OpenOptions => {
                let _ = self.scroll_to_element("button-options").await;
                self.driver
                    .tap("button-options")
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS button-options: {error}"));
            }
            Input::ToggleMenuOption(option) => {
                let id = option.menu_id();
                let _ = self.scroll_to_element(id).await;
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
            }
            Input::ToggleSelectionChip(option) => {
                let id = option.chip_id();
                let _ = self.scroll_to_element(id).await;
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
            }
            Input::ActivateButton(id) => {
                let _ = self.scroll_to_element(id).await;
                let _ = self.driver.tap(id).await;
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
            Check::SizeLabel(expected) => self.wait_for_text("story-size", expected).await,
            Check::ElementVisible(id) => {
                let visible = self.scroll_to_element(id).await;
                assert!(visible, "Expected iOS element {id} to be visible");
            }
            Check::SizesMenu(expected) => {
                self.verify_checkable_menu("story-size-choices", &SIZE_IDS, expected)
                    .await;
            }
            Check::OptionsMenu(expected) => {
                self.verify_checkable_menu("button-options-choices", &OPTION_IDS, expected)
                    .await;
            }
            Check::MenusClosed => self.verify_menus_closed().await,
            Check::ButtonLabel(id, expected) => self.wait_for_text(id, expected).await,
            Check::ButtonEnabled(id, expected) => {
                let _ = self.scroll_to_element(id).await;
                let description = format!("iOS {id} enabled == {expected}");
                self.driver
                    .wait_for_element(id, &description, |state| {
                        state.exists && state.enabled == expected
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::ButtonSelected(id, expected) => {
                let _ = self.scroll_to_element(id).await;
                let description = format!("iOS {id} selected == {expected}");
                self.driver
                    .wait_for_element(id, &description, |state| {
                        state.exists && state.selected == expected
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::SpinnerVisible(id, expected) => {
                if expected {
                    let _ = self.scroll_to_element(id).await;
                }
                let description = format!("iOS {id} present == {expected}");
                self.driver
                    .wait_for_element(id, &description, |state| state.exists == expected)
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
            .open_panel("Button")
            .await
            .expect("Open Button panel on iOS");
        let mut panel = IosButton {
            driver: &mut driver,
        };
        run_scenario(&mut panel, scenario).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_button_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_cards_and_variants_render_and_activate() {
                run_ios_case($mode, Scenario::AllCardsAndVariants);
            }

            #[valtron_test]
            fn toolbar_size_menu_switches_every_size() {
                run_ios_case($mode, Scenario::ToolbarSizes);
            }

            #[valtron_test]
            fn options_menu_disabled_and_loading_states_apply_across_variants() {
                run_ios_case($mode, Scenario::OptionsDisabledAndLoading);
            }

            #[valtron_test]
            fn selection_group_shadow_and_multiple_mode_combine_cleanly() {
                run_ios_case($mode, Scenario::SelectionShadowAndMultiple);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_ios_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

ios_button_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_button_scenarios!(on_device, VisualRenderMode::OnDevice);
