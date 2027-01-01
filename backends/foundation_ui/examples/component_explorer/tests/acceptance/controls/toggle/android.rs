//! Run the shared `Toggle` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

use super::{
    live_protocol::{Check, Input, LiveTogglePanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::AndroidExplorerDriver;

const ANDROID_SCROLL_STEPS: usize = 8;

const SIZE_IDS: [&str; 4] = [
    "toggle-size-xsmall",
    "toggle-size-small",
    "toggle-size-medium",
    "toggle-size-large",
];

struct AndroidToggle {
    driver: AndroidExplorerDriver,
}

impl AndroidToggle {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Toggle")
            .unwrap_or_else(|error| panic!("Open Toggle panel on Android: {error}"));
        Self { driver }
    }

    fn is_in_viewport(node: &AndroidUiNode) -> bool {
        node.is_visible() && node.bounds.top >= 0 && node.bounds.bottom < 2240
    }

    fn scroll_to_top(&self) {
        for _ in 0..ANDROID_SCROLL_STEPS {
            if let Ok(Some(node)) = self.driver.node("toggle-size") {
                if Self::is_in_viewport(&node) {
                    return;
                }
            }
            let _ = self.driver.scroll_up();
            let _ = self.driver.wait_for_settled();
        }
    }

    fn find_in_viewport(&self, id: &str) -> Option<AndroidUiNode> {
        if let Ok(Some(node)) = self.driver.node(id) {
            if Self::is_in_viewport(&node) {
                return Some(node);
            }
            if node.is_visible() && node.bounds.top < 0 {
                for _ in 0..ANDROID_SCROLL_STEPS {
                    let _ = self.driver.scroll_up();
                    let _ = self.driver.wait_for_settled();
                    if let Ok(Some(updated)) = self.driver.node(id) {
                        if Self::is_in_viewport(&updated) {
                            return Some(updated);
                        }
                    }
                }
            }
        }
        let mut node = self.driver.scroll_to(id).ok()?;
        for _ in 0..4 {
            if Self::is_in_viewport(&node) {
                return Some(node);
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
        Self::is_in_viewport(&node).then_some(node)
    }

    fn ensure_visible(&self, id: &str) -> AndroidUiNode {
        self.find_in_viewport(id).unwrap_or_else(|| {
            panic!("Android element {id} could not be scrolled into viewport [0, 2240)")
        })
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

impl LiveTogglePanel for AndroidToggle {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::OpenSizes => {
                self.scroll_to_top();
                let node = self.ensure_visible("toggle-size");
                let (cx, cy) = node.bounds.center();
                self.driver
                    .ui()
                    .tap_point(cx, cy)
                    .expect("Tap Android toggle-size");
                let _ = self.driver.wait_for_settled();
            }
            Input::ChooseSize(size) => {
                let id = size.id();
                let node = self.ensure_visible(id);
                let (cx, cy) = node.bounds.center();
                self.driver
                    .ui()
                    .tap_point(cx, cy)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
                let _ = self.driver.wait_for_settled();
            }
            Input::Click(id) => {
                let node = self.ensure_visible(id);
                let (cx, cy) = node.bounds.center();
                self.driver
                    .ui()
                    .tap_point(cx, cy)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
                let _ = self.driver.wait_for_settled();
            }
            Input::ToggleTheme => {
                self.scroll_to_top();
                let toggle = self
                    .driver
                    .wait_for_id("mobile-theme-toggle")
                    .expect("Locate mobile-theme-toggle");
                let (cx, cy) = toggle.bounds.center();
                self.driver
                    .ui()
                    .tap_point(cx, cy)
                    .expect("Tap Android mobile-theme-toggle");
                let _ = self.driver.wait_for_settled();
            }
        }
        ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::SizeMenuClosed => {
                self.driver
                    .wait_for("Android toggle-size-choices closed", |hierarchy| {
                        hierarchy
                            .by_id("toggle-size-choices")
                            .is_none()
                            .then_some(())
                    })
                    .unwrap_or_else(|error| {
                        panic!("Expected Android toggle-size-choices closed: {error}")
                    });
            }
            Check::SizesMenu(expected) => {
                self.verify_checkable_menu("toggle-size-choices", &SIZE_IDS, expected);
            }
            Check::Visible(id) => {
                self.ensure_visible(id);
            }
            Check::Text(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(&format!("Android {id} text == {expected:?}"), |hierarchy| {
                        let text = hierarchy.by_id(id)?.effective_text();
                        (text.trim() == expected).then_some(())
                    })
                    .unwrap_or_else(|error| {
                        panic!("Expected Android {id} text {expected:?}: {error}")
                    });
            }
            Check::Pressed(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(
                        &format!("Android {id} pressed == {expected}"),
                        |hierarchy| {
                            let node = hierarchy.by_id(id)?;
                            let pressed = node.checked || node.selected;
                            (pressed == expected).then_some(())
                        },
                    )
                    .unwrap_or_else(|error| {
                        panic!("Expected Android {id} pressed={expected}: {error}")
                    });
            }
            Check::ThemeDark(expected) => {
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
        let mut panel = AndroidToggle::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after Toggle scenario");
    });
}

macro_rules! android_toggle_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_sections_and_initial_states_render() {
                run_android_case($mode, Scenario::AllSectionsAndInitialStatesRender);
            }

            #[valtron_test]
            fn independent_and_group_toggles_update_state() {
                run_android_case($mode, Scenario::IndependentAndGroupTogglesUpdateState);
            }

            #[valtron_test]
            fn single_selection_groups_switch_and_clear() {
                run_android_case($mode, Scenario::SingleSelectionGroupsSwitchAndClear);
            }

            #[valtron_test]
            fn toolbar_size_menu_updates_toggle_sizes() {
                run_android_case($mode, Scenario::ToolbarSizeMenuUpdatesToggleSizes);
            }

            #[valtron_test]
            fn theme_toggle_preserves_toggle_sections() {
                run_android_case($mode, Scenario::ThemeTogglePreservesToggleSections);
            }
        }
    };
}

android_toggle_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_toggle_scenarios!(on_device, VisualRenderMode::OnDevice);
