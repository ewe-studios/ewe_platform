//! Keep geometry, navigation and keyboard checks independent.
use super::steps::Steps;
pub(super) fn pane(s: &mut Steps) {
    s.given_combobox_is_open();
    s.then_the_sidebar_touches_the_main_pane();
}
pub(super) fn divider(s: &mut Steps) {
    s.given_combobox_is_open();
    s.then_the_rule_is_painted_inside_the_rail();
    s.when_i_switch_to_the_dark_theme();
    s.then_the_rule_uses_the_dark_border();
}
pub(super) fn gutters(s: &mut Steps) {
    s.given_combobox_is_open();
    s.then_the_frame_has_equal_gutters();
}
pub(super) fn heading_inset(s: &mut Steps) {
    s.given_combobox_is_open();
    s.then_the_heading_aligns_with_the_frame();
}
pub(super) fn fixed_header(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_scroll_one_page();
    s.then_the_heading_stays_above_the_lower_examples();
}
pub(super) fn collapse(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_use_the_smallest_wide_window();
    s.then_the_sidebar_is_visible();
    s.when_i_focus_the_search();
    s.then_search_accepts_focus();
    s.when_i_collapse_the_sidebar();
    s.then_the_sidebar_disappears();
    s.then_back_has_focus();
}
pub(super) fn hidden_search(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_focus_the_search();
    s.then_search_accepts_focus();
    s.when_i_collapse_the_sidebar();
    s.when_i_try_to_focus_the_search();
    s.then_focus_is_refused();
    s.then_back_has_focus();
}
pub(super) fn hidden_row(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_focus_the_search();
    s.then_search_accepts_focus();
    s.when_i_collapse_the_sidebar();
    s.when_i_try_to_focus_the_selected_row();
    s.then_focus_is_refused();
    s.then_back_has_focus();
}
pub(super) fn restore_query(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_filter_the_sidebar();
    s.then_the_filtered_choice_is_selected();
    s.when_i_collapse_the_sidebar();
    s.then_the_sidebar_disappears();
    s.when_i_use_the_smallest_wide_window();
    s.then_the_filtered_choice_is_selected();
}
pub(super) fn compact(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_use_a_short_window();
    s.then_the_sidebar_disappears();
    s.then_the_frame_has_equal_gutters();
    s.when_i_use_a_narrow_window();
    s.then_the_sidebar_disappears();
    s.then_the_frame_has_equal_gutters();
}
pub(super) fn back(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_focus_the_search();
    s.then_search_accepts_focus();
    s.when_i_use_a_narrow_window();
    s.then_back_has_focus();
    s.when_i_scroll_one_page();
    s.when_i_press_enter();
    s.then_the_filtered_catalog_regains_focus();
}
pub(super) fn keyboard_focus(s: &mut Steps) {
    s.given_combobox_is_open();
    s.when_i_filter_the_sidebar();
    s.then_the_filtered_choice_is_selected();
    s.when_i_focus_the_search();
    s.then_search_accepts_focus();
    s.when_i_tab_to_the_choice();
    s.then_the_choice_has_visible_focus();
    s.when_i_switch_to_the_dark_theme();
    s.then_the_rule_uses_the_dark_border();
    s.when_i_focus_the_search();
    s.then_search_accepts_focus();
    s.when_i_tab_to_the_choice();
    s.then_the_choice_has_visible_focus();
}
