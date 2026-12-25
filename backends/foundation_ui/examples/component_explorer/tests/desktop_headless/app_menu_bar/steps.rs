//! Explicit Given, When, and Then steps for `AppMenuBar` acceptance scenarios.

use super::protocol::Driver;

pub(super) struct Steps<D> {
    driver: D,
    baseline_actions: usize,
}

impl<D: Driver> Steps<D> {
    pub(super) fn new(driver: D) -> Self {
        Self {
            driver,
            baseline_actions: 0,
        }
    }

    pub(super) fn given_explorer(&mut self) {
        self.baseline_actions = self.driver.action_count();
    }

    pub(super) fn given_edit_open_from_components_tab(&mut self) {
        self.driver.focus_components_tab();
        assert_eq!(
            self.driver.focused_name().as_deref(),
            Some("catalog-components")
        );
        self.baseline_actions = self.driver.action_count();
        self.driver.click_heading("application");
        self.driver.click_heading("edit");
        assert!(self.driver.is_menu_popup_visible("edit"));
        assert_eq!(self.driver.action_count(), self.baseline_actions);
    }

    pub(super) fn given_application_menu_open(&mut self) {
        self.baseline_actions = self.driver.action_count();
        self.driver.click_heading("application");
        assert!(self.driver.is_menu_popup_visible("application"));
        assert!(!self.driver.is_menu_popup_visible("edit"));
    }

    pub(super) fn given_stories_page(&mut self) {
        self.driver.switch_to_stories();
        assert_eq!(
            self.driver.current_section_title().as_deref(),
            Some("Stories")
        );
        self.baseline_actions = self.driver.action_count();
    }

    pub(super) fn given_french_selected(&mut self) {
        self.driver.click_heading("application");
        self.driver.open_submenu("language");
        self.driver.click_item("language-fr");
        let sync = self.driver.inspect_menu_sync();
        assert!(sync.window_fr_checked);
        assert!(sync.system_fr_checked);
        assert!(!sync.window_en_checked);
        assert!(!sync.system_en_checked);
    }

    pub(super) fn when_press_escape(&mut self) {
        self.driver.press_key("escape");
    }

    pub(super) fn when_move_right(&mut self) {
        self.driver.press_key("right");
    }

    pub(super) fn when_select_dark_appearance(&mut self) {
        self.driver.click_heading("application");
        self.driver.open_submenu("appearance");
        self.driver.click_item("appearance-dark");
    }

    pub(super) fn when_choose_open_from_application_menu(&mut self) {
        self.driver.click_heading("application");
        assert!(self.driver.is_menu_popup_visible("application"));
        self.driver.click_item("open");
    }

    pub(super) fn when_choose_open_website_from_help_menu(&mut self) {
        self.driver.click_heading("help");
        assert!(self.driver.is_menu_popup_visible("help"));
        self.driver.click_item("open-website");
    }

    pub(super) fn when_press_primary_open_shortcut(&mut self) {
        let key = if cfg!(target_os = "macos") {
            "cmd-o"
        } else {
            "ctrl-o"
        };
        self.driver.press_key(key);
    }

    pub(super) fn then_edit_closed_focus_restored_and_no_action_ran(&mut self) {
        assert!(!self.driver.is_menu_popup_visible("edit"));
        assert_eq!(
            self.driver.focused_name().as_deref(),
            Some("catalog-components")
        );
        assert_eq!(self.driver.action_count(), self.baseline_actions);
    }

    pub(super) fn then_edit_open_and_application_closed_without_action(&mut self) {
        assert!(self.driver.is_menu_popup_visible("edit"));
        assert!(!self.driver.is_menu_popup_visible("application"));
        assert_eq!(self.driver.action_count(), self.baseline_actions);
    }

    pub(super) fn then_dark_and_french_checked_in_both_menus(&mut self) {
        let sync = self.driver.inspect_menu_sync();
        assert!(sync.dark_mode);
        assert!(!sync.window_light_checked);
        assert!(sync.window_dark_checked);
        assert!(!sync.system_light_checked);
        assert!(sync.system_dark_checked);
        assert!(!sync.window_en_checked);
        assert!(!sync.window_zh_checked);
        assert!(sync.window_fr_checked);
        assert!(!sync.system_en_checked);
        assert!(!sync.system_zh_checked);
        assert!(sync.system_fr_checked);
    }

    pub(super) fn then_components_displayed_with_one_open_action_and_no_external_link(&mut self) {
        assert_eq!(
            self.driver.current_section_title().as_deref(),
            Some("Components")
        );
        assert!(!self.driver.is_menu_popup_visible("application"));
        assert!(!self.driver.is_menu_popup_visible("help"));
        assert_eq!(self.driver.action_count(), self.baseline_actions + 1);
        assert_eq!(self.driver.take_link_requests(), Vec::<String>::new());
    }

    pub(super) fn then_structure_and_disabled_documentation_match_kit(&mut self) {
        let structure = self.driver.inspect_structure();
        assert_eq!(
            structure.headings,
            vec!["Component Explorer", "Edit", "Go", "Help"]
        );
        assert!(!structure.documentation_enabled_in_window);
        assert!(structure.documentation_disabled_in_system);
        assert!(structure.open_action_matches_open_website);

        let before = self.driver.action_count();
        self.driver.dispatch_disabled_documentation();
        assert_eq!(self.driver.action_count(), before);
    }

    pub(super) fn then_edit_active_and_application_idle_across_themes_and_widths(&mut self) {
        for dark in [false, true] {
            for width in [1320.0_f32, 640.0_f32] {
                self.driver.set_viewport_and_theme(width, dark);
                self.driver.click_heading("edit");
                let style = self.driver.inspect_edit_vs_application_style();
                assert!(
                    style.active_has_fill && style.active_expanded,
                    "Edit must show active treatment (dark={dark}, width={width})"
                );
                assert!(
                    !style.idle_has_fill && !style.idle_expanded,
                    "Application heading must show idle treatment (dark={dark}, width={width})"
                );
                self.driver.press_key("escape");
            }
        }
    }
}
