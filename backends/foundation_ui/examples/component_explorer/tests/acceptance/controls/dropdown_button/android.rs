//! Run the shared `DropdownButton` executable specification on Android in both render modes.

use std::future::Future;

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use super::{
    dsl::{DropdownButtonSpec, Step},
    protocol::{Check, DropdownButtonPanel, Group, Input},
    spec::{
        DEFAULT_GALLERY, DISMISS_OPEN_MENUS, EXPORT_PRIMARY_AND_MENU, OUTSIDE_CLICK_DISMISSES_MENU,
        RECENT_PRIMARY_AND_MENU, SAVE_PRIMARY_AND_MENU, TOOLBAR_COMPACT_AND_ALL_SIZES,
        TOOLBAR_DISABLED_BLOCKS_CONTROLS, TOOLBAR_LOADING_ONLY_SAVE_BUSY,
        TOOLBAR_SELECTED_AND_SHADOW, TOOLBAR_SIZE_SELECTION,
    },
};
use crate::support::android::AndroidExplorerDriver;

const MENU_IDS: [&str; 11] = [
    "ewe-popover-backdrop",
    "dropdown-export-menu",
    "dropdown-save-menu",
    "dropdown-recent-menu",
    "dropdown-options-menu",
    "dropdown-size-menu",
    "dropdown-export-item-0",
    "dropdown-save-item-0",
    "dropdown-recent-item-0",
    "dropdown-option-disabled",
    "dropdown-size-xs",
];

const OPTION_IDS: [&str; 5] = [
    "dropdown-option-disabled",
    "dropdown-option-loading",
    "dropdown-option-selected",
    "dropdown-option-compact",
    "dropdown-option-shadow",
];

const SIZE_IDS: [&str; 4] = [
    "dropdown-size-xs",
    "dropdown-size-small",
    "dropdown-size-medium",
    "dropdown-size-large",
];

struct AndroidDropdownButton {
    driver: AndroidExplorerDriver,
}

