//! Run the shared `Switch` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use super::{
    live_protocol::{Check, Input, LiveSwitchPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::AndroidExplorerDriver;

const SIZE_IDS: [&str; 4] = [
    "switch-size-xsmall",
    "switch-size-small",
    "switch-size-medium",
    "switch-size-large",
];

struct AndroidSwitch {
    driver: AndroidExplorerDriver,
}

impl AndroidSwitch {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Switch")
            .unwrap_or_else(|error| panic!("Open Switch panel on Android: {error}"));
        Self { driver }
    }

    fn ensure_visible(&self, id: &str) {
        let mut node = self
            .driver
            .scroll_to(id)
            .unwrap_or_else(|error| panic!("Scroll to Android {id}: {error}"));
        for _ in 0..3 {
            if node.bounds.top >= 0 && node.bounds.bottom < 2240 {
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
            node.bounds.top >= 0,
            "Android element {id} remained clipped above viewport: {:?}",
            node.bounds
        );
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

impl LiveSwitchPanel for AndroidSwitch {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::OpenSizes => {
                self.ensure_visible("switch-size");
                self.driver
                    .tap("switch-size")
                    .unwrap_or_else(|error| panic!("Tap Android switch-size: {error}"));
            }
            Input::ChooseSize(size) => {
                let id = size.id();
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::Tap(id) | Input::TapDisabled(id) | Input::PressSpace(id) => {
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
                self.ensure_visible("switch-size");
                self.driver
                    .wait_for_text("switch-size", expected)
                    .unwrap_or_else(|error| {
                        panic!("Verify Android switch-size == {expected:?}: {error}")
                    });
            }
            Check::ElementVisible(id) => {
                self.ensure_visible(id);
                assert!(
                    self.driver.is_visible(id).unwrap_or(false),
                    "Expected Android element {id} to be visible"
                );
            }
            Check::SizeMenuClosed => {
                self.driver
                    .wait_for_id_absent("switch-size-choices")
                    .unwrap_or_else(|error| {
                        panic!("Expected Android switch-size-choices absent: {error}")
                    });
            }
            Check::SizesMenu(expected) => {
                self.verify_checkable_menu("switch-size-choices", &SIZE_IDS, expected);
            }
            Check::TextEquals(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for_text(id, expected)
                    .unwrap_or_else(|error| panic!("Verify Android {id} == {expected:?}: {error}"));
            }
            Check::SwitchState(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(
                        &format!("Android {id} checked == {expected}"),
                        |hierarchy| {
                            let node = hierarchy.by_id(id)?;
                            (node.checked == expected).then_some(())
                        },
                    )
                    .unwrap_or_else(|error| {
                        panic!("Verify Android {id} checked={expected}: {error}")
                    });
            }
            Check::SwitchEnabled(id, expected) => {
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
        let mut panel = AndroidSwitch::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after Switch scenario");
    });
}

macro_rules! android_switch_scenarios {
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
            fn default_and_long_label_toggle_interactions() {
                run_android_case($mode, Scenario::DefaultAndLongLabels);
            }

            #[valtron_test]
            fn disabled_and_color_variants_behave_as_configured() {
                run_android_case($mode, Scenario::DisabledAndColor);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_android_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

android_switch_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_switch_scenarios!(on_device, VisualRenderMode::OnDevice);
