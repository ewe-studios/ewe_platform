//! Provide Given, When, and Then steps for `Settings` acceptance tests.

use super::protocol::{Page, SettingsDriver};

pub(super) struct Steps<D> {
    driver: D,
    before: Page,
    now: Page,
    variant_snapshot: Page,
    size_snapshot: Page,
    links: Vec<String>,
}

impl<D: SettingsDriver> Steps<D> {
    pub(super) fn new(driver: D) -> Self {
        Self {
            driver,
            before: Page::default(),
            now: Page::default(),
            variant_snapshot: Page::default(),
            size_snapshot: Page::default(),
            links: Vec::new(),
        }
    }

    fn snapshot(&mut self) {
        self.now = self.driver.read();
    }

    // ---- Given steps ----

    pub(super) fn given_component_gallery_open(&mut self) {
        self.before = self.driver.read();
    }

    pub(super) fn given_settings_open(&mut self) {
        self.driver.open_settings();
        self.before = self.driver.read();
    }

    pub(super) fn given_about_open(&mut self) {
        self.driver.open_settings();
        self.driver.click("settings-nav-about");
        self.before = self.driver.read();
    }

    pub(super) fn given_updates_open(&mut self) {
        self.driver.open_settings();
        self.driver.click("settings-nav-software-update");
        self.before = self.driver.read();
    }

    pub(super) fn given_update_search_visible(&mut self) {
        self.driver.open_settings();
        self.driver.click("settings-density-compact");
        self.driver.type_into("settings-search", "update");
        self.before = self.driver.read();
    }

    pub(super) fn given_font_size_at_max(&mut self) {
        self.driver.open_settings();
        self.driver.replace_text("settings-font-size", "72");
        self.before = self.driver.read();
    }

    pub(super) fn given_line_height_at_min(&mut self) {
        self.driver.open_settings();
        self.driver.replace_text("settings-line-height", "8");
        self.before = self.driver.read();
    }

    pub(super) fn given_group_variant_is_normal(&mut self) {
        self.driver.open_settings();
        self.driver.click("settings-group-variant-trigger");
        self.driver.click("settings-group-variant-normal");
        self.before = self.driver.read();
    }

    pub(super) fn given_group_variant_is_fill(&mut self) {
        self.driver.open_settings();
        self.driver.click("settings-group-variant-trigger");
        self.driver.click("settings-group-variant-fill");
        self.before = self.driver.read();
    }

    pub(super) fn given_density_is_compact(&mut self) {
        self.driver.open_settings();
        self.driver.click("settings-density-compact");
        self.before = self.driver.read();
    }

    pub(super) fn given_disable_settings_on(&mut self) {
        self.driver.open_settings();
        self.driver.click("settings-disable-settings");
        self.before = self.driver.read();
    }

    pub(super) fn given_cli_path_is_bin_sh_and_locked(&mut self) {
        self.driver.open_settings();
        self.driver.replace_text("settings-cli-path", "/bin/sh");
        self.driver.click("settings-disable-settings");
        self.before = self.driver.read();
    }

    pub(super) fn given_cli_path_is_bin_sh(&mut self) {
        self.driver.open_settings();
        self.driver.replace_text("settings-cli-path", "/bin/sh");
        self.before = self.driver.read();
    }

    // ---- When steps ----

    pub(super) fn when_open_settings(&mut self) {
        self.driver.open_settings();
        self.snapshot();
    }

    pub(super) fn when_read_appearance_options(&mut self) {
        self.driver.click("settings-group-variant-trigger");
        self.variant_snapshot = self.driver.read();
        self.driver.click("settings-select-dismiss");
        self.driver.click("settings-group-size-trigger");
        self.size_snapshot = self.driver.read();
        self.driver.click("settings-select-dismiss");
        self.snapshot();
    }

    pub(super) fn when_click(&mut self, id: &str) {
        self.driver.click(id);
        self.snapshot();
    }

    pub(super) fn when_try_click(&mut self, id: &str) {
        self.driver.try_click(id);
        self.snapshot();
    }

    pub(super) fn when_search(&mut self, query: &str) {
        self.driver.type_into("settings-search", query);
        self.snapshot();
    }

