//! Read the story in the order of the visible actions.
use super::{dsl::Steps, protocol::Picker};
pub(super) fn open_color_picker(s: &mut Steps<impl Picker>) {
    s.given_components();
    s.when_open_the_picker();
    s.then_initial_page();
    s.when_searching_for_pickers();
    s.then_both_picker_titles_match();
    s.when_selecting_the_color_picker_row();
    s.then_the_sidebar_and_body_agree();
}
pub(super) fn choose_theme_swatch(s: &mut Steps<impl Picker>) {
    s.given_components();
    s.when_open_the_picker();
    s.then_popup_closed();
    s.then_accent_unchanged();
    s.when_open_accent();
    s.then_indigo_picker_opens();
    s.when_preview_red();
    s.then_temporary_red();
    s.when_choose_red();
    s.then_only_accent_changes();
}
pub(super) fn click_field_text(s: &mut Steps<impl Picker>) {
    s.given_components();
    s.when_open_the_picker();
    s.then_popup_closed();
    s.then_accent_unchanged();
    s.when_click_the_first_text();
    s.then_indigo_picker_opens();
}
pub(super) fn reopen_from_caret(s: &mut Steps<impl Picker>) {
    s.given_components();
    s.when_open_the_picker();
    s.then_popup_closed();
    s.then_accent_unchanged();
    s.when_click_the_first_text();
    s.then_indigo_picker_opens();
    s.when_cancel();
    s.then_selection_unchanged();
    s.when_click_the_caret();
    s.then_indigo_picker_opens();
}
pub(super) fn choose_form_swatch(s: &mut Steps<impl Picker>) {
    s.given_components();
    s.when_open_the_picker();
    s.then_popup_closed();
    s.then_accent_unchanged();
    s.when_click_the_first_text();
    s.then_indigo_picker_opens();
    s.when_choose_green();
    s.then_only_first_changes();
}
pub(super) fn resize_controls(s: &mut Steps<impl Picker>) {
    s.given_components();
    s.when_open_the_picker();
    s.then_selection_unchanged();
    s.when_click_the_placeholder();
    s.then_empty_popup();
    s.when_preview_red();
    s.then_temporary_red();
    s.when_edit_to_red();
    s.then_red_draft();
    s.when_confirm();
    s.then_only_second_red();
    s.when_click_the_first_text();
    s.then_first_popup();
    s.when_choose_green();
    s.then_three_initial_colors();
    s.when_choose_large();
    s.then_large_with_all_colors();
    s.when_choose_small();
    s.then_small_with_all_colors();
    s.when_choose_extra_small();
    s.then_extra_small_with_all_colors();
    s.when_choose_medium();
    s.then_medium_with_all_colors();
}
pub(super) fn read_page_description(s: &mut Steps<impl Picker>) {
    s.given_components();
    s.when_open_the_picker();
    s.then_popup_closed();
    s.when_read_the_description();
    s.then_page_description();
}
pub(super) fn read_headings(s: &mut Steps<impl Picker>) {
    s.given_components();
    s.when_open_the_picker();
    s.then_popup_closed();
    s.when_read_the_headings();
    s.then_heading_copy();
}
pub(super) fn check_reading_order(s: &mut Steps<impl Picker>) {
    s.given_components();
    s.when_open_the_picker();
    s.then_popup_closed();
    s.when_read_the_page();
    s.then_page_order();
}
pub(super) fn measure_section_frames(s: &mut Steps<impl Picker>) {
    s.given_components();
    s.when_open_the_picker();
    s.then_popup_closed();
    s.when_compare_sections();
    s.then_aligned_sections();
}
pub(super) fn inspect_blank_field(s: &mut Steps<impl Picker>) {
    s.given_components();
    s.when_open_the_picker();
    s.then_popup_closed();
    s.then_accent_unchanged();
    s.when_compare_fields();
    s.then_blank_field_layout();
}
pub(super) fn open_blank_field(s: &mut Steps<impl Picker>) {
    s.given_components();
    s.when_open_the_picker();
    s.then_popup_closed();
    s.then_accent_unchanged();
    s.when_click_the_placeholder();
    s.then_blank_palette();
}
pub(super) fn switch_blank_to_hsla(s: &mut Steps<impl Picker>) {
    s.given_components();
    s.when_open_the_picker();
    s.then_popup_closed();
    s.then_accent_unchanged();
    s.when_click_the_placeholder();
    s.then_empty_popup();
    s.when_choose_channels();
    s.then_channel_labels();
}
pub(super) fn hover_red(s: &mut Steps<impl Picker>) {
    s.given_components();
    s.when_open_the_picker();
    s.then_popup_closed();
    s.then_accent_unchanged();
    s.when_open_accent();
    s.then_indigo_picker_opens();
    s.when_preview_red();
    s.then_temporary_red();
    s.when_leave_red();
    s.then_accent_unchanged();
}
pub(super) fn dismiss_red(s: &mut Steps<impl Picker>) {
    s.given_components();
    s.when_open_the_picker();
    s.then_popup_closed();
    s.then_accent_unchanged();
    s.when_open_accent();
    s.then_indigo_picker_opens();
    s.when_preview_red();
    s.then_temporary_red();
    s.when_cancel();
    s.then_selection_unchanged();
}
pub(super) fn commit_hex(s: &mut Steps<impl Picker>) {
    s.given_components();
    s.when_open_the_picker();
    s.then_popup_closed();
    s.then_accent_unchanged();
    s.when_click_the_placeholder();
    s.then_empty_popup();
    s.when_preview_red();
    s.then_temporary_red();
    s.when_edit_to_red();
    s.then_red_draft();
    s.when_confirm();
    s.then_only_second_red();
}
pub(super) fn reject_invalid_hex(s: &mut Steps<impl Picker>) {
    s.given_components();
    s.when_open_the_picker();
    s.then_selection_unchanged();
    s.when_click_the_placeholder();
    s.then_empty_popup();
    s.when_preview_red();
    s.then_temporary_red();
    s.when_edit_to_red();
    s.then_red_draft();
    s.when_confirm();
    s.then_only_second_red();
    s.when_click_the_placeholder();
    s.then_committed_draft();
    s.when_edit_invalid();
    s.then_invalid_or_filtered();
    s.when_confirm();
    s.then_committed_red_unchanged();
}
pub(super) fn choose_empty_field_swatch(s: &mut Steps<impl Picker>) {
    s.given_components();
    s.when_open_the_picker();
    s.then_popup_closed();
    s.then_accent_unchanged();
    s.when_click_the_placeholder();
    s.then_empty_popup();
    s.when_choose_featured_red();
    s.then_only_second_featured_red();
    s.when_reopen_the_second_field();
    s.then_red_is_saved();
    s.when_preview_blue();
    s.then_blue_is_temporary();
    s.when_choose_channels();
    s.then_blue_channels();
    s.when_cancel();
    s.then_only_second_featured_red();
}
pub(super) fn hovering_red_keeps_the_original_accent_color(s: &mut Steps<impl Picker>) {
    s.given_components();
    s.when_open_the_picker();
    s.then_accent_unchanged();
    s.when_open_accent();
    s.then_indigo_picker_opens();
    s.when_preview_red();
    s.then_temporary_red();

    s.when_cancel();
    s.then_cancelling_restores_the_accent();
}
pub(super) fn clicking_red_after_hover_commits_the_red_accent_color(s: &mut Steps<impl Picker>) {
    s.given_components();
    s.when_open_the_picker();
    s.then_accent_unchanged();
    s.when_open_accent();
    s.then_indigo_picker_opens();
    s.when_preview_red();
    s.then_temporary_red();

    s.when_choose_red();
    s.then_only_accent_changes();
    s.when_open_accent();
    s.then_reopening_shows_the_saved_accent();
}
