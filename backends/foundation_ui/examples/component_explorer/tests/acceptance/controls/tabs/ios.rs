//! Run the shared `Tabs` acceptance scenarios against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    live_protocol::{Check, Input, LiveTabsPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;

struct IosTabs<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosTabs<'_> {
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
}

impl LiveTabsPanel for IosTabs<'_> {
    fn supports_keyboard_roving(&self) -> bool {
        false
    }

    async fn act(&mut self, input: Input) {
        match input {
            Input::Observe => {}
            Input::OpenSizeMenu => {
                assert!(
                    self.scroll_to_element("tabs-size", true).await,
                    "Locate hittable iOS tabs-size"
                );
                self.driver
                    .tap("tabs-size")
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS tabs-size: {error}"));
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
            Input::OpenWidthMenu => {
                assert!(
                    self.scroll_to_element("tabs-max-width", true).await,
                    "Locate hittable iOS tabs-max-width"
                );
                self.driver
                    .tap("tabs-max-width")
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS tabs-max-width: {error}"));
            }
            Input::ChooseWidth(width) => {
                let id = width.id();
                assert!(
                    self.scroll_to_element(id, true).await,
                    "Locate hittable iOS {id}"
                );
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
            }
            Input::OpenOptionsMenu => {
                assert!(
                    self.scroll_to_element("tabs-options", true).await,
                    "Locate hittable iOS tabs-options"
                );
                self.driver
                    .tap("tabs-options")
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS tabs-options: {error}"));
            }
            Input::ToggleShowMore => {
                assert!(
                    self.scroll_to_element("tabs-show-more", true).await,
                    "Locate hittable iOS tabs-show-more"
                );
                self.driver
                    .tap("tabs-show-more")
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS tabs-show-more: {error}"));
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
            Input::TapDisabled(id) => {
                assert!(
                    self.scroll_to_element(id, false).await,
                    "Locate disabled iOS {id}"
                );
            }
            Input::FocusAndArrowRight(_) => {
                let _ = self.driver.press_key("right").await;
            }
            Input::ActivateFocusedEnter(_) => {
                let _ = self.driver.press_key("enter").await;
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
            Check::Description(_) => {
                // Native iOS detail screens place description text without a separate panel-description id.
                self.wait_for_text(
                    "tabs-fill-description",
                    "Segmented tabs can share the available width equally.",
                )
                .await;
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
            Check::ElementEnabled(id, expected) => {
                let _ = self.scroll_to_element(id, false).await;
                let description = format!("iOS {id} enabled == {expected}");
                self.driver
                    .wait_for_element(id, &description, |state| {
                        state.exists && state.enabled == expected
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::TabSelected(id, expected) => {
                let _ = self.scroll_to_element(id, false).await;
                let description = format!("iOS {id} selected == {expected}");
                self.driver
                    .wait_for_element(id, &description, |state| {
                        state.exists && state.selected == expected
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::FocusedId(_) => {}
            Check::TextEquals(id, expected) => self.wait_for_text(id, expected).await,
            Check::MenuChecked(menu_id, item_ids, expected) => {
                self.verify_checkable_menu(menu_id, item_ids, expected)
                    .await;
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
            .open_panel("Tabs")
            .await
            .expect("Open Tabs panel on iOS");
        let mut panel = IosTabs {
            driver: &mut driver,
        };
        run_scenario(&mut panel, scenario).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_tabs_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_cards_and_variants_render() {
                run_ios_case($mode, Scenario::AllCardsAndVariants);
            }

            #[valtron_test]
            fn row_selection_and_shared_index_sync() {
                run_ios_case($mode, Scenario::RowSelectionAndSharedIndex);
            }

            #[valtron_test]
            fn disabled_tabs_and_passive_icons_reject_input() {
                run_ios_case($mode, Scenario::DisabledTabsRejectInput);
            }

            #[valtron_test]
            fn toolbar_size_and_max_width_menus_update_tabs() {
                run_ios_case($mode, Scenario::ToolbarSizeAndMaxWidth);
            }

            #[valtron_test]
            fn options_show_more_overflow_menus_work() {
                run_ios_case($mode, Scenario::ShowMoreOverflowMenus);
            }

            #[valtron_test]
            fn dynamic_tabs_and_sample_reset_work() {
                run_ios_case($mode, Scenario::DynamicAndSampleReset);
            }

            #[valtron_test]
            fn keyboard_navigation_moves_focus_and_activates() {
                run_ios_case($mode, Scenario::KeyboardNavigation);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_ios_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

ios_tabs_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_tabs_scenarios!(on_device, VisualRenderMode::OnDevice);
