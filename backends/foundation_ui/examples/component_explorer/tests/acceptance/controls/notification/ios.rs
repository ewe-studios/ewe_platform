//! Run the shared `Notification` acceptance scenarios against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    live_protocol::{Check, Input, LiveNotificationPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;
const MAX_VIEWPORT_HEIGHT: f64 = 860.0;

const PLACEMENT_IDS: [&str; 8] = [
    "notif-menu-place-top-left",
    "notif-menu-place-top-center",
    "notif-menu-place-top-right",
    "notif-menu-place-left-center",
    "notif-menu-place-right-center",
    "notif-menu-place-bottom-left",
    "notif-menu-place-bottom-center",
    "notif-menu-place-bottom-right",
];

const MAX_ITEM_IDS: [&str; 5] = [
    "notif-menu-max-1",
    "notif-menu-max-2",
    "notif-menu-max-3",
    "notif-menu-max-5",
    "notif-menu-max-10",
];

struct IosNotification<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosNotification<'_> {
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

impl LiveNotificationPanel for IosNotification<'_> {
    async fn act(&mut self, input: Input) {
        match input {
            Input::Observe => {}
            Input::OpenPlacement => {
                assert!(
                    self.scroll_to_element("notif-placement-btn", true).await,
                    "Locate hittable iOS notif-placement-btn"
                );
                self.driver
                    .tap("notif-placement-btn")
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS notif-placement-btn: {error}"));
            }
            Input::ChoosePlacement(option) => {
                let id = option.menu_id();
                assert!(
                    self.scroll_to_element(id, true).await,
                    "Locate hittable iOS {id}"
                );
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
            }
            Input::OpenMaxItems => {
                assert!(
                    self.scroll_to_element("notif-max-btn", true).await,
                    "Locate hittable iOS notif-max-btn"
                );
                self.driver
                    .tap("notif-max-btn")
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS notif-max-btn: {error}"));
            }
            Input::ChooseMaxItems(option) => {
                let id = option.menu_id();
                assert!(
                    self.scroll_to_element(id, true).await,
                    "Locate hittable iOS {id}"
                );
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
            }
            Input::Tap(id) | Input::DismissCard(_, id) => {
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
            Check::PlacementLabel(expected) => {
                self.wait_for_text("notif-placement-btn", expected).await;
            }
            Check::MaxItemsLabel(expected) => {
                self.wait_for_text("notif-max-btn", expected).await;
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
            Check::ElementHiddenFromDisplay(id) => {
                self.driver
                    .wait_for_element(id, &format!("iOS #{id} hidden"), |state| !state.exists)
                    .await
                    .unwrap_or_else(|error| panic!("Expected iOS {id} hidden: {error}"));
            }
            Check::PlacementMenu(expected) => {
                self.verify_checkable_menu("notif-placement-menu", &PLACEMENT_IDS, expected)
                    .await;
            }
            Check::MaxItemsMenu(expected) => {
                self.verify_checkable_menu("notif-max-menu", &MAX_ITEM_IDS, expected)
                    .await;
            }
            Check::MenusClosed => {
                self.driver
                    .wait_for_element(
                        "notif-placement-menu",
                        "iOS notif-placement-menu closed",
                        |state| !state.exists,
                    )
                    .await
                    .unwrap_or_else(|error| panic!("Expected iOS placement menu closed: {error}"));
                self.driver
                    .wait_for_element("notif-max-menu", "iOS notif-max-menu closed", |state| {
                        !state.exists
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected iOS max menu closed: {error}"));
            }
            Check::TextEquals(id, expected) => self.wait_for_text(id, expected).await,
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
            .open_panel("Notification")
            .await
            .expect("Open Notification panel on iOS");
        let mut panel = IosNotification {
            driver: &mut driver,
        };
        run_scenario(&mut panel, scenario).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_notification_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_cards_and_variants_render() {
                run_ios_case($mode, Scenario::AllCardsAndVariants);
            }

            #[valtron_test]
            fn default_and_semantic_types_render_and_dismiss() {
                run_ios_case($mode, Scenario::DefaultAndSemanticTypes);
            }

            #[valtron_test]
            fn unique_keyed_and_max_items_limits_work() {
                run_ios_case($mode, Scenario::UniqueKeyedAndLimits);
            }

            #[valtron_test]
            fn action_lifecycle_placement_custom_and_manual_work() {
                run_ios_case($mode, Scenario::ActionLifecyclePlacementCustomAndManual);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_ios_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

ios_notification_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_notification_scenarios!(on_device, VisualRenderMode::OnDevice);
