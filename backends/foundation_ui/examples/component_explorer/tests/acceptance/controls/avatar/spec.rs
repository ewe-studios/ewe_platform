//! Read portraits and groups, and change one setting at a time.

use super::{
    dsl::AvatarDsl,
    protocol::{AvatarPanel, Size},
};

pub(super) struct AvatarSpec<'a, D>(AvatarDsl<'a, D>);

impl<'a, D: AvatarPanel> AvatarSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self(AvatarDsl::new(panel))
    }

    pub fn portrait_and_fallback_examples_expose_names(&mut self) {
        self.0.given_the_avatar_panel_is_open();
        self.0.when_i_read_the_portrait_examples();
        self.0.then_jason_has_a_portrait();
        self.0.then_the_images_have_names();
        self.0.then_the_other_examples_keep_their_content();
    }

    pub fn clicking_remove_shows_initials_and_keeps_other_examples(&mut self) {
        self.0.given_jason_has_a_portrait();
        self.0.when_i_click_remove_image();
        self.0.then_jason_shows_initials();
        self.0.then_the_other_examples_keep_their_content();
    }

    pub fn back_keeps_initials_and_returns_focus_to_avatar(&mut self) {
        self.0.given_i_removed_the_portrait();
        self.0.when_i_go_back_to_the_gallery();
        self.0.then_the_preview_keeps_initials_and_focus();
    }

    pub fn enter_restores_the_portrait_and_keeps_focus(&mut self) {
        self.0.given_i_reopened_avatar_and_focused_restore();
        self.0.when_i_press_enter_on_restore_image();
        self.0.then_jason_has_a_portrait();
        self.0.then_restore_keeps_keyboard_focus();
    }

    pub fn reset_restores_the_portrait(&mut self) {
        self.0.given_i_removed_the_portrait();
        self.0.when_i_reset_the_portrait();
        self.0.then_jason_has_a_portrait();
    }

    pub fn groups_start_with_three_and_five_portraits(&mut self) {
        self.0.given_the_avatar_panel_is_open();
        self.0.when_i_read_the_groups();
        self.0.then_the_groups_keep_their_member_limits();
    }

    pub fn image_and_custom_samples_use_the_original_portraits(&mut self) {
        self.0.given_the_avatar_panel_is_open();
        self.0.when_i_read_the_portrait_examples();
        self.0
            .then_image_and_custom_samples_use_the_original_portraits();
    }

    pub fn only_the_limited_group_has_an_ellipsis(&mut self) {
        self.0.given_the_avatar_panel_is_open();
        self.0.when_i_read_the_groups();
        self.0.then_only_the_limited_group_has_an_ellipsis();
    }

    pub fn medium_groups_are_centered_and_overlap(&mut self) {
        self.0.given_medium_is_selected();
        self.0.when_i_read_the_groups();
        self.0.then_the_groups_are_centered_and_overlap();
        self.0.when_i_read_right_to_left();
        self.0.then_the_groups_start_on_the_right();
    }

    pub fn ellipsis_is_separate_from_the_last_portrait(&mut self) {
        self.0.given_medium_is_selected();
        self.0.when_i_read_the_groups();
        self.0.then_the_ellipsis_has_a_small_gap();
    }

    pub fn extra_small_becomes_selected(&mut self) {
        self.0.given_medium_is_selected();
        self.0.when_i_select_size(Size::ExtraSmall);
        self.0.when_i_compare_sizes();
        self.0.then_size_matches(Size::ExtraSmall);
    }

    pub fn small_becomes_selected(&mut self) {
        self.0.given_medium_is_selected();
        self.0.when_i_select_size(Size::Small);
        self.0.when_i_compare_sizes();
        self.0.then_size_matches(Size::Small);
    }

    pub fn large_becomes_selected(&mut self) {
        self.0.given_medium_is_selected();
        self.0.when_i_select_size(Size::Large);
        self.0.when_i_compare_sizes();
        self.0.then_size_matches(Size::Large);
    }

    pub fn medium_becomes_selected_again(&mut self) {
        self.0.given_large_is_selected();
        self.0.when_i_select_size(Size::Medium);
        self.0.when_i_compare_sizes();
        self.0.then_size_matches(Size::Medium);
    }

    pub fn reset_selects_medium_again(&mut self) {
        self.0.given_large_is_selected();
        self.0.when_i_reset_the_size();
        self.0.when_i_compare_sizes();
        self.0.then_size_matches(Size::Medium);
    }

    pub fn headings_and_examples_follow_kit_order(&mut self) {
        self.0.given_the_avatar_panel_is_open();
        self.0.when_i_read_the_sections();
        self.0.then_the_sections_match();
    }

    pub fn failed_preview_source_uses_initials(&mut self) {
        self.0.given_jason_has_a_portrait();
        self.0.when_the_image_fails();
        self.0.then_the_failed_image_uses_initials();
    }

    pub fn medium_portraits_match_kit_spacing(&mut self) {
        self.0.given_medium_is_selected();
        self.0.when_i_compare_rows();
        self.0.then_the_rows_match_kit_spacing();
    }

    pub fn initial_portraits_have_the_original_images_without_a_theme_change(&mut self) {
        self.0.given_the_avatar_panel_is_open();
        self.0.when_i_inspect_the_initial_portraits();
        self.0
            .then_the_initial_portraits_use_the_original_pictures();
    }

    pub fn opening_avatar_uses_medium_dimensions(&mut self) {
        self.0.given_the_gallery_is_open();
        self.0.when_i_open_avatar();
        self.0.then_avatar_opens();
        self.0.when_i_compare_sizes();
        self.0.then_size_matches(Size::Medium);
    }
}
impl<D: super::protocol::Renderer> AvatarSpec<'_, D> {
    pub fn portrait_image_source_and_accessibility_roles_survive_the_gallery_round_trip(&mut self) {
        self.0.given_the_avatar_panel_is_open();
        self.0.when_i_identify_jason();
        self.0.then_the_images_have_names();
        self.0.then_jason_uses_the_original_file();
        self.0.when_i_return_to_the_preview();
        self.0.then_remove_is_in_view();
        self.0.when_i_click_remove_image();
        self.0.then_jason_shows_initials();
        self.0.then_the_other_examples_keep_their_content();
        self.0.when_i_reopen_avatar();
        self.0.then_avatar_opens();
        self.0.then_the_original_source_returns();
        self.0.when_i_return_to_the_preview();
        self.0.when_i_focus_restore();
        self.0.then_restore_is_focused();
        self.0.when_i_press_enter_on_restore_image();
        self.0.when_i_check_the_image_source();
        self.0.then_the_original_source_returns();
        self.0.when_i_click_remove_image();
        self.0.then_jason_shows_initials();
        self.0.when_i_reset_the_portrait();
        self.0.when_i_check_the_image_source();
        self.0.then_the_original_source_returns();
    }
    pub fn group_portraits_resolve_and_hidden_parts_have_no_bounds(&mut self) {
        self.0.given_the_avatar_panel_is_open();
        self.0.when_i_read_the_groups();
        self.0.then_the_groups_keep_their_member_limits();
        self.0.then_only_the_limited_group_has_an_ellipsis();
    }
    pub fn standard_portraits_change_bounds_and_custom_portraits_stay_fixed(&mut self) {
        self.0.given_the_avatar_panel_is_open();
        self.0.when_i_compare_the_size_choices();
        self.0.then_the_menu_identifies(Size::Medium);
        self.0.when_i_select_size(Size::ExtraSmall);
        self.0.when_i_compare_the_size_choices();
        self.0.when_i_inspect_the_portrait_style();
        self.0.then_the_rows_follow_the_size(Size::ExtraSmall);
        self.0.when_i_select_size(Size::Small);
        self.0.when_i_compare_the_size_choices();
        self.0.when_i_inspect_the_portrait_style();
        self.0.then_the_rows_follow_the_size(Size::Small);
        self.0.when_i_select_size(Size::Medium);
        self.0.when_i_compare_the_size_choices();
        self.0.when_i_inspect_the_portrait_style();
        self.0.then_the_rows_follow_the_size(Size::Medium);
        self.0.when_i_select_size(Size::Large);
        self.0.when_i_compare_the_size_choices();
        self.0.when_i_inspect_the_portrait_style();
        self.0.then_the_rows_follow_the_size(Size::Large);
    }
    pub fn earlier_circles_paint_over_the_following_portraits(&mut self) {
        self.0.given_the_avatar_panel_is_open();
        self.0.when_i_compare_the_size_choices();
        self.0.when_i_inspect_the_portrait_style();
        self.0.then_size_matches(Size::Medium);
        self.0.then_the_circles_are_complete();
    }
    pub fn fallback_icons_paint_the_kit_user_and_building_outlines(&mut self) {
        self.0.given_the_avatar_panel_is_open();
        self.0.when_i_compare_the_size_choices();
        self.0.when_i_inspect_the_portrait_style();
        self.0.then_size_matches(Size::Medium);
        self.0.then_the_icons_stay_inside_the_portraits();
    }
    pub fn custom_portraits_keep_their_corners_and_border(&mut self) {
        self.0.given_the_avatar_panel_is_open();
        self.0.when_i_compare_the_size_choices();
        self.0.when_i_inspect_the_portrait_style();
        self.0.then_size_matches(Size::Medium);
        self.0.then_only_the_round_custom_portrait_has_a_shadow();
    }
    pub fn avatar_detail_keeps_the_kit_sections_in_order(&mut self) {
        self.0.given_the_avatar_panel_is_open();
        self.0.when_i_read_the_sections();
        self.0.then_the_sections_match();
    }
    pub fn narrow_avatar_preview_keeps_the_portrait_controls_available(&mut self) {
        self.0.given_the_avatar_panel_is_open();
        self.0.when_i_try_each_preview_action_on_a_phone();
        self.0
            .then_all_preview_actions_fit_and_reset_restores_the_image();
    }
    pub fn first_avatar_view_matches_the_reference_column(&mut self) {
        self.0.given_the_avatar_panel_is_open();
        self.0.when_i_measure_the_examples();
        self.0.then_the_column_fits();
        self.0.then_the_column_matches_the_reference();
    }
    pub fn narrow_avatar_detail_keeps_all_five_examples_inside_the_window(&mut self) {
        self.0.given_the_avatar_panel_is_open();
        self.0.when_i_measure_the_examples();
        self.0.then_the_column_fits();
    }
    pub fn narrow_large_avatar_group_scrolls_to_both_ends(&mut self) {
        self.0.given_the_avatar_panel_is_open();
        self.0.when_i_select_size(Size::Large);
        self.0.when_i_inspect_the_large_group();
        self.0.then_the_group_starts_at_the_first_portrait();
        self.0.when_i_scroll_to_the_end();
        self.0.then_the_ellipsis_is_in_view();
        self.0.when_i_scroll_to_the_start();
        self.0.then_the_first_portrait_is_back_in_view();
    }
}