    pub(super) fn when_clear_search(&mut self) {
        self.driver.clear_search();
        self.snapshot();
    }

    pub(super) fn when_choose_courier_new(&mut self) {
        self.driver.click("settings-font-family-trigger");
        self.driver.click("settings-font-family-courier-new");
        self.snapshot();
    }

    pub(super) fn when_choose_variant(&mut self, value: &str) {
        self.driver.click("settings-group-variant-trigger");
        self.driver.click(&format!("settings-group-variant-{value}"));
        self.snapshot();
    }

    pub(super) fn when_enable_disable_settings(&mut self) {
        self.driver.click("settings-disable-settings");
        self.driver.try_click("settings-font-size-increase");
        self.driver.try_click("settings-line-height-decrease");
        self.snapshot();
    }

    pub(super) fn when_release_disable_settings_and_increase_font(&mut self) {
        self.driver.click("settings-disable-settings");
        self.variant_snapshot = self.driver.read();
        self.driver.click("settings-font-size-increase");
        self.snapshot();
    }

    pub(super) fn when_toggle_auto_update_and_reset(&mut self) {
        self.driver.click("settings-updates-auto-update");
        self.variant_snapshot = self.driver.read();
        self.driver.click("settings-reset-all");
        self.snapshot();
    }

    pub(super) fn when_edit_cli_path(&mut self, value: &str) {
        self.driver.replace_text("settings-cli-path", value);
        self.snapshot();
    }

    pub(super) fn when_try_type_cli_path(&mut self, text: &str) {
        self.driver.try_type_into("settings-cli-path", text);
        self.snapshot();
    }

    pub(super) fn when_open_link(&mut self, id: &str) {
        self.driver.click(id);
        self.links.extend(self.driver.take_link_requests());
        self.snapshot();
    }

    pub(super) fn when_read_page(&mut self) {
        self.snapshot();
    }

    // ---- Then steps ----

    pub(super) fn then_initial_layout_and_navigation_match_kit(&self) {
        let labels: Vec<&str> = self
            .now
            .nav_items
            .iter()
            .map(|(_, t)| t.as_str())
            .collect();
        assert_eq!(
            labels,
            [
                "Preferences",
                "General",
                "Appearance",
                "Font",
                "Other",
                "Application",
                "Software Update",
                "About",
            ]
        );
        assert_eq!(self.now.title, "Settings");
        assert_eq!(self.now.group_variant_label, "Outline");
        assert!(self.now.group_variant.present);
        assert!(self.now.group_size.present);
        assert_eq!(self.now.group_size_label, "Medium");
        assert!(self.now.general_help.present);
        assert!(self.now.group_appearance.present);
        assert!(self.now.group_other.present);
        assert!(self.now.group_other_box.border.is_some());
        assert!(self.now.other_repository.present);
        assert!(self.now.toolbar_open_font.present);
        assert!(self.now.toolbar_reveal_line_height.present);
        assert!(self.now.toolbar_reveal_auto_update.present);
        assert!(self.now.toolbar_search_update.present);
        assert_eq!(self.now.showing_status, "Showing: General");
    }

    pub(super) fn then_appearance_options_and_defaults_match(&self) {
        assert_eq!(self.now.dark_mode.checked, Some(false));
        assert_eq!(self.now.auto_switch_theme.checked, Some(false));
        assert_eq!(self.now.resettable.checked, Some(true));
        assert_eq!(
            self.variant_snapshot.group_variant_options,
            ["Normal", "Outline", "Fill"]
        );
        assert_eq!(
            self.size_snapshot.group_size_options,
            ["Medium", "Small", "XSmall"]
        );
    }

    pub(super) fn then_font_group_and_footer_visible(&self) {
        assert_eq!(self.now.active_heading, "General");
        assert!(self.now.font_family.present);
        assert!(self.now.font_size.present);
        assert!(self.now.line_height.present);
        assert_eq!(
            self.now.font_footer,
            "Font preferences apply to this story only."
        );
    }

    pub(super) fn then_line_height_revealed_and_focus_preserved(&self) {
        assert_eq!(self.now.active_heading, "General");
        assert_eq!(self.now.showing_status, "Showing: General");
        assert!(self.now.row_line_height.fill.is_some());
        assert_eq!(
            self.now.focused.as_deref(),
            Some("settings-reveal-line-height")
        );
    }

