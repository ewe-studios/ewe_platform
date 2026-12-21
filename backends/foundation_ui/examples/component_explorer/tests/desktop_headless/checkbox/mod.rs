//! Register the same examples on fresh Local and Server desktops.
mod domain;
mod driver;
mod spec;
mod steps;

macro_rules! register {
    ($mode:ident, $server:literal, $($case:ident),+) => {
        mod $mode {
            use super::{spec, steps::Steps};
            use foundation_core::valtron::valtron_test;
            $(
                #[valtron_test]
                async fn $case() {
                    spec::$case(&mut Steps::start($server).await);
                }
            )+
        }
    };
}

macro_rules! both {
    ($($case:ident),+ $(,)?) => {
        register!(desktop_local, false, $($case),+);
        register!(desktop_in_process_server, true, $($case),+);
    };
}

both!(
    automatic_updates_explain_when_downloads_occur,
    choose_extra_small,
    choose_large,
    choose_medium,
    choose_small,
    clear_all_project_files,
    clear_cargo,
    clear_readme,
    click_accept_terms,
    click_automatic_updates,
    click_disabled_checked,
    click_disabled_clear,
    click_last_line,
    click_locked_file,
    click_notify_new_device,
    click_product_updates,
    click_remember_device,
    click_supporting_text,
    click_unlabelled,
    clicking_the_link_leaves_terms_unaccepted,
    enter_on_disabled_checked,
    enter_on_disabled_clear,
    enter_on_locked_file,
    entering_the_link_keeps_terms_accepted,
    exact_initial_selection,
    initial_indicator_paint,
    large_indicators,
    medium_indicators,
    narrow_window_accept_terms,
    narrow_window_automatic_updates,
    narrow_window_notify_new_device,
    narrow_window_product_updates,
    narrow_window_remember_device,
    narrow_window_unlabelled,
    notes_selection_makes_all_files_mixed_in_detail,
    reset_restores_initial_file_selections,
    reset_restores_medium_and_clears_the_checkbox,
    returning_keeps_the_gallery_selection,
    rows_indent_and_wrapping,
    section_order_and_copy,
    select_all_project_files,
    select_cargo,
    select_main,
    select_readme,
    small_indicators,
    space_on_accept_terms,
    space_on_automatic_updates,
    space_on_notify_new_device,
    space_on_product_updates,
    space_on_remember_device,
    space_on_unlabelled,
    space_selects_all,
    space_selects_unlabelled,
    space_selects_updates,
    tab_from_main_to_automatic,
    terms_description_includes_the_link,
    wide_window_accept_terms,
    wide_window_automatic_updates,
    wide_window_notify_new_device,
    wide_window_product_updates,
    wide_window_remember_device,
    wide_window_unlabelled,
    xsmall_indicators,
    clicking_notes_selects_one_file,
    clicking_all_files_from_a_mixed_selection_selects_two_files,
    enter_on_reset_after_selecting_all_files_clears_both,
    changing_product_updates_from_checkbox_records_one_change,
    returning_from_related_settings_exposes_the_mixed_accessible_checkbox,
    returning_from_related_settings_keeps_the_partial_file_selection,
    back_from_checkbox_restores_search_and_focus_after_the_related_story,
    independent_options_fit_the_panel_at_both_window_sizes,
    reset_restores_files_medium_and_zero_changes,
    size_options_resize_the_indicator_and_reset_restores_its_dimensions,
);
