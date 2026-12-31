//! Run the shared `Notification` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

use super::{
    live_protocol::{Check, Input, LiveNotificationPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::AndroidExplorerDriver;

const ANDROID_SCROLL_STEPS: usize = 6;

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

struct AndroidNotification {
    driver: AndroidExplorerDriver,
}

impl AndroidNotification {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Notification")
            .unwrap_or_else(|error| panic!("Open Notification panel on Android: {error}"));
        Self { driver }
    }

    fn is_in_viewport(node: &AndroidUiNode) -> bool {
        node.is_visible() && node.bounds.top >= 0 && node.bounds.bottom < 2240
    }

    fn ensure_visible(&self, id: &str) -> AndroidUiNode {
        if let Ok(Some(node)) = self.driver.node(id) {
            if Self::is_in_viewport(&node) {
                return node;
            }
            if node.is_visible() && node.bounds.top < 0 {
                for _ in 0..ANDROID_SCROLL_STEPS {
                    let _ = self.driver.scroll_up();
                    let _ = self.driver.wait_for_settled();
                    if let Ok(Some(updated)) = self.driver.node(id) {
                        if Self::is_in_viewport(&updated) {
                            return updated;
                        }
                    }
                }
            }
        }
        let mut node = self
            .driver
            .scroll_to(id)
            .unwrap_or_else(|error| panic!("Scroll to Android {id}: {error}"));
        for _ in 0..3 {
            if Self::is_in_viewport(&node) {
                break;
            }
            let dy = if node.bounds.top < 0 {
                -((340 - node.bounds.top).clamp(160, 800))
            } else {
                (node.bounds.top - 340).clamp(160, 800)
            };
            let _ = self.driver.ui().swipe(540, 1400, 540, 1400 - dy, 650);
            let _ = self.driver.wait_for_settled();
            if let Ok(Some(updated)) = self.driver.node(id) {
                if updated.is_visible() {
                    node = updated;
                }
            }
        }
        assert!(
            node.bounds.top >= 0 && node.bounds.bottom < 2240,
            "Android element {id} remained outside viewport: {:?}",
            node.bounds
        );
        node
    }

    fn verify_checkable_menu(&self, menu_id: &str, item_ids: &[&str], expected: &[(&str, bool)]) {
        self.ensure_visible(menu_id);
        self.driver
            .wait_for(
                &format!("Android {menu_id} entries {expected:?}"),
                |hierarchy| {
                    for (id, (label, checked)) in item_ids.iter().zip(expected.iter()) {
                        let node = hierarchy.by_id(id)?;
                        let label_text = hierarchy.by_id(&format!("{id}-label")).map_or_else(
                            || node.effective_text(),
                            foundation_ui_native::inspect::AndroidUiNode::effective_text,
                        );
                        let text = label_text.replace('✓', "");
                        if text.trim() != *label {
                            return None;
                        }
                        let is_checked = hierarchy.by_id(&format!("{id}-check")).is_some()
                            || node.checked
                            || node.selected
                            || node.effective_text().contains('✓');
                        if is_checked != *checked {
                            return None;
                        }
                    }
                    Some(())
                },
            )
            .unwrap_or_else(|error| panic!("Verify Android {menu_id} {expected:?}: {error}"));
    }
}

impl LiveNotificationPanel for AndroidNotification {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::OpenPlacement => {
                self.ensure_visible("notif-placement-btn");
                self.driver
                    .tap("notif-placement-btn")
                    .unwrap_or_else(|error| panic!("Tap Android notif-placement-btn: {error}"));
            }
            Input::ChoosePlacement(option) => {
                let id = option.menu_id();
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::OpenMaxItems => {
                self.ensure_visible("notif-max-btn");
                self.driver
                    .tap("notif-max-btn")
                    .unwrap_or_else(|error| panic!("Tap Android notif-max-btn: {error}"));
            }
            Input::ChooseMaxItems(option) => {
                let id = option.menu_id();
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::Tap(id) | Input::DismissCard(_, id) => {
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::ToggleTheme => {
                self.ensure_visible("mobile-theme-toggle");
                self.driver
                    .tap("mobile-theme-toggle")
                    .unwrap_or_else(|error| panic!("Tap Android mobile-theme-toggle: {error}"));
            }
        }
        let _ = self.driver.wait_for_settled();
        ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::Title(expected) => {
                self.ensure_visible("panel-title");
                self.driver
                    .wait_for_text("panel-title", expected)
                    .unwrap_or_else(|error| {
                        panic!("Verify Android panel-title == {expected:?}: {error}")
                    });
            }
            Check::Description(expected) => {
                self.ensure_visible("panel-description");
                self.driver
                    .wait_for_text("panel-description", expected)
                    .unwrap_or_else(|error| {
                        panic!("Verify Android panel-description == {expected:?}: {error}")
                    });
            }
            Check::PlacementLabel(expected) => {
                self.ensure_visible("notif-placement-btn");
                self.driver
                    .wait_for_text("notif-placement-btn", expected)
                    .unwrap_or_else(|error| {
                        panic!("Verify Android notif-placement-btn == {expected:?}: {error}")
                    });
            }
            Check::MaxItemsLabel(expected) => {
                self.ensure_visible("notif-max-btn");
                self.driver
                    .wait_for_text("notif-max-btn", expected)
                    .unwrap_or_else(|error| {
                        panic!("Verify Android notif-max-btn == {expected:?}: {error}")
                    });
            }
            Check::ElementVisible(id) => {
                let node = self.ensure_visible(id);
                assert!(
                    node.is_visible(),
                    "Expected Android element {id} to be visible"
                );
            }
            Check::ElementPresent(id, expected) => {
                if expected {
                    self.driver
                        .wait_for_id(id)
                        .unwrap_or_else(|error| panic!("Expected Android {id} present: {error}"));
                } else {
                    self.driver
                        .wait_for_id_absent(id)
                        .unwrap_or_else(|error| panic!("Expected Android {id} absent: {error}"));
                }
            }
            Check::ElementHiddenFromDisplay(id) => {
                self.driver
                    .wait_for_id_absent(id)
                    .unwrap_or_else(|error| panic!("Expected Android {id} hidden: {error}"));
            }
            Check::PlacementMenu(expected) => {
                self.verify_checkable_menu("notif-placement-menu", &PLACEMENT_IDS, expected);
            }
            Check::MaxItemsMenu(expected) => {
                self.verify_checkable_menu("notif-max-menu", &MAX_ITEM_IDS, expected);
            }
            Check::MenusClosed => {
                self.driver
                    .wait_for_id_absent("notif-placement-menu")
                    .unwrap_or_else(|error| {
                        panic!("Expected Android notif-placement-menu absent: {error}")
                    });
                self.driver
                    .wait_for_id_absent("notif-max-menu")
                    .unwrap_or_else(|error| {
                        panic!("Expected Android notif-max-menu absent: {error}")
                    });
            }
            Check::TextEquals(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for_text(id, expected)
                    .unwrap_or_else(|error| panic!("Verify Android {id} == {expected:?}: {error}"));
            }
            Check::IsDark(expected) => {
                self.ensure_visible("mobile-theme-toggle");
                self.driver
                    .wait_for(&format!("Android theme dark == {expected}"), |hierarchy| {
                        let label = hierarchy.by_id("mobile-theme-toggle")?.effective_text();
                        let dark = label.trim() == "Light";
                        (dark == expected).then_some(())
                    })
                    .unwrap_or_else(|error| panic!("Verify Android dark={expected}: {error}"));
            }
        }
        ready(())
    }
}

fn run_android_case(mode: VisualRenderMode, scenario: Scenario) {
    block_on_future_scoped(async move {
        let mut panel = AndroidNotification::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after Notification scenario");
    });
}

macro_rules! android_notification_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_cards_and_variants_render() {
                run_android_case($mode, Scenario::AllCardsAndVariants);
            }

            #[valtron_test]
            fn default_and_semantic_types_render_and_dismiss() {
                run_android_case($mode, Scenario::DefaultAndSemanticTypes);
            }

            #[valtron_test]
            fn unique_keyed_and_max_items_limits_work() {
                run_android_case($mode, Scenario::UniqueKeyedAndLimits);
            }

            #[valtron_test]
            fn action_lifecycle_placement_custom_and_manual_work() {
                run_android_case($mode, Scenario::ActionLifecyclePlacementCustomAndManual);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_android_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

android_notification_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_notification_scenarios!(on_device, VisualRenderMode::OnDevice);
