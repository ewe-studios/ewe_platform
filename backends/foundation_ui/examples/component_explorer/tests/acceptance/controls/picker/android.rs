//! Run the shared `Picker` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidUiNode, VisualRenderMode};

use super::{
    live_protocol::{Check, Input, LivePickerPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::AndroidExplorerDriver;

const ANDROID_SCROLL_STEPS: usize = 8;

struct AndroidPicker {
    driver: AndroidExplorerDriver,
}

impl AndroidPicker {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Picker")
            .unwrap_or_else(|error| panic!("Open Picker panel on Android: {error}"));
        Self { driver }
    }

    fn is_in_viewport(node: &AndroidUiNode) -> bool {
        node.is_visible() && node.bounds.top >= 0 && node.bounds.bottom < 2240
    }

    fn intersects_viewport(node: &AndroidUiNode) -> bool {
        node.is_visible() && node.bounds.bottom > 0 && node.bounds.top < 2240
    }

    fn scroll_to_top(&self) {
        for _ in 0..ANDROID_SCROLL_STEPS {
            if let Ok(Some(node)) = self.driver.node("picker-card-open-file-title") {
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
        for _ in 0..3 {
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
        self.find_in_viewport(id)
            .unwrap_or_else(|| panic!("Android element {id} remained outside viewport [0, 2240)"))
    }
}

impl LivePickerPanel for AndroidPicker {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::Tap(id) | Input::SelectOption(id) => {
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::DismissDropdown => {
                if self
                    .driver
                    .node("picker-dropdown-dismiss")
                    .ok()
                    .flatten()
                    .is_some()
                {
                    self.ensure_visible("picker-dropdown-dismiss");
                    self.driver
                        .tap("picker-dropdown-dismiss")
                        .unwrap_or_else(|error| {
                            panic!("Tap Android picker-dropdown-dismiss: {error}")
                        });
                } else if self
                    .driver
                    .node("ewe-popover-backdrop")
                    .ok()
                    .flatten()
                    .is_some()
                {
                    self.driver
                        .press_back()
                        .unwrap_or_else(|error| panic!("Dismiss Android picker dropdown: {error}"));
                } else {
                    self.ensure_visible("picker-dropdown-trigger");
                    self.driver
                        .tap("picker-dropdown-trigger")
                        .unwrap_or_else(|error| {
                            panic!("Toggle Android picker-dropdown-trigger: {error}")
                        });
                }
            }
            Input::ToggleTheme => {
                self.scroll_to_top();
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
                if id == "picker-gallery" {
                    let node = self
                        .driver
                        .wait_for_id(id)
                        .unwrap_or_else(|error| panic!("Expected Android {id} present: {error}"));
                    assert!(
                        Self::intersects_viewport(&node),
                        "Expected Android container {id} to intersect viewport: {:?}",
                        node.bounds
                    );
                } else {
                    let node = self.ensure_visible(id);
                    assert!(
                        node.is_visible(),
                        "Expected Android element {id} to be visible"
                    );
                }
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
            Check::TextEquals(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for_text(id, expected)
                    .unwrap_or_else(|error| panic!("Verify Android {id} == {expected:?}: {error}"));
            }
            Check::IsDark(expected) => {
                self.scroll_to_top();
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
        let mut panel = AndroidPicker::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after Picker scenario");
    });
}

macro_rules! android_picker_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_nine_cards_and_defaults() {
                run_android_case($mode, Scenario::AllNineCardsAndDefaults);
            }

            #[valtron_test]
            fn native_dropdown_selection_and_dismiss() {
                run_android_case($mode, Scenario::NativeDropdownSelectionAndDismiss);
            }

            #[valtron_test]
            fn notifications_and_triggers() {
                run_android_case($mode, Scenario::NotificationsAndTriggers);
            }

            #[valtron_test]
            fn theme_toggle() {
                run_android_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

android_picker_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_picker_scenarios!(on_device, VisualRenderMode::OnDevice);
