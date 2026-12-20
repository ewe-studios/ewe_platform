//! Read the unread count and compare the Badge examples.

use super::{
    dsl::BadgeDsl,
    protocol::{BadgePanel, Examples, Size},
};

pub(super) struct BadgeSpec<'a, D> {
    badge: BadgeDsl<'a, D>,
}

impl<'a, D: BadgePanel> BadgeSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            badge: BadgeDsl::new(panel),
        }
    }

    pub async fn document_keeps_its_text_and_pin_status(&mut self) {
        self.badge.given_the_badge_panel_is_open().await;
        self.badge.when_i_read_the_document_badge().await;
        self.badge.then_document_keeps_its_text_and_pin_status();
    }

    pub async fn inbox_starts_with_three_unread_messages(&mut self) {
        self.badge.given_the_badge_panel_is_open().await;
        self.badge.when_i_read_the_inbox().await;
        self.badge.then_the_inbox_still_shows_three();
    }

    pub async fn enter_caps_the_display_and_names_the_exact_count(&mut self) {
        self.badge.given_the_inbox_has_three_unread_messages().await;
        self.badge.when_i_press_enter_on_inbox().await;
        self.badge
            .then_the_inbox_shows_the_limit_and_names_the_exact_count();
    }

    pub async fn enter_keeps_focus_on_inbox(&mut self) {
        self.badge.given_the_inbox_has_three_unread_messages().await;
        self.badge.when_i_press_enter_on_inbox().await;
        self.badge.then_inbox_keeps_keyboard_focus();
    }

    pub async fn clicking_inbox_reduces_the_unread_count(&mut self) {
        self.badge.given_the_inbox_has_103_unread_messages().await;
        self.badge.when_i_click_inbox().await;
        self.badge.then_the_inbox_still_shows_three();
    }

    pub async fn activating_inbox_preserves_the_exact_count_above_the_limit(&mut self) {
        self.badge.given_the_inbox_has_three_unread_messages().await;
        self.badge.when_i_activate_inbox().await;
        self.badge
            .then_the_inbox_shows_the_limit_and_names_the_exact_count();
    }

    pub async fn reset_restores_three_unread_messages(&mut self) {
        self.badge.given_the_inbox_has_103_unread_messages().await;
        self.badge.when_i_reset_the_example().await;
        self.badge.then_the_inbox_still_shows_three();
    }

    pub async fn clearing_inbox_hides_only_the_unread_count(&mut self) {
        self.badge.given_the_inbox_has_three_unread_messages().await;
        self.badge.when_i_clear_the_inbox().await;
        self.badge.then_only_the_unread_count_disappears();
    }

    pub async fn activating_a_clear_inbox_restores_the_unread_count(&mut self) {
        self.badge.given_i_have_cleared_the_inbox().await;
        self.badge.when_i_activate_inbox().await;
        self.badge.then_the_inbox_still_shows_three();
    }

    pub async fn icon_badges_compare_three_and_the_limit(&mut self) {
        self.badge.given_the_badge_panel_is_open().await;
        self.badge.when_i_compare(Examples::IconCounts).await;
        self.badge.then_icon_counts_show_three_and_the_limit();
    }

    pub async fn portrait_badges_compare_three_and_the_limit(&mut self) {
        self.badge.given_the_badge_panel_is_open().await;
        self.badge.when_i_compare(Examples::PortraitCounts).await;
        self.badge.then_portrait_counts_show_three_and_the_limit();
    }

    pub async fn color_examples_show_a_count_and_a_numberless_dot(&mut self) {
        self.badge.given_the_badge_panel_is_open().await;
        self.badge.when_i_compare(Examples::Colors).await;
        self.badge
            .then_the_color_examples_show_a_count_and_a_numberless_dot();
    }

    pub async fn status_icons_show_verified_and_favorite(&mut self) {
        self.badge.given_the_badge_panel_is_open().await;
        self.badge.when_i_compare(Examples::StatusIcons).await;
        self.badge
            .then_the_verified_and_favorite_icons_are_visible();
    }

    pub async fn nested_examples_keep_each_indicator_and_description(&mut self) {
        self.badge.given_the_badge_panel_is_open().await;
        self.badge.when_i_compare(Examples::Nested).await;
        self.badge
            .then_the_nested_examples_keep_each_indicator_and_description();
    }

    pub async fn extra_small_becomes_selected(&mut self) {
        self.badge.given_medium_is_selected().await;
        self.badge.when_i_select(Size::ExtraSmall).await;
        self.badge.then_the_size_is_selected();
        self.badge.then_the_six_groups_match(Size::ExtraSmall);
    }

    pub async fn small_becomes_selected(&mut self) {
        self.badge.given_medium_is_selected().await;
        self.badge.when_i_select(Size::Small).await;
        self.badge.then_the_size_is_selected();
        self.badge.then_the_six_groups_match(Size::Small);
    }

    pub async fn large_becomes_selected(&mut self) {
        self.badge.given_medium_is_selected().await;
        self.badge.when_i_select(Size::Large).await;
        self.badge.then_the_size_is_selected();
        self.badge.then_the_six_groups_match(Size::Large);
    }

    pub async fn medium_becomes_selected_again(&mut self) {
        self.badge.given_large_is_selected().await;
        self.badge.when_i_select(Size::Medium).await;
        self.badge.then_the_size_is_selected();
        self.badge.then_the_six_groups_match(Size::Medium);
    }
}

impl<D: BadgePanel> BadgeSpec<'_, D> {
    pub async fn opening_size_marks_only_medium(&mut self) {
        self.badge.given_the_badge_panel_is_open().await;
        let options = self.badge.when_i_open_size().await;
        BadgeDsl::<D>::then_only_medium_is_selected(&options);
    }

    pub async fn page_description_explains_the_unread_indicator(&mut self) {
        self.badge.given_the_badge_panel_is_open().await;
        let description = self.badge.when_i_read_the_page_description().await;
        BadgeDsl::<D>::then_the_description_explains_the_indicator(description.as_deref());
    }

    pub async fn gallery_matches_the_reference(&mut self) {
        self.badge.given_the_badge_panel_is_open().await;
        self.badge.when_i_read_the_gallery().await;
        self.badge.then_the_six_groups_match(Size::Medium);
    }

    pub async fn dot_stays_numberless(&mut self) {
        self.badge.given_the_badge_panel_is_open().await;
        self.badge.when_i_read_the_gallery().await;
        self.badge.then_each_dot_has_no_number();
    }

    pub async fn gallery_excludes_application_controls(&mut self) {
        self.badge.given_the_badge_panel_is_open().await;
        self.badge.when_i_read_the_gallery().await;
        self.badge.then_only_gallery_examples_appear();
    }
}