impl AndroidDropdownButton {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("DropdownButton")
            .unwrap_or_else(|error| panic!("Open DropdownButton panel on Android: {error}"));
        Self { driver }
    }

    fn ensure_visible(&self, id: &str) {
        let _ = self.driver.scroll_to(id);
    }

    fn verify_all_menus_closed(&self) {
        self.driver
            .wait_for("all Android dropdown menus closed", |hierarchy| {
                MENU_IDS
                    .iter()
                    .all(|id| hierarchy.by_id(id).is_none())
                    .then_some(())
            })
            .unwrap_or_else(|error| panic!("Expected all Android dropdown menus closed: {error}"));
    }

    fn verify_menu_open(&self, group: Group, expected: &[&str]) {
        let key = group.key();
        let menu_id = format!("dropdown-{key}-menu");
        self.driver
            .wait_for(
                &format!("Android {menu_id} open with {expected:?}"),
                |hierarchy| {
                    for (index, want) in expected.iter().enumerate() {
                        let item_id = format!("dropdown-{key}-item-{index}");
                        let node = hierarchy.by_id(&item_id)?;
                        if node.effective_text().trim() != *want {
                            return None;
                        }
                    }
                    Some(())
                },
            )
            .unwrap_or_else(|error| panic!("Verify Android {menu_id} {expected:?}: {error}"));
    }

    fn verify_checkable_menu(&self, menu_id: &str, item_ids: &[&str], expected: &[(&str, bool)]) {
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

impl DropdownButtonPanel for AndroidDropdownButton {
    fn act(&mut self, input: Input) -> impl Future<Output = ()> {
        match input {
            Input::Observe => {}
            Input::ChoosePrimary(group) => {
                let id = format!("dropdown-{}-primary", group.key());
                self.ensure_visible(&id);
                let _ = self.driver.tap(&id);
            }
            Input::OpenMenu(group) => {
                let id = format!("dropdown-{}-arrow", group.key());
                self.ensure_visible(&id);
                let _ = self.driver.tap(&id);
            }
            Input::ChooseItem(group, index) => {
                let id = format!("dropdown-{}-item-{index}", group.key());
                self.driver
                    .wait_for_id(&id)
                    .unwrap_or_else(|error| panic!("Wait for Android {id}: {error}"));
                self.driver
                    .tap(&id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::OpenOptions => {
                self.ensure_visible("dropdown-options");
                self.driver
                    .tap("dropdown-options")
                    .unwrap_or_else(|error| panic!("Tap Android dropdown-options: {error}"));
            }
            Input::ToggleOption(option) => {
                let id = option.id();
                self.driver
                    .wait_for_id(id)
                    .unwrap_or_else(|error| panic!("Wait for Android {id}: {error}"));
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::OpenSizes => {
                self.ensure_visible("dropdown-size");
                self.driver
                    .tap("dropdown-size")
                    .unwrap_or_else(|error| panic!("Tap Android dropdown-size: {error}"));
            }
            Input::ChooseSize(size) => {
                let id = size.id();
                self.driver
                    .wait_for_id(id)
                    .unwrap_or_else(|error| panic!("Wait for Android {id}: {error}"));
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap Android {id}: {error}"));
            }
            Input::Dismiss => {
                self.driver
                    .press_back()
                    .unwrap_or_else(|error| panic!("Press Android Back to dismiss menu: {error}"));
            }
            Input::ClickOutside => {
                if let Ok(Some(backdrop)) = self.driver.node("ewe-popover-backdrop") {
                    let x = backdrop.bounds.left + 20;
                    let y = backdrop.bounds.top + 120;
                    self.driver.ui().tap_point(x, y).unwrap_or_else(|error| {
                        panic!("Tap outside Android popover backdrop: {error}")
                    });
                } else {
                    self.ensure_visible("dropdown-last-prefix");
                    self.driver
                        .tap("dropdown-last-prefix")
                        .unwrap_or_else(|error| {
                            panic!("Tap outside Android dropdown menu: {error}")
                        });
                }
            }
        }
        let _ = self.driver.wait_for_settled();
        std::future::ready(())
    }

    fn verify(&mut self, check: Check) -> impl Future<Output = ()> {
        match check {
            Check::LastAction(expected) => {
                self.ensure_visible("dropdown-last");
                self.driver
                    .wait_for_text("dropdown-last", expected)
                    .unwrap_or_else(|error| {
                        panic!("Verify Android dropdown-last == {expected:?}: {error}")
                    });
            }
            Check::MenuOpen(group, items) => self.verify_menu_open(group, items),
            Check::AllMenusClosed => self.verify_all_menus_closed(),
            Check::OptionsMenu(expected) => {
                self.verify_checkable_menu("dropdown-options-menu", &OPTION_IDS, expected);
            }
            Check::SizesMenu(expected) => {
                self.verify_checkable_menu("dropdown-size-menu", &SIZE_IDS, expected);
            }
            Check::SizeLabel(expected) => {
                self.ensure_visible("dropdown-size");
                self.driver
                    .wait_for_text("dropdown-size", expected)
                    .unwrap_or_else(|error| {
                        panic!("Verify Android dropdown-size == {expected:?}: {error}")
                    });
            }
            Check::PrimaryLabel(group, expected) => {
                let id = format!("dropdown-{}-primary", group.key());
                self.ensure_visible(&id);
                self.driver
                    .wait_for_text(&id, expected)
                    .unwrap_or_else(|error| panic!("Verify Android {id} == {expected:?}: {error}"));
            }
            Check::Disabled(group, expected) => {
                let primary = format!("dropdown-{}-primary", group.key());
                let arrow = format!("dropdown-{}-arrow", group.key());
                self.ensure_visible(&primary);
                self.driver
                    .wait_for(
                        &format!("Android {primary}/{arrow} disabled == {expected}"),
                        |hierarchy| {
                            let p = hierarchy.by_id(&primary)?;
                            let a = hierarchy.by_id(&arrow)?;
                            (p.enabled != expected && a.enabled != expected).then_some(())
                        },
                    )
                    .unwrap_or_else(|error| {
                        panic!("Verify Android {primary}/{arrow} disabled={expected}: {error}")
                    });
            }
            Check::Busy(group, expected) => {
                let primary = format!("dropdown-{}-primary", group.key());
                let loader = format!("dropdown-{}-loader", group.key());
                self.ensure_visible(&primary);
                self.driver
                    .wait_for(
                        &format!("Android {loader} present == {expected}"),
                        |hierarchy| (hierarchy.by_id(&loader).is_some() == expected).then_some(()),
                    )
                    .unwrap_or_else(|error| {
                        panic!("Verify Android {loader} busy={expected}: {error}")
                    });
            }
            Check::Selected(group, expected) => {
                let primary = format!("dropdown-{}-primary", group.key());
                let arrow = format!("dropdown-{}-arrow", group.key());
                self.ensure_visible(&primary);
                self.driver
                    .wait_for(
                        &format!("Android {primary}/{arrow} selected == {expected}"),
                        |hierarchy| {
                            let p = hierarchy.by_id(&primary)?;
                            let a = hierarchy.by_id(&arrow)?;
                            let primary_selected = p.selected || p.checked;
                            let arrow_selected = a.selected || a.checked;
                            (primary_selected == expected && arrow_selected == expected)
                                .then_some(())
                        },
                    )
                    .unwrap_or_else(|error| {
                        panic!("Verify Android {primary}/{arrow} selected={expected}: {error}")
                    });
            }
        }
        std::future::ready(())
    }
}

fn run_android_scenario(mode: VisualRenderMode, steps: &[Step]) {
    let mut panel = AndroidDropdownButton::open(mode);
    block_on_future_scoped(DropdownButtonSpec::new(&mut panel).run(steps));
    panel
        .driver
        .close()
        .expect("Close Android Component Explorer after scenario");
}

macro_rules! android_dropdown_button_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn default_gallery_renders_split_buttons() {
                run_android_scenario($mode, DEFAULT_GALLERY);
            }

            #[valtron_test]
            fn export_primary_and_menu_actions_update_report() {
                run_android_scenario($mode, EXPORT_PRIMARY_AND_MENU);
            }

            #[valtron_test]
            fn save_primary_and_menu_actions_update_report() {
                run_android_scenario($mode, SAVE_PRIMARY_AND_MENU);
            }

            #[valtron_test]
            fn recent_primary_and_menu_actions_update_report() {
                run_android_scenario($mode, RECENT_PRIMARY_AND_MENU);
            }

            #[valtron_test]
            fn escape_dismisses_open_dropdown_menus() {
                run_android_scenario($mode, DISMISS_OPEN_MENUS);
            }

            #[valtron_test]
            fn outside_click_dismisses_open_dropdown_menu() {
                run_android_scenario($mode, OUTSIDE_CLICK_DISMISSES_MENU);
            }

            #[valtron_test]
            fn toolbar_size_menu_switches_to_large() {
                run_android_scenario($mode, TOOLBAR_SIZE_SELECTION);
            }

            #[valtron_test]
            fn toolbar_disabled_blocks_all_split_buttons() {
                run_android_scenario($mode, TOOLBAR_DISABLED_BLOCKS_CONTROLS);
            }

            #[valtron_test]
            fn toolbar_loading_marks_only_save_busy_and_keeps_menu_openable() {
                run_android_scenario($mode, TOOLBAR_LOADING_ONLY_SAVE_BUSY);
            }

            #[valtron_test]
            fn toolbar_selected_and_shadow_options_toggle_cleanly() {
                run_android_scenario($mode, TOOLBAR_SELECTED_AND_SHADOW);
            }

            #[valtron_test]
            fn toolbar_compact_and_all_sizes_toggle_cleanly() {
                run_android_scenario($mode, TOOLBAR_COMPACT_AND_ALL_SIZES);
            }
        }
    };
}

android_dropdown_button_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
android_dropdown_button_scenarios!(on_device, VisualRenderMode::OnDevice);
