//! Declare all 29 Story 26 (`Settings`) scenarios and the Kit reference search scenario.

use super::protocol::SettingsDriver;
use super::steps::Steps;

pub(super) fn open_settings<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_component_gallery_open();
    steps.when_open_settings();
    steps.then_initial_layout_and_navigation_match_kit();
}

pub(super) fn read_appearance<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_settings_open();
    steps.when_read_appearance_options();
    steps.then_appearance_options_and_defaults_match();
}

pub(super) fn choose_open_general_font<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_updates_open();
    steps.when_click("settings-open-general-font");
    steps.then_font_group_and_footer_visible();
}

pub(super) fn choose_reveal_line_height<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_updates_open();
    steps.when_click("settings-reveal-line-height");
    steps.then_line_height_revealed_and_focus_preserved();
}

pub(super) fn choose_reveal_auto_update<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_settings_open();
    steps.when_click("settings-reveal-auto-update");
    steps.then_auto_update_revealed_and_focus_preserved();
}

pub(super) fn search_for_update<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_settings_open();
    steps.when_search("update");
    steps.then_only_updates_matches_with_switches_on();
}

pub(super) fn clear_the_search<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_update_search_visible();
    steps.when_clear_search();
    steps.then_full_navigation_returns_and_density_preserved();
}

pub(super) fn choose_courier_new<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_settings_open();
    steps.when_choose_courier_new();
    steps.then_courier_new_selected_without_changing_app_font();
}

pub(super) fn try_to_increase_font_size<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_font_size_at_max();
    steps.when_try_click("settings-font-size-increase");
    steps.then_font_size_stays_72_and_line_height_unchanged();
}

pub(super) fn try_to_decrease_line_height<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_line_height_at_min();
    steps.when_try_click("settings-line-height-decrease");
    steps.then_line_height_stays_8_and_font_size_unchanged();
}

pub(super) fn choose_outline<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_group_variant_is_normal();
    steps.when_choose_variant("outline");
    steps.then_outline_restored_with_values_intact();
}

pub(super) fn choose_compact<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_settings_open();
    steps.when_click("settings-density-compact");
    steps.then_compact_selected_with_reset_offered();
}

pub(super) fn reset_changed_setting_on_general<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_density_is_compact();
    steps.when_click("settings-reset-all");
    steps.then_comfortable_restored();
}

pub(super) fn enable_disable_settings<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_settings_open();
    steps.when_enable_disable_settings();
    steps.then_font_inputs_disabled_and_foo_available();
}

pub(super) fn release_disable_settings<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_disable_settings_on();
    steps.when_release_disable_settings_and_increase_font();
    steps.then_foo_off_and_font_size_accepts_increase();
}

pub(super) fn toggle_auto_update<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_updates_open();
    steps.when_toggle_auto_update_and_reset();
    steps.then_auto_update_toggles_and_reset_restores_both();
}

pub(super) fn read_links<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_about_open();
    steps.when_read_page();
    steps.then_about_links_and_hero_match_kit();
}

pub(super) fn compare_visible_headings_and_descriptions<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_settings_open();
    steps.when_read_page();
    steps.then_page_description_matches_kit();
}

pub(super) fn inspect_foo<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_disable_settings_on();
    steps.when_read_page();
    steps.then_foo_reflects_lock_state();
}

pub(super) fn search_for_bar<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_settings_open();
    steps.when_search("Bar");
    steps.then_only_foo_visible_with_lock_off();
}

pub(super) fn choose_fill<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_settings_open();
    steps.when_choose_variant("fill");
    steps.then_fill_replaces_outline_without_changing_font();
}

pub(super) fn choose_normal<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_group_variant_is_fill();
    steps.when_choose_variant("normal");
    steps.then_normal_restores_plain_layout();
}

pub(super) fn read_font_and_other_before_editing<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_settings_open();
    steps.when_read_page();
    steps.then_font_and_other_defaults_match();
}

pub(super) fn edit_the_command_path<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_settings_open();
    steps.when_edit_cli_path("/bin/sh");
    steps.then_cli_path_reads("/bin/sh");
}

pub(super) fn lock_the_command_path<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_cli_path_is_bin_sh_and_locked();
    steps.when_try_type_cli_path("x");
    steps.then_locked_cli_path_stays("/bin/sh");
}

pub(super) fn reset_the_command_path<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_cli_path_is_bin_sh();
    steps.when_click("settings-reset-all");
    steps.then_cli_path_reads("/usr/local/bin/bash");
}

pub(super) fn open_repository<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_about_open();
    steps.when_open_link("settings-about-repository");
    steps.then_link_requested("https://github.com/longbridge/gpui-kit");
}

pub(super) fn open_rust_docs<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_about_open();
    steps.when_open_link("settings-about-rust-docs");
    steps.then_link_requested("https://docs.rs/gpui-component");
}

pub(super) fn open_website<D: SettingsDriver>(mut steps: Steps<D>) {
    steps.given_about_open();
    steps.when_open_link("settings-about-website");
    steps.then_link_requested("https://gpui-kit.com/");
}

pub(super) fn search_settings_without_changing_gallery_page<D: SettingsDriver>(
    mut steps: Steps<D>,
) {
    steps.given_settings_open();
    steps.when_click("settings-search-update");
    steps.then_search_update_keeps_settings_panel_open();
}