    pub(super) fn then_auto_update_revealed_and_focus_preserved(&self) {
        assert_eq!(self.now.active_heading, "Software Update");
        assert_eq!(self.now.showing_status, "Showing: Software Update");
        assert!(self.now.updates_auto_update.present);
        assert!(self.now.row_updates_auto_update.fill.is_some());
        assert_eq!(
            self.now.focused.as_deref(),
            Some("settings-reveal-auto-update")
        );
    }

    pub(super) fn then_only_updates_matches_with_switches_on(&self) {
        let labels: Vec<&str> = self
            .now
            .nav_items
            .iter()
            .map(|(_, t)| t.as_str())
            .collect();
        assert_eq!(labels, ["Application", "Software Update"]);
        assert_eq!(self.now.search_value, "update");
        assert!(self.now.group_updates.present);
        assert_eq!(self.now.enable_notifications.checked, Some(true));
        assert_eq!(self.now.updates_auto_update.checked, Some(true));
        assert!(!self.now.group_appearance.present);
    }

    pub(super) fn then_full_navigation_returns_and_density_preserved(&self) {
        let labels: Vec<&str> = self
            .now
            .nav_items
            .iter()
            .map(|(_, t)| t.as_str())
            .collect();
        assert!(labels.contains(&"General"));
        assert!(labels.contains(&"Software Update"));
        assert!(labels.contains(&"About"));
        assert_eq!(self.now.density_compact.selected, Some(true));
    }

    pub(super) fn then_courier_new_selected_without_changing_app_font(&self) {
        assert_eq!(self.now.font_family_label, "Courier New");
        assert_eq!(self.now.app_font_family, self.before.app_font_family);
    }

    pub(super) fn then_font_size_stays_72_and_line_height_unchanged(&self) {
        assert_eq!(self.now.font_size.value.as_deref(), Some("72"));
        assert_eq!(self.now.font_size_increase.enabled, Some(false));
        assert_eq!(self.now.line_height.value, self.before.line_height.value);
    }

    pub(super) fn then_line_height_stays_8_and_font_size_unchanged(&self) {
        assert_eq!(self.now.line_height.value.as_deref(), Some("8"));
        assert_eq!(self.now.line_height_decrease.enabled, Some(false));
        assert_eq!(self.now.font_size.value, self.before.font_size.value);
    }

    pub(super) fn then_outline_restored_with_values_intact(&self) {
        assert_eq!(self.now.group_variant_label, "Outline");
        assert!(self.now.group_appearance_box.border.is_some());
        assert_eq!(self.now.font_size.value, self.before.font_size.value);
    }

    pub(super) fn then_compact_selected_with_reset_offered(&self) {
        assert_eq!(self.now.density_compact.selected, Some(true));
        assert_eq!(self.now.density_comfortable.selected, Some(false));
        assert!(self.now.density_reset.present);
    }

    pub(super) fn then_comfortable_restored(&self) {
        assert_eq!(self.now.density_comfortable.selected, Some(true));
        assert_eq!(self.now.density_compact.selected, Some(false));
        assert!(!self.now.reset_all.present);
    }

    pub(super) fn then_font_inputs_disabled_and_foo_available(&self) {
        assert_eq!(self.now.disable_settings.checked, Some(true));
        assert_eq!(self.now.disable_settings.enabled, Some(true));
        assert_eq!(self.now.foo.enabled, Some(true));
        assert_eq!(self.now.font_size.enabled, Some(false));
        assert_eq!(self.now.line_height.enabled, Some(false));
        assert_eq!(self.now.font_size.value.as_deref(), Some("14"));
        assert_eq!(self.now.line_height.value.as_deref(), Some("12"));
    }

    pub(super) fn then_foo_off_and_font_size_accepts_increase(&self) {
        assert_eq!(self.variant_snapshot.foo.checked, Some(false));
        assert_eq!(self.variant_snapshot.disable_settings.checked, Some(false));
        assert_eq!(self.now.font_size.value.as_deref(), Some("15"));
    }

