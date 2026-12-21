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

    pub async fn portrait_and_fallback_examples_expose_names(&mut self) {
        self.0.given_the_avatar_panel_is_open().await;
        let portrait = self.0.when_i_read_the_portrait_examples().await;
        AvatarDsl::<D>::then_jason_has_a_portrait(&portrait);
        AvatarDsl::<D>::then_the_images_have_names(&portrait);
        AvatarDsl::<D>::then_the_other_examples_keep_their_content(&portrait);
    }

    pub async fn clicking_remove_shows_initials_and_keeps_other_examples(&mut self) {
        self.0.given_jason_has_a_portrait().await;
        let portrait = self.0.when_i_click_remove_image().await;
        AvatarDsl::<D>::then_jason_shows_initials(&portrait);
        AvatarDsl::<D>::then_the_other_examples_keep_their_content(&portrait);
    }

    pub async fn back_keeps_initials_and_returns_focus_to_avatar(&mut self) {
        self.0.given_i_removed_the_portrait().await;
        let preview = self.0.when_i_go_back_to_the_gallery().await;
        AvatarDsl::<D>::then_the_preview_keeps_initials_and_focus(&preview);
    }

    pub async fn enter_restores_the_portrait_and_keeps_focus(&mut self) {
        self.0.given_i_reopened_avatar_and_focused_restore().await;
        let portrait = self.0.when_i_press_enter_on_restore_image().await;
        AvatarDsl::<D>::then_jason_has_a_portrait(&portrait);
        AvatarDsl::<D>::then_restore_keeps_keyboard_focus(&portrait);
    }

    pub async fn reset_restores_the_portrait(&mut self) {
        self.0.given_i_removed_the_portrait().await;
        let portrait = self.0.when_i_reset_the_portrait().await;
        AvatarDsl::<D>::then_jason_has_a_portrait(&portrait);
    }

    pub async fn groups_start_with_three_and_five_portraits(&mut self) {
        self.0.given_the_avatar_panel_is_open().await;
        let groups = self.0.when_i_read_the_groups().await;
        AvatarDsl::<D>::then_the_groups_keep_their_member_limits(&groups);
    }

    pub async fn image_and_custom_samples_use_the_original_portraits(&mut self) {
        self.0.given_the_avatar_panel_is_open().await;
        let portrait = self.0.when_i_read_the_portrait_examples().await;
        AvatarDsl::<D>::then_image_and_custom_samples_use_the_original_portraits(&portrait);
    }

    pub async fn only_the_limited_group_has_an_ellipsis(&mut self) {
        self.0.given_the_avatar_panel_is_open().await;
        let groups = self.0.when_i_read_the_groups().await;
        AvatarDsl::<D>::then_only_the_limited_group_has_an_ellipsis(&groups);
    }

    pub async fn medium_groups_are_centered_and_overlap(&mut self) {
        self.0.given_medium_is_selected().await;
        let groups = self.0.when_i_read_the_groups().await;
        AvatarDsl::<D>::then_the_groups_are_centered_and_overlap(&groups);
    }

    pub async fn ellipsis_is_separate_from_the_last_portrait(&mut self) {
        self.0.given_medium_is_selected().await;
        let groups = self.0.when_i_read_the_groups().await;
        AvatarDsl::<D>::then_the_ellipsis_has_a_small_gap(&groups);
    }

    pub async fn extra_small_becomes_selected(&mut self) {
        self.0.given_medium_is_selected().await;
        self.0.when_i_select_size(Size::ExtraSmall).await;
        self.0.then_size_matches(Size::ExtraSmall).await;
    }

    pub async fn small_becomes_selected(&mut self) {
        self.0.given_medium_is_selected().await;
        self.0.when_i_select_size(Size::Small).await;
        self.0.then_size_matches(Size::Small).await;
    }

    pub async fn large_becomes_selected(&mut self) {
        self.0.given_medium_is_selected().await;
        self.0.when_i_select_size(Size::Large).await;
        self.0.then_size_matches(Size::Large).await;
    }

    pub async fn medium_becomes_selected_again(&mut self) {
        self.0.given_large_is_selected().await;
        self.0.when_i_select_size(Size::Medium).await;
        self.0.then_size_matches(Size::Medium).await;
    }

    pub async fn reset_selects_medium_again(&mut self) {
        self.0.given_large_is_selected().await;
        self.0.when_i_reset_the_size().await;
        self.0.then_size_matches(Size::Medium).await;
    }

    pub async fn headings_and_examples_follow_kit_order(&mut self) {
        self.0.given_the_avatar_panel_is_open().await;
        self.0.then_the_sections_match().await;
    }

    pub async fn failed_preview_source_uses_initials(&mut self) {
        self.0.given_jason_has_a_portrait().await;
        let portrait = self.0.when_the_image_fails().await;
        AvatarDsl::<D>::then_the_failed_image_uses_initials(&portrait);
    }

    pub async fn medium_portraits_match_kit_spacing(&mut self) {
        self.0.given_medium_is_selected().await;
        self.0.then_the_rows_match_kit_spacing().await;
    }

    pub async fn initial_portraits_have_the_original_images_without_a_theme_change(&mut self) {
        self.0.given_the_avatar_panel_is_open().await;
        let pictures = self.0.when_i_inspect_the_initial_portraits().await;
        AvatarDsl::<D>::then_the_initial_portraits_use_the_original_pictures(pictures);
    }

    pub async fn opening_avatar_uses_medium_dimensions(&mut self) {
        self.0.given_the_avatar_panel_is_open().await;
        self.0.then_size_matches(Size::Medium).await;
    }
}
