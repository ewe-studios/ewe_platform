use super::{dsl::Steps, protocol::Driver};

pub(super) fn filtering_to_the_clipboard_preview_does_not_copy(s: &mut Steps<impl Driver>) {
    s.given_explorer_has_an_empty_clipboard();
    s.when_i_search();
    s.then_the_clipboard_is_untouched();
}

pub(super) fn opening_the_clipboard_example_does_not_copy(s: &mut Steps<impl Driver>) {
    s.given_explorer_has_an_empty_clipboard();
    s.when_i_search();
    s.when_i_open_clipboard();
    s.then_the_clipboard_is_untouched();
}

pub(super) fn open_clipboard(s: &mut Steps<impl Driver>) {
    s.given_explorer_has_an_empty_clipboard();
    s.when_i_search();
    s.when_i_open_clipboard();
    s.then_the_field_contains("https://github.com");
    s.then_the_icons_are("copy", "copy");
    s.then_the_clipboard_is_untouched();
    s.when_i_edit("Résumé 42");
    s.then_the_field_contains("Résumé 42");
    s.then_the_clipboard_is_untouched();
}

pub(super) fn choose_copy_value(s: &mut Steps<impl Driver>) {
    s.given_the_clipboard_contains_previous_text();
    s.when_i_search();
    s.when_i_open_clipboard();
    s.then_previous_text_remains();
    s.when_i_click_copy_value();
    s.then_the_confirmation_matches("masked :false", 1);
    s.then_the_field_contains("https://github.com");
}

pub(super) fn copy_with_input(s: &mut Steps<impl Driver>) {
    s.given_clipboard_is_open();
    s.when_i_click_the_suffix();
    s.then_the_confirmation_matches("https://github.com", 1);
    s.then_the_field_contains("https://github.com");
    s.then_the_icons_are("copy", "check");
}

pub(super) fn copy_the_edited_value(s: &mut Steps<impl Driver>) {
    s.given_clipboard_is_open();
    s.when_i_edit("Résumé 42");
    s.then_the_field_contains("Résumé 42");
    s.then_the_clipboard_is_untouched();
    s.when_i_click_the_suffix();
    s.then_the_confirmation_matches("Résumé 42", 1);
    s.then_the_field_contains("Résumé 42");
}

pub(super) fn compare_the_page_description(s: &mut Steps<impl Driver>) {
    s.given_clipboard_is_open();
    s.when_i_inspect_the_page();
    s.then_the_description_matches();
}

pub(super) fn compare_the_section_order(s: &mut Steps<impl Driver>) {
    s.given_clipboard_is_open();
    s.when_i_inspect_the_page();
    s.then_the_order_matches();
}

pub(super) fn compare_the_copy_actions(s: &mut Steps<impl Driver>) {
    s.given_explorer_has_an_empty_clipboard();
    s.when_i_search();
    s.when_i_open_clipboard();
    s.then_there_are_two_copy_actions();
}

pub(super) fn compare_the_resting_input_paint(s: &mut Steps<impl Driver>) {
    s.given_clipboard_is_open();
    s.when_i_inspect_the_field();
    s.then_the_field_matches();
}

pub(super) fn confirm_the_default_copy_once(s: &mut Steps<impl Driver>) {
    s.given_explorer_has_an_empty_clipboard();
    s.when_i_search();
    s.when_i_open_clipboard();
    s.then_the_clipboard_is_untouched();
    s.when_i_click_copy_value();
    s.then_the_confirmation_matches("masked :false", 1);
    s.when_i_click_copy_value();
    s.then_the_confirmation_matches("masked :false", 1);
}

pub(super) fn measure_the_clipboard_layout(s: &mut Steps<impl Driver>) {
    s.given_clipboard_is_open();
    s.when_i_inspect_the_page();
    s.then_the_layout_matches();
}

pub(super) fn compare_the_visible_headings_and_descriptions(s: &mut Steps<impl Driver>) {
    s.given_clipboard_is_open();
    s.when_i_inspect_the_page();
    s.then_the_sections_match();
}

pub(super) fn activate_copy_value_with_the_keyboard(s: &mut Steps<impl Driver>) {
    s.given_explorer_has_an_empty_clipboard();
    s.when_i_search();
    s.when_i_open_clipboard();
    s.then_the_icons_are("copy", "copy");
    s.when_i_record_the_positions();
    s.when_i_press_enter_on_copy_value();
    s.then_the_confirmation_matches("masked :false", 1);
    s.then_the_field_contains("https://github.com");
    s.then_the_icons_are("check", "copy");
    s.when_i_inspect_the_page();
    s.then_the_positions_are_unchanged();
    s.when_i_wait(1999);
    s.then_the_icons_are("check", "copy");
    s.when_i_wait(1);
    s.then_the_icons_are("copy", "copy");
    s.when_i_inspect_the_page();
    s.then_the_positions_are_unchanged();
}

pub(super) fn activate_the_copy_suffix(s: &mut Steps<impl Driver>) {
    s.given_clipboard_is_open();
    s.when_i_edit("Résumé 42");
    s.when_i_record_the_positions();
    s.when_i_click_the_suffix();
    s.then_the_confirmation_matches("Résumé 42", 1);
    s.then_the_field_contains("Résumé 42");
    s.then_the_icons_are("copy", "check");
    s.when_i_inspect_the_page();
    s.then_the_positions_are_unchanged();
}

pub(super) fn activate_copy_again_immediately(s: &mut Steps<impl Driver>) {
    s.given_clipboard_is_open();
    s.when_i_edit("Résumé 42");
    s.when_i_click_the_suffix();
    s.then_the_confirmation_matches("Résumé 42", 1);
    s.then_the_icons_are("copy", "check");
    s.when_i_edit("Revised");
    s.then_the_field_contains("Revised");
    s.when_i_click_the_suffix();
    s.then_the_confirmation_matches("Résumé 42", 1);
    s.then_the_field_contains("Revised");
    s.when_i_wait(1999);
    s.when_i_click_the_suffix();
    s.then_the_confirmation_matches("Résumé 42", 1);
    s.then_the_icons_are("copy", "check");
}