    pub(super) fn then_auto_update_toggles_and_reset_restores_both(&self) {
        assert_eq!(self.variant_snapshot.updates_auto_update.checked, Some(false));
        assert_eq!(self.variant_snapshot.enable_notifications.checked, Some(true));
        assert_eq!(self.now.updates_auto_update.checked, Some(true));
        assert_eq!(self.now.enable_notifications.checked, Some(true));
    }

    pub(super) fn then_about_links_and_hero_match_kit(&self) {
        assert!(self.now.group_links.present);
        assert!(self.now.about_logo.present);
        assert_eq!(self.now.about_name, "GPUI Component");
        assert_eq!(
            self.now.about_subtitle,
            "Rust GUI components for building fantastic cross-platform desktop application by using GPUI."
        );
        assert_eq!(
            self.now.link_row_labels,
            ["GitHub Repository", "Documentation", "Website"]
        );
        assert_eq!(self.now.about_repository.text, "Repository...");
        assert_eq!(self.now.about_rust_docs.text, "Rust Docs...");
        assert_eq!(self.now.about_website.text, "Website...");
    }

    pub(super) fn then_page_description_matches_kit(&self) {
        assert_eq!(
            self.now.description,
            "A collection of settings groups and items for the application."
        );
    }

    pub(super) fn then_foo_reflects_lock_state(&self) {
        assert_eq!(self.now.disable_settings.checked, Some(true));
        assert_eq!(self.now.foo.checked, Some(true));
    }

    pub(super) fn then_only_foo_visible_with_lock_off(&self) {
        assert!(self.now.foo.present);
        assert_eq!(self.now.foo.checked, Some(false));
        assert!(!self.now.disable_settings.present);
        assert!(!self.now.group_appearance.present);
        assert!(!self.now.group_font.present);
    }

    pub(super) fn then_fill_replaces_outline_without_changing_font(&self) {
        assert_eq!(self.now.group_variant_label, "Fill");
        assert!(self.now.group_font_box.fill.is_some());
        assert!(self.now.group_font_box.border.is_none());
        assert_eq!(self.now.font_family_label, "Arial");
        assert_eq!(self.now.font_size.value.as_deref(), Some("14"));
    }

    pub(super) fn then_normal_restores_plain_layout(&self) {
        assert_eq!(self.now.group_variant_label, "Normal");
        assert!(self.now.group_font_box.border.is_none());
        assert!(self.now.group_font_box.fill.is_none());
        assert_eq!(self.now.font_family_label, "Arial");
    }

    pub(super) fn then_font_and_other_defaults_match(&self) {
        assert_eq!(self.now.font_family_label, "Arial");
        assert_eq!(self.now.font_size.value.as_deref(), Some("14"));
        assert_eq!(self.now.line_height.value.as_deref(), Some("12"));
        assert!(self.now.cli_path_label.bounds.top < self.now.cli_path_description.bounds.top);
        assert!(self.now.cli_path_description.bounds.top < self.now.cli_path.bounds.top);
        assert!(self.now.cli_path.bounds.right > self.now.cli_path.bounds.left);
        assert!(self.now.cli_path.bounds.bottom > self.now.cli_path.bounds.top);
        assert!(self.now.cli_path.bounds.width >= 300.0);
        assert!(self.now.cli_path.bounds.height > 0.0);
        assert_eq!(
            self.now.cli_path.value.as_deref(),
            Some("/usr/local/bin/bash")
        );
    }

    pub(super) fn then_cli_path_reads(&self, expected: &str) {
        assert_eq!(self.now.cli_path.value.as_deref(), Some(expected));
    }

    pub(super) fn then_locked_cli_path_stays(&self, expected: &str) {
        assert_eq!(self.now.cli_path.enabled, Some(false));
        assert_eq!(self.now.cli_path.value.as_deref(), Some(expected));
    }

    pub(super) fn then_link_requested(&self, expected: &str) {
        assert_eq!(self.links, vec![expected]);
    }

    pub(super) fn then_search_update_keeps_settings_panel_open(&self) {
        assert_eq!(self.now.search_value, "update");
        assert_eq!(self.now.showing_status, "Showing: Software Update");
        assert_eq!(self.now.enable_notifications.checked, Some(true));
        assert_eq!(self.now.updates_auto_update.checked, Some(true));
        assert_eq!(self.now.status, "Settings");
    }
}
