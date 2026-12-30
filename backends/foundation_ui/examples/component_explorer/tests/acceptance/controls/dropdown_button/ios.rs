//! Run the shared `DropdownButton` executable specification against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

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
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;

const MENU_IDS: [&str; 5] = [
    "dropdown-export-menu",
    "dropdown-save-menu",
    "dropdown-recent-menu",
    "dropdown-options-menu",
    "dropdown-size-menu",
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

struct IosDropdownButton<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosDropdownButton<'_> {
    fn is_on_screen(state: &IosElementState) -> bool {
        state.exists
            && (state.hittable || !state.enabled)
            && state
                .frame
                .is_some_and(|frame| frame.y >= 0.0 && frame.width > 0.0 && frame.height > 0.0)
    }

    async fn scroll_to_element(&mut self, id: &str) -> bool {
        if let Ok(state) = self.driver.read_element(id).await {
            if Self::is_on_screen(&state) {
                return true;
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let direction = match self.driver.read_element(id).await {
                Ok(state) if Self::is_on_screen(&state) => return true,
                Ok(state) if state.exists && state.frame.is_some_and(|frame| frame.y < 0.0) => {
                    "down"
                }
                _ => "up",
            };
            let _ = self.driver.scroll(direction, None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_on_screen(&state) {
                    return true;
                }
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let _ = self.driver.scroll("down", None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_on_screen(&state) {
                    return true;
                }
            }
        }
        self.driver
            .read_element(id)
            .await
            .is_ok_and(|state| state.exists)
    }

    async fn wait_for_text(&mut self, id: &str, expected: &str) {
        let _ = self.scroll_to_element(id).await;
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

    async fn verify_all_menus_closed(&mut self) {
        self.driver
            .wait_for_elements(&MENU_IDS, "all iOS dropdown menus closed", |states| {
                states.iter().all(|state| !state.exists)
            })
            .await
            .unwrap_or_else(|error| panic!("Expected all iOS dropdown menus closed: {error}"));
    }

    async fn verify_menu_open(&mut self, group: Group, expected: &[&str]) {
        let key = group.key();
        let menu_id = format!("dropdown-{key}-menu");
        let _ = self.scroll_to_element(&menu_id).await;
        let mut ids = Vec::with_capacity(expected.len() + 1);
        ids.push(menu_id);
        for index in 0..expected.len() {
            ids.push(format!("dropdown-{key}-item-{index}"));
        }
        let id_refs: Vec<&str> = ids.iter().map(String::as_str).collect();
        let description = format!("iOS dropdown-{key}-menu open with {expected:?}");
        self.driver
            .wait_for_elements(&id_refs, &description, |states| {
                if states.len() != id_refs.len() || !states[0].exists {
                    return false;
                }
                expected
                    .iter()
                    .enumerate()
                    .all(|(i, want)| states[i + 1].exists && states[i + 1].label.trim() == *want)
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
        let _ = self.scroll_to_element(menu_id).await;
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
                    let is_checked = state.selected || state.label.contains('✓');
                    state.exists && text.trim() == *label && is_checked == *checked
                })
            })
            .await
            .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
    }
}

impl DropdownButtonPanel for IosDropdownButton<'_> {
    async fn act(&mut self, input: Input) {
        match input {
            Input::Observe => {}
            Input::ChoosePrimary(group) => {
                let id = format!("dropdown-{}-primary", group.key());
                let _ = self.scroll_to_element(&id).await;
                let _ = self.driver.tap(&id).await;
            }
            Input::OpenMenu(group) => {
                let id = format!("dropdown-{}-arrow", group.key());
                let _ = self.scroll_to_element(&id).await;
                let _ = self.driver.tap(&id).await;
            }
            Input::ChooseItem(group, index) => {
                let id = format!("dropdown-{}-item-{index}", group.key());
                let _ = self.scroll_to_element(&id).await;
                self.driver
                    .tap(&id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
            }
            Input::OpenOptions => {
                let _ = self.scroll_to_element("dropdown-options").await;
                self.driver
                    .tap("dropdown-options")
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS dropdown-options: {error}"));
            }
            Input::ToggleOption(option) => {
                let id = option.id();
                let _ = self.scroll_to_element(id).await;
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
            }
            Input::OpenSizes => {
                let _ = self.scroll_to_element("dropdown-size").await;
                self.driver
                    .tap("dropdown-size")
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS dropdown-size: {error}"));
            }
            Input::ChooseSize(size) => {
                let id = size.id();
                let _ = self.scroll_to_element(id).await;
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap iOS {id}: {error}"));
            }
            Input::Dismiss => {
                let _ = self.driver.press_key("escape").await;
            }
            Input::ClickOutside => {
                let _ = self.scroll_to_element("dropdown-last-prefix").await;
                self.driver
                    .tap("dropdown-last-prefix")
                    .await
                    .unwrap_or_else(|error| panic!("Tap outside iOS dropdown menu: {error}"));
            }
        }
        let _ = self.driver.wait_settled().await;
    }

    async fn verify(&mut self, check: Check) {
        match check {
            Check::LastAction(expected) => self.wait_for_text("dropdown-last", expected).await,
            Check::MenuOpen(group, items) => self.verify_menu_open(group, items).await,
            Check::AllMenusClosed => self.verify_all_menus_closed().await,
            Check::OptionsMenu(expected) => {
                self.verify_checkable_menu("dropdown-options-menu", &OPTION_IDS, expected)
                    .await;
            }
            Check::SizesMenu(expected) => {
                self.verify_checkable_menu("dropdown-size-menu", &SIZE_IDS, expected)
                    .await;
            }
            Check::SizeLabel(expected) => self.wait_for_text("dropdown-size", expected).await,
            Check::PrimaryLabel(group, expected) => {
                let id = format!("dropdown-{}-primary", group.key());
                self.wait_for_text(&id, expected).await;
            }
            Check::Disabled(group, expected) => {
                let primary = format!("dropdown-{}-primary", group.key());
                let arrow = format!("dropdown-{}-arrow", group.key());
                let _ = self.scroll_to_element(&primary).await;
                let ids = [primary.as_str(), arrow.as_str()];
                let description = format!("iOS {primary}/{arrow} disabled == {expected}");
                self.driver
                    .wait_for_elements(&ids, &description, |states| {
                        states.len() == 2
                            && states[0].exists
                            && states[1].exists
                            && states[0].enabled != expected
                            && states[1].enabled != expected
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::Busy(group, expected) => {
                let primary = format!("dropdown-{}-primary", group.key());
                let loader = format!("dropdown-{}-loader", group.key());
                let _ = self.scroll_to_element(&primary).await;
                let description = format!("iOS {loader} present == {expected}");
                self.driver
                    .wait_for_element(&loader, &description, |state| state.exists == expected)
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
            Check::Selected(group, expected) => {
                let primary = format!("dropdown-{}-primary", group.key());
                let arrow = format!("dropdown-{}-arrow", group.key());
                let _ = self.scroll_to_element(&primary).await;
                let ids = [primary.as_str(), arrow.as_str()];
                let description = format!("iOS {primary}/{arrow} selected == {expected}");
                self.driver
                    .wait_for_elements(&ids, &description, |states| {
                        states.len() == 2
                            && states[0].exists
                            && states[1].exists
                            && states[0].selected == expected
                            && states[1].selected == expected
                    })
                    .await
                    .unwrap_or_else(|error| panic!("Expected {description}: {error}"));
            }
        }
    }
}

fn run_ios_scenario(mode: VisualRenderMode, steps: &[Step]) {
    block_on_future_scoped(async move {
        let mut driver = IosExplorerDriver::start(mode)
            .await
            .unwrap_or_else(|error| panic!("Start iOS Explorer ({mode:?}): {error}"));
        driver
            .open_panel("DropdownButton")
            .await
            .expect("Open DropdownButton panel on iOS");
        let mut panel = IosDropdownButton {
            driver: &mut driver,
        };
        DropdownButtonSpec::new(&mut panel).run(steps).await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! ios_dropdown_button_scenarios {
    ($mod_name:ident, $mode:expr) => {
        mod $mod_name {
            use super::*;

            #[valtron_test]
            fn default_gallery_renders_split_buttons() {
                run_ios_scenario($mode, DEFAULT_GALLERY);
            }

            #[valtron_test]
            fn export_primary_and_menu_actions_update_report() {
                run_ios_scenario($mode, EXPORT_PRIMARY_AND_MENU);
            }

            #[valtron_test]
            fn save_primary_and_menu_actions_update_report() {
                run_ios_scenario($mode, SAVE_PRIMARY_AND_MENU);
            }

            #[valtron_test]
            fn recent_primary_and_menu_actions_update_report() {
                run_ios_scenario($mode, RECENT_PRIMARY_AND_MENU);
            }

            #[valtron_test]
            fn escape_dismisses_open_dropdown_menus() {
                run_ios_scenario($mode, DISMISS_OPEN_MENUS);
            }

            #[valtron_test]
            fn outside_click_dismisses_open_dropdown_menu() {
                run_ios_scenario($mode, OUTSIDE_CLICK_DISMISSES_MENU);
            }

            #[valtron_test]
            fn toolbar_size_menu_switches_to_large() {
                run_ios_scenario($mode, TOOLBAR_SIZE_SELECTION);
            }

            #[valtron_test]
            fn toolbar_disabled_blocks_all_split_buttons() {
                run_ios_scenario($mode, TOOLBAR_DISABLED_BLOCKS_CONTROLS);
            }

            #[valtron_test]
            fn toolbar_loading_marks_only_save_busy_and_keeps_menu_openable() {
                run_ios_scenario($mode, TOOLBAR_LOADING_ONLY_SAVE_BUSY);
            }

            #[valtron_test]
            fn toolbar_selected_and_shadow_options_toggle_cleanly() {
                run_ios_scenario($mode, TOOLBAR_SELECTED_AND_SHADOW);
            }

            #[valtron_test]
            fn toolbar_compact_and_all_sizes_toggle_cleanly() {
                run_ios_scenario($mode, TOOLBAR_COMPACT_AND_ALL_SIZES);
            }
        }
    };
}

ios_dropdown_button_scenarios!(server_rendered, VisualRenderMode::ServerRendered);
ios_dropdown_button_scenarios!(on_device, VisualRenderMode::OnDevice);