pub(super) fn copy_revised_after_the_check_disappears(s: &mut Steps<impl Driver>) {
    s.given_clipboard_is_open();
    s.when_i_edit("Résumé 42");
    s.when_i_click_the_suffix();
    s.then_the_confirmation_matches("Résumé 42", 1);
    s.then_the_icons_are("copy", "check");
    s.when_i_edit("Revised");
    s.when_i_wait(1999);
    s.then_the_icons_are("copy", "check");
    s.when_i_wait(1);
    s.then_the_icons_are("copy", "copy");
    s.when_i_click_the_suffix();
    s.then_the_confirmation_matches("Revised", 2);
    s.then_the_icons_are("copy", "check");
    s.then_the_field_contains("Revised");
}

pub(super) fn copy_the_empty_field(s: &mut Steps<impl Driver>) {
    s.given_clipboard_is_open();
    s.when_i_click_copy_value();
    s.then_the_confirmation_matches("masked :false", 1);
    s.when_i_edit("");
    s.then_the_field_contains("");
    s.then_the_confirmation_matches("masked :false", 1);
    s.when_i_click_the_suffix();
    s.then_the_confirmation_matches("", 2);
    s.then_the_icons_are("check", "check");
    s.when_i_wait(2000);
    s.then_the_icons_are("copy", "copy");
    s.when_i_click_copy_value();
    s.then_the_confirmation_matches("masked :false", 3);
}

pub(super) fn copy_the_padded_text(s: &mut Steps<impl Driver>) {
    s.given_clipboard_is_open();
    s.when_i_edit("  Résumé 42  ");
    s.when_i_press_enter_on_the_suffix();
    s.then_the_confirmation_matches("  Résumé 42  ", 1);
    s.then_the_field_contains("  Résumé 42  ");
}

pub(super) fn copy_the_latest_draft(s: &mut Steps<impl Driver>) {
    s.given_clipboard_is_open();
    s.when_i_edit("first");
    s.when_i_edit("second");
    s.when_i_click_the_suffix();
    s.then_the_confirmation_matches("second", 1);
    s.then_the_field_contains("second");
}

pub(super) fn the_second_action_has_its_own_deadline(s: &mut Steps<impl Driver>) {
    s.given_clipboard_is_open();
    s.when_i_click_copy_value();
    s.then_the_confirmation_matches("masked :false", 1);
    s.when_i_wait(1000);
    s.when_i_click_the_suffix();
    s.then_the_confirmation_matches("https://github.com", 2);
    s.then_the_icons_are("check", "check");
    s.when_i_wait(1000);
    s.then_the_icons_are("copy", "check");
    s.when_i_wait(1000);
    s.then_the_icons_are("copy", "copy");
}

pub(super) fn the_suffix_stays_visible_in_a_narrow_window(s: &mut Steps<impl Driver>) {
    s.given_clipboard_is_open();
    s.when_i_narrow_the_window();
    s.then_the_suffix_fits();
    s.when_i_click_the_suffix();
    s.then_the_confirmation_matches("https://github.com", 1);
}

pub(super) fn editing_the_copy_field_does_not_copy(s: &mut Steps<impl Driver>) {
    s.given_explorer_has_an_empty_clipboard();
    s.when_i_search();
    s.when_i_append_sample();
    s.then_the_preview_contains("Project brief.pdfsample");
    s.then_the_clipboard_is_untouched();
}

pub(super) fn pressing_enter_on_copy_writes_and_confirms_the_edited_text(
    s: &mut Steps<impl Driver>,
) {
    s.given_explorer_has_an_empty_clipboard();
    s.when_i_search();
    s.when_i_append_sample();
    s.then_the_preview_contains("Project brief.pdfsample");
    s.then_the_clipboard_is_untouched();
    s.when_i_copy_the_preview();
    s.then_the_preview_copied("Project brief.pdfsample");
}

pub(super) fn copying_the_brief_reports_the_copied_file_name(s: &mut Steps<impl Driver>) {
    s.given_explorer_has_an_empty_clipboard();
    s.when_i_search();
    s.when_i_copy_the_preview();
    s.then_the_preview_copied("Project brief.pdf");
}

pub(super) fn resetting_clipboard_feedback_reports_ready_to_copy(s: &mut Steps<impl Driver>) {
    s.given_explorer_has_an_empty_clipboard();
    s.when_i_search();
    s.when_i_copy_the_preview();
    s.then_the_preview_copied("Project brief.pdf");
    s.when_i_reset_the_preview();
    s.then_reset_leaves_the_clipboard_alone();
}

use super::{dsl::RejectedSteps, protocol::Rejection};
pub(super) fn rejected_command(s: &mut RejectedSteps<impl Rejection>) {
    s.given_an_unavailable_action();
    s.when_i_try_to_copy();
    s.then_the_error_leaves_the_clipboard_empty();
}

pub(super) fn the_notification_closes_without_copying_again(s: &mut Steps<impl Driver>) {
    s.given_clipboard_is_open();
    s.when_i_click_copy_value();
    s.then_the_confirmation_matches("masked :false", 1);
    s.when_i_wait(2000);
    s.then_the_icons_are("copy", "copy");
    s.then_the_confirmation_matches("masked :false", 1);
    s.when_i_wait(2999);
    s.then_the_confirmation_matches("masked :false", 1);
    s.when_i_wait(1);
    s.then_the_notification_is_gone();
}
