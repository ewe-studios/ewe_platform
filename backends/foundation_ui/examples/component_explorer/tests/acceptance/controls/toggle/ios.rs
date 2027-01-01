//! Run the shared `Toggle` acceptance scenarios against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    live_protocol::{Check, Input, LiveTogglePanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;

const SIZE_IDS: [&str; 4] = [
    "toggle-size-xsmall",
    "toggle-size-small",
    "toggle-size-medium",
    "toggle-size-large",
];

struct IosToggle<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosToggle<'_> {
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
            if let Ok(state) = self.driver.read_element("toggle-size").await {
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

    async fn wait_for_pressed(&mut self, id: &str, expected: bool) {
        assert!(
            self.scroll_to_element(id, false).await,
            "Scroll iOS toggle {id} into viewport"
        );
        let description = format!("iOS #{id} pressed == {expected}");
        self.driver
            .wait_for_element(id, &description, |state| {
                if !state.exists {
                    return false;
                }
                let pressed = state.selected
                    || matches!(
                        state.value.as_deref().map(str::trim),
                        Some("1" | "true" | "Selected" | "On")
                    );
                pressed == expected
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
        assert!(
            self.scroll_to_element(menu_id, false).await,
            "Scroll iOS menu {menu_id} into viewport"
        );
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
                    let is_checked = state.selected
                        || state.label.contains('✓')
                        || state.value.as_deref() == Some("Selected");
                    state.exists && text.trim() == *label && is_checked == *checked
                })
            })
            .await
            .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
    }
}

impl LiveTogglePanel for IosToggle<'_> {
    async fn act(&mut self, input: Input) {
        match input {
            Input::OpenSizes => {
                self.scroll_to_top().await;
                assert!(
                    self.scroll_to_element("toggle-size", true).await,
                    "Scroll iOS toggle-size into tappable viewport"
                );
                self.driver
                    .tap("toggle-size")
                    .await
                    .expect("Tap iOS toggle-size");
                let _ = self.driver.wait_settled().await;
            }
            Input::ChooseSize(size) => {
                let id = size.id();
                assert!(
                    self.scroll_to_element(id, true).await,
                    "Scroll iOS {id} into tappable viewport"
                );
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
                let _ = self.driver.wait_settled().await;
            }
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
            Check::SizeMenuClosed => {
                self.driver
                    .wait_for_element(
                        "toggle-size-choices",
                        "iOS toggle-size-choices closed",
                        |state| !state.exists,
                    )
                    .await
                    .unwrap_or_else(|error| {
                        panic!("Expected iOS toggle-size-choices closed: {error}")
                    });
            }
            Check::SizesMenu(expected) => {
                self.verify_checkable_menu("toggle-size-choices", &SIZE_IDS, expected)
                    .await;
            }
            Check::Visible(id) => {
                assert!(
                    self.scroll_to_element(id, false).await,
                    "Expected iOS element {id} visible in viewport"
                );
            }
            Check::Text(id, expected) => {
                self.wait_for_text(id, expected).await;
            }
            Check::Pressed(id, expected) => {
                self.wait_for_pressed(id, expected).await;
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
            .open_panel("Toggle")
            .await
            .expect("Open Toggle panel on iOS");
        let mut panel = IosToggle {
            driver: &mut driver,
        };
        run_scenario(&mut panel, scenario).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_toggle_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_sections_and_initial_states_render() {
                run_ios_case($mode, Scenario::AllSectionsAndInitialStatesRender);
            }

            #[valtron_test]
            fn independent_and_group_toggles_update_state() {
                run_ios_case($mode, Scenario::IndependentAndGroupTogglesUpdateState);
            }

            #[valtron_test]
            fn single_selection_groups_switch_and_clear() {
                run_ios_case($mode, Scenario::SingleSelectionGroupsSwitchAndClear);
            }

            #[valtron_test]
            fn toolbar_size_menu_updates_toggle_sizes() {
                run_ios_case($mode, Scenario::ToolbarSizeMenuUpdatesToggleSizes);
            }

            #[valtron_test]
            fn theme_toggle_preserves_toggle_sections() {
                run_ios_case($mode, Scenario::ThemeTogglePreservesToggleSections);
            }
        }
    };
}

ios_toggle_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_toggle_scenarios!(on_device, VisualRenderMode::OnDevice);
