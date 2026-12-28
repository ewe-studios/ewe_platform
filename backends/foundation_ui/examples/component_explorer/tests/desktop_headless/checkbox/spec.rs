//! Each example describes only an action and the result visible to the user.
use super::{
    domain::{Activation::*, Choice::*, Preview, Size::*, State, Window},
    steps::Steps,
};
pub(super) fn automatic_updates_explain_when_downloads_occur(s: &mut Steps) {
    s.given_the_preview_is_ready();
    s.when_i_open_checkbox();
    s.then_initial_values();
    s.then_help_is_readable();
}
pub(super) fn choose_extra_small(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Bare, Space);
    s.then_only_this_option_changed(Bare);
    s.when_i_open_size();
    s.then_only_this_size_is_marked(Medium);
    s.when_i_choose(Small);
    s.then_size_is(Small);
    s.then_only_this_option_changed(Bare);
    s.when_i_open_size();
    s.then_only_this_size_is_marked(Small);
    s.when_i_choose(Medium);
    s.then_size_is(Medium);
    s.then_only_this_option_changed(Bare);
    s.when_i_open_size();
    s.then_only_this_size_is_marked(Medium);
    s.when_i_choose(Large);
    s.then_size_is(Large);
    s.then_only_this_option_changed(Bare);
    s.when_i_open_size();
    s.then_only_this_size_is_marked(Large);
    s.when_i_choose(XSmall);
    s.then_size_is(XSmall);
    s.then_only_this_option_changed(Bare);
}
pub(super) fn choose_large(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Bare, Space);
    s.then_only_this_option_changed(Bare);
    s.when_i_open_size();
    s.then_only_this_size_is_marked(Medium);
    s.when_i_choose(Small);
    s.then_size_is(Small);
    s.then_only_this_option_changed(Bare);
    s.when_i_open_size();
    s.then_only_this_size_is_marked(Small);
    s.when_i_choose(Medium);
    s.then_size_is(Medium);
    s.then_only_this_option_changed(Bare);
    s.when_i_open_size();
    s.then_only_this_size_is_marked(Medium);
    s.when_i_choose(Large);
    s.then_size_is(Large);
    s.then_only_this_option_changed(Bare);
}
pub(super) fn choose_medium(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Bare, Space);
    s.then_only_this_option_changed(Bare);
    s.when_i_open_size();
    s.then_only_this_size_is_marked(Medium);
    s.when_i_choose(Small);
    s.then_size_is(Small);
    s.then_only_this_option_changed(Bare);
    s.when_i_open_size();
    s.then_only_this_size_is_marked(Small);
    s.when_i_choose(Medium);
    s.then_size_is(Medium);
    s.then_only_this_option_changed(Bare);
}
pub(super) fn choose_small(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Bare, Space);
    s.then_only_this_option_changed(Bare);
    s.when_i_open_size();
    s.then_only_this_size_is_marked(Medium);
    s.when_i_choose(Small);
    s.then_size_is(Small);
    s.then_only_this_option_changed(Bare);
}
pub(super) fn clear_all_project_files(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(All, Pointer);
    s.then_the_files_are([true, true, true], State::Checked);
    s.when_i_activate(All, Pointer);
    s.then_the_files_are([false, false, false], State::Clear);
}
pub(super) fn clear_cargo(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(All, Pointer);
    s.then_the_files_are([true, true, true], State::Checked);
    s.when_i_activate(Cargo, Pointer);
    s.then_the_files_are([true, false, true], State::Mixed);
}
pub(super) fn clear_readme(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Readme, Pointer);
    s.then_the_files_are([false, false, false], State::Clear);
}
pub(super) fn click_accept_terms(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Terms, Pointer);
    s.then_only_this_option_changed(Terms);
}
pub(super) fn click_automatic_updates(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Automatic, Pointer);
    s.then_only_this_option_changed(Automatic);
}
pub(super) fn click_disabled_checked(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Checked, Pointer);
    s.then_the_values_are_unchanged();
    s.then_the_option_is_reachable();
}
pub(super) fn click_disabled_clear(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Unchecked, Pointer);
    s.then_the_values_are_unchanged();
    s.then_the_option_is_reachable();
}
pub(super) fn click_last_line(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Notify, LastLine);
    s.then_only_this_option_changed(Notify);
    s.when_i_go_back();
    s.then_the_preview_shows(false, 1);
}
pub(super) fn click_locked_file(s: &mut Steps) {
    s.given_the_preview_is_ready();
    s.when_i_check_the_preview_list();
    s.then_the_preview_shows(false, 0);
    s.when_i_use_preview(Preview::Locked, false);
    s.then_the_preview_shows(false, 0);
    s.then_the_option_is_reachable();
}
pub(super) fn click_notify_new_device(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Notify, Pointer);
    s.then_only_this_option_changed(Notify);
}
pub(super) fn click_product_updates(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Updates, Pointer);
    s.then_only_this_option_changed(Updates);
}
pub(super) fn click_remember_device(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Remember, Pointer);
    s.then_only_this_option_changed(Remember);
}
pub(super) fn click_supporting_text(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Automatic, Help);
    s.then_only_this_option_changed(Automatic);
    s.then_help_is_readable();
    s.when_i_go_back();
    s.then_the_preview_shows(false, 1);
}
pub(super) fn click_unlabelled(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Bare, Pointer);
    s.then_only_this_option_changed(Bare);
}
pub(super) fn clicking_the_link_leaves_terms_unaccepted(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_follow_the_link(false);
    s.then_terms_are_unchanged(false);
    s.when_i_go_back();
    s.then_the_preview_shows(false, 0);
}
pub(super) fn enter_on_disabled_checked(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Checked, Enter);
    s.then_the_values_are_unchanged();
    s.then_enter_is_refused();
}
pub(super) fn enter_on_disabled_clear(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Unchecked, Enter);
    s.then_the_values_are_unchanged();
    s.then_enter_is_refused();
}
pub(super) fn enter_on_locked_file(s: &mut Steps) {
    s.given_the_preview_is_ready();
    s.when_i_check_the_preview_list();
    s.then_the_preview_shows(false, 0);
    s.when_i_use_preview(Preview::Locked, true);
    s.then_the_preview_shows(false, 0);
    s.then_enter_is_refused();
}
pub(super) fn entering_the_link_keeps_terms_accepted(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_follow_the_link(false);
    s.then_terms_are_unchanged(false);
    s.when_i_activate(Terms, Pointer);
    s.then_only_this_option_changed(Terms);
    s.when_i_follow_the_link(true);
    s.then_terms_are_unchanged(true);
    s.when_i_go_back();
    s.then_the_preview_shows(false, 1);
}
pub(super) fn exact_initial_selection(s: &mut Steps) {
    s.given_the_preview_is_ready();
    s.when_i_open_checkbox();
    s.then_initial_values();
    s.then_the_values_are_unchanged();
}
pub(super) fn initial_indicator_paint(s: &mut Steps) {
    s.given_the_preview_is_ready();
    s.when_i_open_checkbox();
    s.then_initial_values();
    s.then_the_values_are_unchanged();
    s.when_i_inspect_the_marks();
    s.then_icons_match(Medium, false);
    s.when_i_switch_theme();
    s.then_the_values_are_unchanged();
    s.when_i_inspect_the_marks();
    s.then_icons_match(Medium, true);
}
pub(super) fn large_indicators(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_open_size();
    s.then_only_this_size_is_marked(Medium);
    s.when_i_choose(Large);
    s.then_size_is(Large);
    s.then_the_values_are_unchanged();
    s.when_i_inspect_the_marks();
    s.then_icons_match(Large, false);
    s.when_i_switch_theme();
    s.then_the_values_are_unchanged();
    s.when_i_inspect_the_marks();
    s.then_icons_match(Large, true);
}
pub(super) fn medium_indicators(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_open_size();
    s.then_only_this_size_is_marked(Medium);
    s.when_i_choose(Medium);
    s.then_size_is(Medium);
    s.then_the_values_are_unchanged();
    s.when_i_inspect_the_marks();
    s.then_icons_match(Medium, false);
    s.when_i_switch_theme();
    s.then_the_values_are_unchanged();
    s.when_i_inspect_the_marks();
    s.then_icons_match(Medium, true);
}
pub(super) fn narrow_window_accept_terms(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_resize(Window::Narrow);
    s.when_i_activate(Terms, Pointer);
    s.then_only_this_option_changed(Terms);
    s.then_the_option_is_reachable();
}
pub(super) fn narrow_window_automatic_updates(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_resize(Window::Narrow);
    s.when_i_activate(Automatic, Pointer);
    s.then_only_this_option_changed(Automatic);
    s.then_the_option_is_reachable();
}
pub(super) fn narrow_window_notify_new_device(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_resize(Window::Narrow);
    s.when_i_activate(Notify, Pointer);
    s.then_only_this_option_changed(Notify);
    s.then_the_option_is_reachable();
}
pub(super) fn narrow_window_product_updates(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_resize(Window::Narrow);
    s.when_i_activate(Updates, Pointer);
    s.then_only_this_option_changed(Updates);
    s.then_the_option_is_reachable();
}
pub(super) fn narrow_window_remember_device(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_resize(Window::Narrow);
    s.when_i_activate(Remember, Pointer);
    s.then_only_this_option_changed(Remember);
    s.then_the_option_is_reachable();
}
pub(super) fn narrow_window_unlabelled(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_resize(Window::Narrow);
    s.when_i_activate(Bare, Pointer);
    s.then_only_this_option_changed(Bare);
    s.then_the_option_is_reachable();
}
pub(super) fn notes_selection_makes_all_files_mixed_in_detail(s: &mut Steps) {
    s.given_the_preview_is_ready();
    s.when_i_check_the_preview_list();
    s.then_the_preview_shows(false, 0);
    s.when_i_use_preview(Preview::Notes, false);
    s.then_the_preview_shows(true, 1);
    s.when_i_open_checkbox();
    s.then_initial_values();
}
pub(super) fn reset_restores_initial_file_selections(s: &mut Steps) {
    s.given_the_preview_is_ready();
    s.when_i_check_the_preview_list();
    s.then_the_preview_shows(false, 0);
    s.when_i_use_preview(Preview::Notes, false);
    s.then_the_preview_shows(true, 1);
    s.when_i_use_preview(Preview::Reset, false);
    s.then_the_preview_shows(false, 0);
    s.when_i_open_checkbox();
    s.then_initial_values();
}
pub(super) fn reset_restores_medium_and_clears_the_checkbox(s: &mut Steps) {
    s.given_the_preview_is_ready();
    s.when_i_open_checkbox();
    s.then_initial_values();
    s.when_i_activate(Bare, Pointer);
    s.then_only_this_option_changed(Bare);
    s.when_i_open_size();
    s.then_only_this_size_is_marked(Medium);
    s.when_i_choose(XSmall);
    s.then_size_is(XSmall);
    s.when_i_go_back();
    s.then_the_preview_shows(false, 1);
    s.when_i_use_preview(Preview::Reset, false);
    s.then_the_preview_shows(false, 0);
    s.when_i_open_checkbox();
    s.then_initial_values();
}
pub(super) fn returning_keeps_the_gallery_selection(s: &mut Steps) {
    s.given_the_preview_is_ready();
    s.when_i_check_the_preview_list();
    s.then_the_preview_shows(false, 0);
    s.when_i_use_preview(Preview::Notes, false);
    s.then_the_preview_shows(true, 1);
    s.when_i_open_checkbox();
    s.then_initial_values();
    s.when_i_go_back();
    s.then_the_preview_shows(true, 1);
}
pub(super) fn rows_indent_and_wrapping(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_inspect_layout();
    s.then_layout_matches(false);
    s.when_i_switch_theme();
    s.when_i_inspect_layout();
    s.then_layout_matches(true);
}
pub(super) fn section_order_and_copy(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_inspect_layout();
    s.then_the_copy_matches();
}
pub(super) fn select_all_project_files(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(All, Pointer);
    s.then_the_files_are([true, true, true], State::Checked);
}
pub(super) fn select_cargo(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Cargo, Pointer);
    s.then_the_files_are([true, true, false], State::Mixed);
}
pub(super) fn select_main(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Cargo, Pointer);
    s.then_the_files_are([true, true, false], State::Mixed);
    s.when_i_activate(Main, Pointer);
    s.then_the_files_are([true, true, true], State::Checked);
}
pub(super) fn select_readme(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Readme, Pointer);
    s.then_the_files_are([false, false, false], State::Clear);
    s.when_i_activate(Readme, Pointer);
    s.then_the_files_are([true, false, false], State::Mixed);
}
pub(super) fn small_indicators(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_open_size();
    s.then_only_this_size_is_marked(Medium);
    s.when_i_choose(Small);
    s.then_size_is(Small);
    s.then_the_values_are_unchanged();
    s.when_i_inspect_the_marks();
    s.then_icons_match(Small, false);
    s.when_i_switch_theme();
    s.then_the_values_are_unchanged();
    s.when_i_inspect_the_marks();
    s.then_icons_match(Small, true);
}
pub(super) fn space_on_accept_terms(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Updates, Pointer);
    s.then_only_this_option_changed(Updates);
    s.then_the_option_is_focused(Updates);
    s.when_i_activate(Updates, Space);
    s.then_the_values_are_unchanged();
    s.when_i_activate(Remember, Pointer);
    s.then_only_this_option_changed(Remember);
    s.then_the_option_is_focused(Remember);
    s.when_i_activate(Remember, Space);
    s.then_the_values_are_unchanged();
    s.when_i_activate(Bare, Pointer);
    s.then_only_this_option_changed(Bare);
    s.then_the_option_is_focused(Bare);
    s.when_i_activate(Bare, Space);
    s.then_the_values_are_unchanged();
    s.when_i_activate(Automatic, Pointer);
    s.then_only_this_option_changed(Automatic);
    s.then_the_option_is_focused(Automatic);
    s.when_i_activate(Automatic, Space);
    s.then_the_values_are_unchanged();
    s.when_i_activate(Notify, Pointer);
    s.then_only_this_option_changed(Notify);
    s.then_the_option_is_focused(Notify);
    s.when_i_activate(Notify, Space);
    s.then_the_values_are_unchanged();
    s.when_i_activate(Terms, Pointer);
    s.then_only_this_option_changed(Terms);
    s.then_the_option_is_focused(Terms);
    s.when_i_activate(Terms, Space);
    s.then_the_values_are_unchanged();
}
pub(super) fn space_on_automatic_updates(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Updates, Pointer);
    s.then_only_this_option_changed(Updates);
    s.then_the_option_is_focused(Updates);
    s.when_i_activate(Updates, Space);
    s.then_the_values_are_unchanged();
    s.when_i_activate(Remember, Pointer);
    s.then_only_this_option_changed(Remember);
    s.then_the_option_is_focused(Remember);
    s.when_i_activate(Remember, Space);
    s.then_the_values_are_unchanged();
    s.when_i_activate(Bare, Pointer);
    s.then_only_this_option_changed(Bare);
    s.then_the_option_is_focused(Bare);
    s.when_i_activate(Bare, Space);
    s.then_the_values_are_unchanged();
    s.when_i_activate(Automatic, Pointer);
    s.then_only_this_option_changed(Automatic);
    s.then_the_option_is_focused(Automatic);
    s.when_i_activate(Automatic, Space);
    s.then_the_values_are_unchanged();
}
pub(super) fn space_on_notify_new_device(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Updates, Pointer);
    s.then_only_this_option_changed(Updates);
    s.then_the_option_is_focused(Updates);
    s.when_i_activate(Updates, Space);
    s.then_the_values_are_unchanged();
    s.when_i_activate(Remember, Pointer);
    s.then_only_this_option_changed(Remember);
    s.then_the_option_is_focused(Remember);
    s.when_i_activate(Remember, Space);
    s.then_the_values_are_unchanged();
    s.when_i_activate(Bare, Pointer);
    s.then_only_this_option_changed(Bare);
    s.then_the_option_is_focused(Bare);
    s.when_i_activate(Bare, Space);
    s.then_the_values_are_unchanged();
    s.when_i_activate(Automatic, Pointer);
    s.then_only_this_option_changed(Automatic);
    s.then_the_option_is_focused(Automatic);
    s.when_i_activate(Automatic, Space);
    s.then_the_values_are_unchanged();
    s.when_i_activate(Notify, Pointer);
    s.then_only_this_option_changed(Notify);
    s.then_the_option_is_focused(Notify);
    s.when_i_activate(Notify, Space);
    s.then_the_values_are_unchanged();
}
pub(super) fn space_on_product_updates(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Updates, Pointer);
    s.then_only_this_option_changed(Updates);
    s.then_the_option_is_focused(Updates);
    s.when_i_activate(Updates, Space);
    s.then_the_values_are_unchanged();
}
pub(super) fn space_on_remember_device(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Updates, Pointer);
    s.then_only_this_option_changed(Updates);
    s.then_the_option_is_focused(Updates);
    s.when_i_activate(Updates, Space);
    s.then_the_values_are_unchanged();
    s.when_i_activate(Remember, Pointer);
    s.then_only_this_option_changed(Remember);
    s.then_the_option_is_focused(Remember);
    s.when_i_activate(Remember, Space);
    s.then_the_values_are_unchanged();
}
pub(super) fn space_on_unlabelled(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Updates, Pointer);
    s.then_only_this_option_changed(Updates);
    s.then_the_option_is_focused(Updates);
    s.when_i_activate(Updates, Space);
    s.then_the_values_are_unchanged();
    s.when_i_activate(Remember, Pointer);
    s.then_only_this_option_changed(Remember);
    s.then_the_option_is_focused(Remember);
    s.when_i_activate(Remember, Space);
    s.then_the_values_are_unchanged();
    s.when_i_activate(Bare, Pointer);
    s.then_only_this_option_changed(Bare);
    s.then_the_option_is_focused(Bare);
    s.when_i_activate(Bare, Space);
    s.then_the_values_are_unchanged();
}
pub(super) fn space_selects_all(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(All, Space);
    s.then_the_files_are([true, true, true], State::Checked);
}
pub(super) fn space_selects_unlabelled(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Bare, Space);
    s.then_only_this_option_changed(Bare);
    s.when_i_go_back();
    s.then_the_preview_shows(false, 1);
}
pub(super) fn space_selects_updates(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Updates, Space);
    s.then_only_this_option_changed(Updates);
    s.when_i_go_back();
    s.then_the_preview_shows(false, 1);
}
pub(super) fn tab_from_main_to_automatic(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_tab_from_main();
    s.then_focus_skips_disabled();
    s.then_the_values_are_unchanged();
}
pub(super) fn terms_description_includes_the_link(s: &mut Steps) {
    s.given_the_preview_is_ready();
    s.when_i_open_checkbox();
    s.then_initial_values();
    s.then_terms_include_a_separate_link();
}
pub(super) fn wide_window_accept_terms(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_resize(Window::Wide);
    s.when_i_activate(Terms, Pointer);
    s.then_only_this_option_changed(Terms);
    s.then_the_option_is_reachable();
}
pub(super) fn wide_window_automatic_updates(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_resize(Window::Wide);
    s.when_i_activate(Automatic, Pointer);
    s.then_only_this_option_changed(Automatic);
    s.then_the_option_is_reachable();
}
pub(super) fn wide_window_notify_new_device(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_resize(Window::Wide);
    s.when_i_activate(Notify, Pointer);
    s.then_only_this_option_changed(Notify);
    s.then_the_option_is_reachable();
}
pub(super) fn wide_window_product_updates(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_resize(Window::Wide);
    s.when_i_activate(Updates, Pointer);
    s.then_only_this_option_changed(Updates);
    s.then_the_option_is_reachable();
}
pub(super) fn wide_window_remember_device(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_resize(Window::Wide);
    s.when_i_activate(Remember, Pointer);
    s.then_only_this_option_changed(Remember);
    s.then_the_option_is_reachable();
}
pub(super) fn wide_window_unlabelled(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_resize(Window::Wide);
    s.when_i_activate(Bare, Pointer);
    s.then_only_this_option_changed(Bare);
    s.then_the_option_is_reachable();
}
pub(super) fn xsmall_indicators(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_open_size();
    s.then_only_this_size_is_marked(Medium);
    s.when_i_choose(XSmall);
    s.then_size_is(XSmall);
    s.then_the_values_are_unchanged();
    s.when_i_inspect_the_marks();
    s.then_icons_match(XSmall, false);
    s.when_i_switch_theme();
    s.then_the_values_are_unchanged();
    s.when_i_inspect_the_marks();
    s.then_icons_match(XSmall, true);
}
pub(super) fn clicking_notes_selects_one_file(s: &mut Steps) {
    s.given_the_preview_is_ready();
    s.when_i_use_preview(Preview::Notes, false);
    s.then_the_preview_shows(true, 1);
    s.then_the_preview_count_is("Selected 1 of 2");
}
pub(super) fn clicking_all_files_from_a_mixed_selection_selects_two_files(s: &mut Steps) {
    s.given_the_preview_is_ready();
    s.when_i_use_preview(Preview::Notes, false);
    s.then_the_preview_shows(true, 1);
    s.then_the_preview_count_is("Selected 1 of 2");
    s.when_i_use_preview(Preview::Group, false);
    s.then_both_preview_files_are_selected();
}
pub(super) fn enter_on_reset_after_selecting_all_files_clears_both(s: &mut Steps) {
    s.given_the_preview_is_ready();
    s.when_i_use_preview(Preview::Notes, false);
    s.then_the_preview_shows(true, 1);
    s.then_the_preview_count_is("Selected 1 of 2");
    s.when_i_use_preview(Preview::Group, false);
    s.then_both_preview_files_are_selected();
    s.when_i_use_preview(Preview::Reset, true);
    s.then_the_preview_shows(false, 0);
    s.then_the_preview_count_is("Selected 0 of 2");
}
pub(super) fn changing_product_updates_from_checkbox_records_one_change(s: &mut Steps) {
    s.given_the_preview_is_ready();
    s.when_i_check_the_preview_list();
    s.when_i_open_checkbox();
    s.then_initial_values();
    s.when_i_activate(Cargo, Pointer);
    s.then_the_files_are([true, true, false], State::Mixed);
    s.when_i_change_the_related_preference();
    s.then_settings_records_one_change();
}
pub(super) fn returning_from_related_settings_keeps_the_partial_file_selection(s: &mut Steps) {
    s.given_the_preview_is_ready();
    s.when_i_check_the_preview_list();
    s.when_i_open_checkbox();
    s.then_initial_values();
    s.when_i_activate(Cargo, Pointer);
    s.then_the_files_are([true, true, false], State::Mixed);
    s.when_i_change_the_related_preference();
    s.then_settings_records_one_change();
    s.when_i_leave_settings();
    s.then_the_files_are([true, true, false], State::Mixed);
}
pub(super) fn back_from_checkbox_restores_search_and_focus_after_the_related_story(s: &mut Steps) {
    s.given_the_preview_is_ready();
    s.when_i_check_the_preview_list();
    s.when_i_open_checkbox();
    s.then_initial_values();
    s.when_i_activate(Cargo, Pointer);
    s.then_the_files_are([true, true, false], State::Mixed);
    s.when_i_change_the_related_preference();
    s.then_settings_records_one_change();
    s.when_i_leave_settings();
    s.then_the_files_are([true, true, false], State::Mixed);
    s.when_i_go_back();
    s.then_the_filter_and_focus_return();
}
pub(super) fn independent_options_fit_the_panel_at_both_window_sizes(s: &mut Steps) {
    s.given_checkbox_is_open();
    s.when_i_activate(Updates, Pointer);
    s.then_only_this_option_changed(Updates);
    s.when_i_activate(Updates, Space);
    s.then_the_values_are_unchanged();
    s.when_i_activate(Remember, Pointer);
    s.then_only_this_option_changed(Remember);
    s.when_i_activate(Remember, Space);
    s.then_the_values_are_unchanged();
    s.when_i_activate(Bare, Pointer);
    s.then_only_this_option_changed(Bare);
    s.when_i_activate(Bare, Space);
    s.then_the_values_are_unchanged();
    s.when_i_activate(Automatic, Pointer);
    s.then_only_this_option_changed(Automatic);
    s.when_i_activate(Automatic, Space);
    s.then_the_values_are_unchanged();
    s.when_i_activate(Notify, Pointer);
    s.then_only_this_option_changed(Notify);
    s.when_i_activate(Notify, Space);
    s.then_the_values_are_unchanged();
    s.when_i_activate(Terms, Pointer);
    s.then_only_this_option_changed(Terms);
    s.when_i_activate(Terms, Space);
    s.then_the_values_are_unchanged();
    s.when_i_resize(Window::Narrow);
    s.when_i_measure_the_options();
    s.then_each_option_fits();
    s.when_i_resize(Window::Wide);
    s.when_i_measure_the_options();
    s.then_each_option_fits();
}
pub(super) fn reset_restores_files_medium_and_zero_changes(s: &mut Steps) {
    s.given_the_preview_is_ready();
    s.when_i_open_checkbox();
    s.then_initial_values();
    s.when_i_activate(Bare, Pointer);
    s.then_only_this_option_changed(Bare);
    s.when_i_activate(Cargo, Pointer);
    s.then_bare_and_cargo_are_checked();
    s.when_i_open_size();
    s.then_only_this_size_is_marked(Medium);
    s.when_i_choose(XSmall);
    s.then_size_is(XSmall);
    s.then_bare_and_cargo_are_checked();
    s.when_i_go_back();
    s.then_the_preview_shows(false, 2);
    s.when_i_use_preview(Preview::Reset, false);
    s.then_the_preview_shows(false, 0);
    s.when_i_open_checkbox();
    s.then_initial_values();
    s.when_i_inspect_the_marks();
    s.then_icons_match(Medium, false);
}
pub(super) fn size_options_resize_the_indicator_and_reset_restores_its_dimensions(s: &mut Steps) {
    s.given_the_preview_is_ready();
    s.when_i_open_checkbox();
    s.then_initial_values();
    s.when_i_activate(Bare, Space);
    s.then_only_this_option_changed(Bare);
    s.when_i_open_size();
    s.then_only_this_size_is_marked(Medium);
    s.when_i_choose(Small);
    s.then_size_is(Small);
    s.then_only_this_option_changed(Bare);
    s.when_i_inspect_the_marks();
    s.then_bare_size_is(Small);
    s.when_i_open_size();
    s.then_only_this_size_is_marked(Small);
    s.when_i_choose(Medium);
    s.then_size_is(Medium);
    s.then_only_this_option_changed(Bare);
    s.when_i_inspect_the_marks();
    s.then_bare_size_is(Medium);
    s.when_i_open_size();
    s.then_only_this_size_is_marked(Medium);
    s.when_i_choose(Large);
    s.then_size_is(Large);
    s.then_only_this_option_changed(Bare);
    s.when_i_inspect_the_marks();
    s.then_bare_size_is(Large);
    s.when_i_open_size();
    s.then_only_this_size_is_marked(Large);
    s.when_i_choose(XSmall);
    s.then_size_is(XSmall);
    s.then_only_this_option_changed(Bare);
    s.when_i_inspect_the_marks();
    s.then_bare_size_is(XSmall);
    s.when_i_go_back();
    s.when_i_use_preview(Preview::Reset, false);
    s.then_the_preview_shows(false, 0);
    s.when_i_open_checkbox();
    s.then_initial_values();
    s.when_i_inspect_the_marks();
    s.then_icons_match(Medium, false);
}

pub(super) fn returning_from_related_settings_exposes_the_mixed_accessible_checkbox(s: &mut Steps) {
    s.given_the_preview_is_ready();
    s.when_i_check_the_preview_list();
    s.when_i_use_preview(Preview::Notes, false);
    s.then_the_preview_shows(true, 1);
    s.when_i_open_checkbox();
    s.then_initial_values();
    s.when_i_change_the_related_preference();
    s.then_settings_records_one_change();
    s.when_i_leave_settings();
    s.then_initial_values();
    s.when_i_go_back();
    s.then_the_filter_and_focus_return();
    s.then_the_preview_count_is("Selected 1 of 2");
    s.then_the_preview_shows(true, 1);
}
