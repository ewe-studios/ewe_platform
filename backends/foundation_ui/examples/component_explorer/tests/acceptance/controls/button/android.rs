//! Run the shared `Button` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use super::{
    live_protocol::{Check, Input, LiveButtonPanel},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::AndroidExplorerDriver;

const MENU_IDS: [&str; 6] = [
    "story-size-choices",
    "button-options-choices",
    "button-size-xs",
    "button-option-disabled",
    "button-option-shadow",
    "button-option-multiple",
];

const SIZE_IDS: [&str; 4] = [
    "button-size-xs",
    "button-size-small",
    "button-size-medium",
    "button-size-large",
];

const OPTION_IDS: [&str; 6] = [
    "button-option-disabled",
    "button-option-loading",
    "button-option-selected",
    "button-option-compact",
    "button-option-shadow",
    "button-option-multiple",
];

struct AndroidButton {
    driver: AndroidExplorerDriver,
}

impl AndroidButton {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Button")
            .unwrap_or_else(|error| panic!("Open Button panel on Android: {error}"));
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

    fn verify_menus_closed(&self) {
        self.driver
            .wait_for("all Android Button menus closed", |hierarchy| {
                MENU_IDS
                    .iter()
                    .all(|id| hierarchy.by_id(id).is_none())
                    .then_some(())
            })
            .unwrap_or_else(|error| panic!("Expected Button menus closed: {error}"));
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

impl LiveButtonPanel for AndroidButton {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::OpenSizes => {
                self.ensure_visible("story-size");
                self.driver
                    .tap("story-size")
                    .unwrap_or_else(|error| panic!("Tap Android story-size: {error}"));
            }
            Input::ChooseSize(size) => {
                let id = size.id();
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::OpenOptions => {
                self.ensure_visible("button-options");
                self.driver
                    .tap("button-options")
                    .unwrap_or_else(|error| panic!("Tap Android button-options: {error}"));
            }
            Input::ToggleMenuOption(option) => {
                let id = option.menu_id();
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::ToggleSelectionChip(option) => {
                let id = option.chip_id();
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::ActivateButton(id) => {
                self.ensure_visible(id);
                let _ = self.driver.tap(id);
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
            Check::SizeLabel(expected) => {
                self.ensure_visible("story-size");
                self.driver
                    .wait_for_text("story-size", expected)
                    .unwrap_or_else(|error| {
                        panic!("Verify Android story-size == {expected:?}: {error}")
                    });
            }
            Check::ElementVisible(id) => {
                self.ensure_visible(id);
                assert!(
                    self.driver.is_visible(id).unwrap_or(false),
                    "Expected Android element {id} to be visible"
                );
            }
            Check::SizesMenu(expected) => {
                self.verify_checkable_menu("story-size-choices", &SIZE_IDS, expected);
            }
            Check::OptionsMenu(expected) => {
                self.verify_checkable_menu("button-options-choices", &OPTION_IDS, expected);
            }
            Check::MenusClosed => self.verify_menus_closed(),
            Check::ButtonLabel(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for_text(id, expected)
                    .unwrap_or_else(|error| panic!("Verify Android {id} == {expected:?}: {error}"));
            }
            Check::ButtonEnabled(id, expected) => {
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
            Check::ButtonSelected(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(
                        &format!("Android {id} selected == {expected}"),
                        |hierarchy| {
                            let node = hierarchy.by_id(id)?;
                            ((node.selected || node.checked) == expected).then_some(())
                        },
                    )
                    .unwrap_or_else(|error| {
                        panic!("Verify Android {id} selected={expected}: {error}")
                    });
            }
            Check::SpinnerVisible(id, expected) => {
                if expected {
                    self.ensure_visible(id);
                }
                self.driver
                    .wait_for(
                        &format!("Android {id} present == {expected}"),
                        |hierarchy| (hierarchy.by_id(id).is_some() == expected).then_some(()),
                    )
                    .unwrap_or_else(|error| {
                        panic!("Verify Android {id} visible={expected}: {error}")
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
        let mut panel = AndroidButton::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after Button scenario");
    });
}

macro_rules! android_button_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn all_cards_and_variants_render_and_activate() {
                run_android_case($mode, Scenario::AllCardsAndVariants);
            }

            #[valtron_test]
            fn toolbar_size_menu_switches_every_size() {
                run_android_case($mode, Scenario::ToolbarSizes);
            }

            #[valtron_test]
            fn options_menu_disabled_and_loading_states_apply_across_variants() {
                run_android_case($mode, Scenario::OptionsDisabledAndLoading);
            }

            #[valtron_test]
            fn selection_group_shadow_and_multiple_mode_combine_cleanly() {
                run_android_case($mode, Scenario::SelectionShadowAndMultiple);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_android_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

android_button_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_button_scenarios!(on_device, VisualRenderMode::OnDevice);
