//! Run the shared `Alert` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

use super::{
    live_protocol::{Check, Input, LiveAlertPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::AndroidExplorerDriver;

const ANDROID_SCROLL_STEPS: usize = 6;

const SIZE_IDS: [&str; 4] = [
    "alert-size-xsmall",
    "alert-size-small",
    "alert-size-medium",
    "alert-size-large",
];

struct AndroidAlert {
    driver: AndroidExplorerDriver,
}

impl AndroidAlert {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Alert")
            .unwrap_or_else(|error| panic!("Open Alert panel on Android: {error}"));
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
                        let text = node.effective_text().replace('✓', "");
                        if text.trim() != *label {
                            return None;
                        }
                        let is_checked =
                            node.checked || node.selected || node.effective_text().contains('✓');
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

impl LiveAlertPanel for AndroidAlert {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::OpenSizes => {
                self.ensure_visible("alert-size");
                self.driver
                    .tap("alert-size")
                    .unwrap_or_else(|error| panic!("Tap Android alert-size: {error}"));
            }
            Input::ChooseSize(size) => {
                let id = size.id();
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::Tap(id) => {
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
            Check::SizeLabel(expected) => {
                self.ensure_visible("alert-size");
                self.driver
                    .wait_for_text("alert-size", expected)
                    .unwrap_or_else(|error| {
                        panic!("Verify Android alert-size == {expected:?}: {error}")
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
            Check::SizesMenu(expected) => {
                self.verify_checkable_menu("alert-size-choices", &SIZE_IDS, expected);
            }
            Check::SizeMenuClosed => {
                self.driver
                    .wait_for_id_absent("alert-size-choices")
                    .unwrap_or_else(|error| {
                        panic!("Expected Android alert-size-choices absent: {error}")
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
        let mut panel = AndroidAlert::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after Alert scenario");
    });
}

macro_rules! android_alert_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_cards_and_variants_render() {
                run_android_case($mode, Scenario::AllCardsAndVariants);
            }

            #[valtron_test]
            fn toolbar_size_menu_switches_every_size() {
                run_android_case($mode, Scenario::ToolbarSizes);
            }

            #[valtron_test]
            fn dismiss_removes_only_closable_reporting_banner() {
                run_android_case($mode, Scenario::DismissBehavior);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_android_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

android_alert_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_alert_scenarios!(on_device, VisualRenderMode::OnDevice);
