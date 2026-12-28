//! Each scenario uses named actions and observations only.
use super::{
    dsl::Steps,
    protocol::{Panel, Size},
};
impl<P: Panel> Steps<P> {
    pub(super) fn open_summary(&mut self) {
        self.given_i_find_the_component();
        self.when_i_open_the_card();
        self.then_the_summary_is_horizontal_and_bordered();
    }
    pub(super) fn enable_vertical(&mut self) {
        self.given_i_find_the_component();
        self.when_i_open_the_card();
        self.then_the_summary_is_horizontal_and_bordered();
        self.when_i_toggle_vertical();
        self.then_all_pairs_are_stacked(true);
        self.when_i_read_the_options();
        self.then_i_see_the_options(true, true);
    }
    pub(super) fn enable_bordered(&mut self) {
        self.given_i_open_the_summary();
        self.when_i_toggle_bordered();
        self.then_horizontal_pairs_have_no_borders();
        self.when_i_toggle_bordered();
        self.then_the_summary_is_horizontal_and_bordered();
        self.when_i_read_the_options();
        self.then_i_see_the_options(false, true);
    }
    pub(super) fn disable_vertical(&mut self) {
        self.given_i_stack_the_pairs();
        self.when_i_toggle_vertical();
        self.then_the_summary_is_horizontal_and_bordered();
        self.when_i_read_the_options();
        self.then_i_see_the_options(false, true);
    }
    pub(super) fn page_copy(&mut self) {
        self.given_i_find_the_component();
        self.when_i_open_the_card();
        self.then_i_see_the_heading_and_description();
        self.then_the_summary_is_horizontal_and_bordered();
    }
    pub(super) fn initial_options(&mut self) {
        self.given_i_open_the_summary();
        self.when_i_read_the_options();
        self.then_i_see_the_options(false, true);
        self.then_the_summary_is_horizontal_and_bordered();
    }
    pub(super) fn description_paragraphs(&mut self) {
        self.given_i_find_the_component();
        self.when_i_open_the_card();
        self.then_the_description_has_three_paragraphs();
        self.then_the_summary_is_horizontal_and_bordered();
    }
    pub(super) fn divider_and_spans(&mut self) {
        self.given_i_find_the_component();
        self.when_i_open_the_card();
        self.then_the_separator_and_spans_match_the_reference();
        self.then_the_summary_is_horizontal_and_bordered();
    }
    pub(super) fn disable_bordered(&mut self) {
        self.given_i_find_the_component();
        self.when_i_open_the_card();
        self.then_the_summary_is_horizontal_and_bordered();
        self.when_i_toggle_bordered();
        self.then_horizontal_pairs_have_no_borders();
        self.when_i_read_the_options();
        self.then_i_see_the_options(false, false);
    }
    pub(super) fn select_xsmall(&mut self) {
        self.given_i_find_the_component();
        self.when_i_open_the_card();
        self.then_the_summary_is_horizontal_and_bordered();
        self.when_i_select_size(Size::Medium, Size::Medium);
        self.then_the_size_preserves_all_pairs(Size::Medium);
        self.when_i_select_size(Size::Medium, Size::XSmall);
        self.then_the_size_preserves_all_pairs(Size::XSmall);
    }
    pub(super) fn select_small(&mut self) {
        self.given_i_find_the_component();
        self.when_i_open_the_card();
        self.then_the_summary_is_horizontal_and_bordered();
        self.when_i_select_size(Size::Medium, Size::Medium);
        self.then_the_size_preserves_all_pairs(Size::Medium);
        self.when_i_select_size(Size::Medium, Size::Small);
        self.then_the_size_preserves_all_pairs(Size::Small);
    }
    pub(super) fn restore_medium(&mut self) {
        self.given_i_find_the_component();
        self.when_i_open_the_card();
        self.then_the_summary_is_horizontal_and_bordered();
        self.when_i_select_size(Size::Medium, Size::Large);
        self.then_the_size_preserves_all_pairs(Size::Large);
        self.when_i_select_size(Size::Large, Size::Medium);
        self.then_the_size_preserves_all_pairs(Size::Medium);
    }
    pub(super) fn select_large(&mut self) {
        self.given_i_find_the_component();
        self.when_i_open_the_card();
        self.then_the_summary_is_horizontal_and_bordered();
        self.when_i_select_size(Size::Medium, Size::Medium);
        self.then_the_size_preserves_all_pairs(Size::Medium);
        self.when_i_select_size(Size::Medium, Size::Large);
        self.then_the_size_preserves_all_pairs(Size::Large);
    }
    pub(super) fn repository_destination(&mut self) {
        self.given_i_find_the_component();
        self.when_i_open_the_card();
        self.then_the_summary_is_horizontal_and_bordered();
        self.when_i_follow_the_repository();
        self.then_the_repository_opens_once();
    }
    pub(super) fn light_layout(&mut self) {
        self.given_i_find_the_component();
        self.when_i_open_the_card();
        self.then_the_light_layout_matches_the_reference();
        self.then_the_summary_is_horizontal_and_bordered();
    }
    pub(super) fn vertical_without_borders(&mut self) {
        self.given_i_stack_the_pairs();
        self.when_i_toggle_bordered();
        self.then_all_pairs_are_stacked(false);
        self.when_i_read_the_options();
        self.then_i_see_the_options(true, false);
    }
    pub(super) fn compare_layout_options(&mut self) {
        self.given_i_find_the_component();
        self.when_i_open_the_card();
        self.then_the_description_has_three_paragraphs();
        self.then_the_separator_and_spans_match_the_reference();
        self.when_i_toggle_vertical();
        self.then_all_pairs_are_stacked(true);
        self.when_i_toggle_bordered();
        self.then_all_pairs_are_stacked(false);
        self.when_i_read_the_options();
        self.then_i_see_the_options(true, false);
    }
    pub(super) fn keep_pairs_on_orientation_change(&mut self) {
        self.given_i_find_the_component();
        self.when_i_open_the_card();
        self.then_the_summary_is_horizontal_and_bordered();
        self.when_i_toggle_vertical();
        self.then_all_pairs_are_stacked(true);
        self.when_i_read_the_options();
        self.then_i_see_the_options(true, true);
    }
    pub(super) fn search_list(&mut self) {
        self.given_i_search_the_sidebar_for_list();
        self.when_i_choose_description_list();
        self.then_the_sidebar_and_detail_agree();
        self.then_the_summary_is_horizontal_and_bordered();
        self.when_i_scroll_in_a_short_window();
        self.then_the_status_stays_below_the_scrolling_body();
    }
    pub(super) fn stack_then_remove_borders(&mut self) {
        self.given_i_stack_the_pairs();
        self.when_i_read_the_options();
        self.then_i_see_the_options(true, true);
        self.when_i_toggle_bordered();
        self.then_all_pairs_are_stacked(false);
        self.when_i_read_the_options();
        self.then_i_see_the_options(true, false);
    }
}

impl<P: Panel> Steps<P> {
    pub(super) fn file_preview_keeps_its_order(&mut self) {
        self.given_i_find_the_component();
        self.when_i_read_the_file_preview();
        self.then_the_file_keeps_its_order();
        self.when_i_stack_and_border_the_file();
        self.then_the_file_keeps_its_order();
        self.when_i_reset_the_file_preview();
        self.then_the_file_keeps_its_order();
    }
}
