//! Run the shared `Checkbox` acceptance scenarios against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    live_protocol::{Check, Input, LiveCheckboxPanel, TriState},
    live_spec::{run_scenario, Scenario},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;

const SIZE_IDS: [&str; 4] = [
    "checkbox-size-xsmall",
    "checkbox-size-small",
    "checkbox-size-medium",
    "checkbox-size-large",
];

struct IosCheckbox<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosCheckbox<'_> {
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

    fn matches_tristate(state: &IosElementState, expected: TriState) -> bool {
        if !state.exists {
            return false;
        }
        match expected {
            TriState::Checked => {
                state.selected || matches!(state.value.as_deref(), Some("1" | "true" | "on"))
            }
            TriState::Unchecked => {
                !state.selected
                    && matches!(state.value.as_deref(), None | Some("0" | "false" | "off"))
            }
            TriState::Indeterminate => {
                matches!(
                    state.value.as_deref(),
                    Some("2" | "mixed" | "indeterminate")
                )
            }
        }
    }
}

impl LiveCheckboxPanel for IosCheckbox<'_> {
    async fn act(&mut self, input: Input) {
        match input {
            Input::Observe => {}
            Input::OpenSizes => {
                assert!(
                    self.scroll_to_element("checkbox-size", true).await,
                    "Locate hittable iOS checkbox-size"
                );
                self.driver
                    .tap("checkbox-size")
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS checkbox-size: {error}"));
            }
            Input::ChooseSize(size) => {
                let id = size.id();
                assert!(
                    self.scroll_to_element(id, true).await,
                    "Locate hittable iOS {id}"
                );
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
            }
            Input::Tap(id) | Input::PressSpace(id) => {
                assert!(
                    self.scroll_to_element(id, true).await,
                    "Locate hittable iOS {id}"
                );
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
            }
            Input::TapDisabled(id) => {
                assert!(
                    self.scroll_to_element(id, false).await,
                    "Locate disabled iOS {id}"
                );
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
            Check::SizeLabel(expected) => self.wait_for_text("checkbox-size", expected).await,
            Check::ElementVisible(id) => {
                let visible = self.scroll_to_element(id, false).await;
                assert!(visible, "Expected iOS element {id} to be visible");
            }
            Check::SizeMenuClosed => {
                self.driver
                    .wait_for_element(
                        "checkbox-size-menu-entries",
                        "iOS checkbox-size-menu-entries closed",
                        |state| !state.exists,
                    )
                    .await
                    .unwrap_or_else(|error| panic!("Expected iOS size menu closed: {error}"));
            }
            Check::SizesMenu(expected) => {
                self.verify_checkable_menu("checkbox-size-menu-entries", &SIZE_IDS, expected)
                    .await;
            }
            Check::TextEquals(id, expected) => self.wait_for_text(id, expected).await,
            Check::CheckboxState(id, expected) => {
                let _ = self.scroll_to_element(id, false).await;
                let description = format!("iOS #{id} state == {expected:?}");
                self.driver
                    .wait_for_element(id, &description, |state| {
                        Self::matches_tristate(state, expected)
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::CheckboxEnabled(id, expected) => {
                let _ = self.scroll_to_element(id, false).await;
                let description = format!("iOS {id} enabled == {expected}");
                self.driver
                    .wait_for_element(id, &description, |state| {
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
            .open_panel("Checkbox")
            .await
            .expect("Open Checkbox panel on iOS");
        let mut panel = IosCheckbox {
            driver: &mut driver,
        };
        run_scenario(&mut panel, scenario).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_checkbox_scenarios {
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
            fn default_and_unlabelled_toggle_interactions() {
                run_ios_case($mode, Scenario::DefaultAndUnlabelled);
            }

            #[valtron_test]
            fn indeterminate_group_and_disabled_states() {
                run_ios_case($mode, Scenario::IndeterminateAndDisabled);
            }

            #[valtron_test]
            fn labels_supporting_help_and_terms_link() {
                run_ios_case($mode, Scenario::LabelsSupportingAndLink);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_ios_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

ios_checkbox_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_checkbox_scenarios!(on_device, VisualRenderMode::OnDevice);
