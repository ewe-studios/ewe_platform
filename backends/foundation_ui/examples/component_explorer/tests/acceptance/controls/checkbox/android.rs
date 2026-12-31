//! Run the shared `Checkbox` acceptance scenarios on Android in both render modes.

use std::future::{ready, Future};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use super::{
    live_protocol::{Check, Input, LiveCheckboxPanel, TriState},
    live_spec::{run_scenario, Scenario},
};
use crate::support::android::AndroidExplorerDriver;

const SIZE_IDS: [&str; 4] = [
    "checkbox-size-xsmall",
    "checkbox-size-small",
    "checkbox-size-medium",
    "checkbox-size-large",
];

struct AndroidCheckbox {
    driver: AndroidExplorerDriver,
}

impl AndroidCheckbox {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("Checkbox")
            .unwrap_or_else(|error| panic!("Open Checkbox panel on Android: {error}"));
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
            node.bounds.top >= 0 && node.bounds.bottom < 2240,
            "Android element {id} remained outside viewport: {:?}",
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

impl LiveCheckboxPanel for AndroidCheckbox {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::OpenSizes => {
                self.ensure_visible("checkbox-size");
                self.driver
                    .tap("checkbox-size")
                    .unwrap_or_else(|error| panic!("Tap Android checkbox-size: {error}"));
            }
            Input::ChooseSize(size) => {
                let id = size.id();
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::Tap(id) | Input::TapDisabled(id) => {
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::PressSpace(id) => {
                self.ensure_visible(id);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id} for toggle: {error}"));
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

    #[allow(clippy::too_many_lines)]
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
                self.ensure_visible("checkbox-size");
                self.driver
                    .wait_for_text("checkbox-size", expected)
                    .unwrap_or_else(|error| {
                        panic!("Verify Android checkbox-size == {expected:?}: {error}")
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
                    .wait_for_id_absent("checkbox-size-menu-entries")
                    .unwrap_or_else(|error| {
                        panic!("Expected Android checkbox-size-menu-entries absent: {error}")
                    });
            }
            Check::SizesMenu(expected) => {
                self.verify_checkable_menu("checkbox-size-menu-entries", &SIZE_IDS, expected);
            }
            Check::TextEquals(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for_text(id, expected)
                    .unwrap_or_else(|error| panic!("Verify Android {id} == {expected:?}: {error}"));
            }
            Check::CheckboxState(id, expected) => {
                self.ensure_visible(id);
                self.driver
                    .wait_for(
                        &format!("Android {id} state == {expected:?}"),
                        |hierarchy| {
                            let node = hierarchy.by_id(id)?;
                            if !node.checkable {
                                return None;
                            }
                            let matched = match expected {
                                TriState::Checked => node.checked,
                                TriState::Unchecked => {
                                    if id == "checkbox-all" {
                                        let children_clear =
                                            ["checkbox-readme", "checkbox-cargo", "checkbox-main"]
                                                .into_iter()
                                                .filter_map(|child| hierarchy.by_id(child))
                                                .all(|child| !child.checked);
                                        !node.checked && children_clear
                                    } else {
                                        !node.checked
                                    }
                                }
                                TriState::Indeterminate => {
                                    let child_states: Vec<bool> =
                                        ["checkbox-readme", "checkbox-cargo", "checkbox-main"]
                                            .into_iter()
                                            .filter_map(|child| {
                                                hierarchy.by_id(child).map(|n| n.checked)
                                            })
                                            .collect();
                                    let group_mixed = child_states.len() == 3
                                        && child_states.iter().any(|&c| c)
                                        && child_states.iter().any(|&c| !c);
                                    !node.checked && (child_states.len() < 3 || group_mixed)
                                }
                            };
                            matched.then_some(())
                        },
                    )
                    .unwrap_or_else(|error| {
                        panic!("Verify Android {id} state {expected:?}: {error}")
                    });
            }
            Check::CheckboxEnabled(id, expected) => {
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
        let mut panel = AndroidCheckbox::open(mode);
        run_scenario(&mut panel, scenario).await;
        panel
            .driver
            .close()
            .expect("Close Android Component Explorer after Checkbox scenario");
    });
}

macro_rules! android_checkbox_scenarios {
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
            fn default_and_unlabelled_toggle_interactions() {
                run_android_case($mode, Scenario::DefaultAndUnlabelled);
            }

            #[valtron_test]
            fn indeterminate_group_and_disabled_states() {
                run_android_case($mode, Scenario::IndeterminateAndDisabled);
            }

            #[valtron_test]
            fn labels_supporting_help_and_terms_link() {
                run_android_case($mode, Scenario::LabelsSupportingAndLink);
            }

            #[valtron_test]
            fn theme_toggle_switches_appearance_and_restores() {
                run_android_case($mode, Scenario::ThemeToggle);
            }
        }
    };
}

android_checkbox_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_checkbox_scenarios!(on_device, VisualRenderMode::OnDevice);
