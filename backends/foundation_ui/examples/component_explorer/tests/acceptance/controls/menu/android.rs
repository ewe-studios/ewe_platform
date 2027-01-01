//! Run the shared `Menu` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

use super::{
    protocol::{Check, Input, LiveMenuPanel},
    spec::{run_scenario, Scenario},
};
use crate::support::android::{AndroidExplorerConfig, AndroidExplorerDriver};

const ANDROID_SCROLL_STEPS: usize = 6;

struct AndroidMenu {
    driver: AndroidExplorerDriver,
}

impl AndroidMenu {
    fn open(mode: VisualRenderMode) -> Self {
        let mut config = AndroidExplorerConfig::from_env();
        config.ui.max_scroll_steps = 25;
        let mut driver = AndroidExplorerDriver::launch_with_config(mode, config)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Menu")
            .unwrap_or_else(|error| panic!("Open Menu panel on Android: {error}"));
        Self { driver }
    }

    fn is_in_viewport(id: &str, node: &AndroidUiNode) -> bool {
        let min_top = if id == "mobile-theme-toggle" { 0 } else { 220 };
        node.is_visible() && node.bounds.top >= min_top && node.bounds.bottom < 2240
    }

    fn ensure_visible(&self, id: &str) -> AndroidUiNode {
        if let Ok(Some(node)) = self.driver.node(id) {
            if Self::is_in_viewport(id, &node) {
                return node;
            }
            if node.is_visible() && node.bounds.top < 220 {
                for _ in 0..ANDROID_SCROLL_STEPS {
                    let _ = self.driver.scroll_up();
                    let _ = self.driver.wait_for_settled();
                    if let Ok(Some(updated)) = self.driver.node(id) {
                        if Self::is_in_viewport(id, &updated) {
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
            if Self::is_in_viewport(id, &node) {
                break;
            }
            let dy = if node.bounds.top < 220 {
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
            "Android element {id} remained outside viewport bounds: {:?}",
            node.bounds
        );
        node
    }
}

impl LiveMenuPanel for AndroidMenu {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::Tap(id) | Input::TapDisabled(id) => {
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::Dismiss => {
                self.driver
                    .press_back()
                    .unwrap_or_else(|error| panic!("Press Android Back to dismiss menu: {error}"));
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
            Check::ElementEnabled(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(
                        &format!("Android {id} enabled == {expected}"),
                        |hierarchy| {
                            let node = hierarchy.by_id(id)?;
                            (node.enabled == expected).then_some(())
                        },
                    )
                    .unwrap_or_else(|error| {
                        panic!("Verify Android {id} enabled={expected}: {error}")
                    });
            }
            Check::TextEquals(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for_text(id, expected)
                    .unwrap_or_else(|error| panic!("Verify Android {id} == {expected:?}: {error}"));
            }
            Check::ResultEquals(expected) => {
                if self.driver.node("menu-result").ok().flatten().is_some() {
                    self.driver
                        .wait_for_text("menu-result", expected)
                        .unwrap_or_else(|error| {
                            panic!("Verify Android menu-result == {expected:?}: {error}")
                        });
                } else if self
                    .driver
                    .node("ewe-popover-backdrop")
                    .ok()
                    .flatten()
                    .is_some()
                {
                    // Modal Dialog window occludes the underlying activity's menu-result while open;
                    // verify the popup remained open (disabled item did not trigger or dismiss).
                    self.driver
                        .wait_for_id("menu-popup")
                        .unwrap_or_else(|error| {
                            panic!("Expected Android menu-popup open: {error}")
                        });
                } else {
                    self.ensure_visible("menu-result");
                    self.driver
                        .wait_for_text("menu-result", expected)
                        .unwrap_or_else(|error| {
                            panic!("Verify Android menu-result == {expected:?}: {error}")
                        });
                }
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
        let mut panel = AndroidMenu::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after Menu scenario");
    });
}

macro_rules! android_menu_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_cards_and_variants_render() {
                run_android_case($mode, Scenario::AllCardsAndVariants);
            }

            #[valtron_test]
            fn edit_commands_and_custom_rows_update_result() {
                run_android_case($mode, Scenario::EditCommandsAndCustomRows);
            }

            #[valtron_test]
            fn check_side_cycles_none_left_and_right() {
                run_android_case($mode, Scenario::CheckSideCycle);
            }

            #[valtron_test]
            fn submenus_and_links_open_nested_levels() {
                run_android_case($mode, Scenario::SubmenusAndLinks);
            }

            #[valtron_test]
            fn destructive_menu_orders_items_and_blocks_disabled_action() {
                run_android_case($mode, Scenario::DestructiveMenu);
            }

            #[valtron_test]
            fn context_regions_and_four_level_submenus_work() {
                run_android_case($mode, Scenario::ContextRegionsAndNested);
            }

            #[valtron_test]
            fn scrollable_long_and_short_menus_work() {
                run_android_case($mode, Scenario::ScrollableMenus);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_android_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

android_menu_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_menu_scenarios!(on_device, VisualRenderMode::OnDevice);
