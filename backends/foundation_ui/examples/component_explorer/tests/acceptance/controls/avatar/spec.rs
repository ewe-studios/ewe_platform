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
        AvatarDsl::<D>::then_the_optional_indicators_are_hidden(&groups);
    }

    pub async fn enabling_overflow_shows_an_ellipsis_and_a_separate_count(&mut self) {
        self.0.given_overflow_is_hidden().await;
        let groups = self.0.when_i_toggle_overflow().await;
        AvatarDsl::<D>::then_each_group_shows_its_own_indicator(&groups);
        AvatarDsl::<D>::then_the_groups_keep_their_member_limits(&groups);
    }

    pub async fn disabling_overflow_keeps_the_limited_group_ellipsis(&mut self) {
        self.0.given_overflow_is_shown().await;
        let groups = self.0.when_i_toggle_overflow().await;
        AvatarDsl::<D>::then_the_optional_indicators_are_hidden(&groups);
        AvatarDsl::<D>::then_the_groups_keep_their_member_limits(&groups);
    }

    pub async fn extra_small_becomes_selected(&mut self) {
        self.0.given_medium_is_selected().await;
        let selected = self.0.when_i_select_size(Size::ExtraSmall).await;
        AvatarDsl::<D>::then_the_requested_size_is_selected(selected);
    }

    pub async fn small_becomes_selected(&mut self) {
        self.0.given_medium_is_selected().await;
        let selected = self.0.when_i_select_size(Size::Small).await;
        AvatarDsl::<D>::then_the_requested_size_is_selected(selected);
    }

    pub async fn large_becomes_selected(&mut self) {
        self.0.given_medium_is_selected().await;
        let selected = self.0.when_i_select_size(Size::Large).await;
        AvatarDsl::<D>::then_the_requested_size_is_selected(selected);
    }

    pub async fn medium_becomes_selected_again(&mut self) {
        self.0.given_large_is_selected().await;
        let selected = self.0.when_i_select_size(Size::Medium).await;
        AvatarDsl::<D>::then_the_requested_size_is_selected(selected);
    }

    pub async fn reset_selects_medium_again(&mut self) {
        self.0.given_large_is_selected().await;
        let selected = self.0.when_i_reset_the_size().await;
        AvatarDsl::<D>::then_the_requested_size_is_selected(selected);
    }
}
