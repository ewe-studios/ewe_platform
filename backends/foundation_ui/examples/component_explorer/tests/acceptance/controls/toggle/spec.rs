//! Verify how people choose, clear and preserve pressed options.

use super::{
    dsl::{Group, ToggleDsl},
    protocol::TogglePanel,
};

pub(super) struct ToggleSpec<'a, D> {
    toggle: ToggleDsl<'a, D>,
}

impl<'a, D: TogglePanel> ToggleSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            toggle: ToggleDsl::new(panel),
        }
    }

    pub(super) async fn clicking_the_current_period_clears_the_summary(&mut self) {
        self.toggle.given_week_is_pressed().await;
        let summary = self.toggle.when_i_click_week().await;
        self.toggle.then_the_period_summary_reads_none(summary);
    }

    pub(super) async fn clicking_a_single_choice_replaces_its_group_selection(
        &mut self,
        group: Group,
        step: usize,
    ) {
        self.toggle
            .given_the_previous_single_choice(group, step)
            .await;
        let observed = self
            .toggle
            .when_i_click_the_next_single_choice(group, step)
            .await;
        self.toggle
            .then_only_the_new_choice_in_its_group_is_pressed(group, step, observed);
    }

    pub(super) async fn space_clears_spacious_without_changing_month(&mut self) {
        self.toggle
            .given_month_and_spacious_are_pressed_and_i_focus(Group::Density)
            .await;
        let observed = self.toggle.when_i_press_space_on_the_single_choice().await;
        self.toggle
            .then_spacious_is_clear_and_month_stays_pressed(observed);
    }

    pub(super) async fn space_clears_month_without_changing_spacious(&mut self) {
        self.toggle
            .given_month_and_spacious_are_pressed_and_i_focus(Group::Period)
            .await;
        let observed = self.toggle.when_i_press_space_on_the_single_choice().await;
        self.toggle
            .then_month_is_clear_and_spacious_stays_pressed(observed);
    }

    pub(super) async fn space_clears_month_after_spacious_is_clear(&mut self) {
        self.toggle
            .given_spacious_is_clear_and_month_is_focused()
            .await;
        let observed = self.toggle.when_i_press_space_on_the_single_choice().await;
        self.toggle
            .then_both_single_choice_groups_are_clear(observed);
    }

    pub(super) async fn clicking_an_independent_choice_preserves_the_other_choices(
        &mut self,
        step: usize,
    ) {
        self.toggle
            .given_the_previous_independent_choices_are_pressed(step)
            .await;
        let observed = self
            .toggle
            .when_i_click_the_next_independent_choice(step)
            .await;
        self.toggle
            .then_the_new_and_previous_choices_are_pressed(step, observed);
    }

    pub(super) async fn space_clears_only_the_focused_independent_choice(&mut self, step: usize) {
        self.toggle
            .given_i_focus_the_next_pressed_independent_choice(step)
            .await;
        let observed = self
            .toggle
            .when_i_press_space_on_the_independent_choice()
            .await;
        self.toggle
            .then_only_the_focused_choice_changes(step, observed);
    }

    pub(super) async fn space_clears_the_gallery_preview(&mut self) {
        self.toggle
            .given_the_gallery_preview_is_focused_and_pressed()
            .await;
        let observed = self
            .toggle
            .when_i_press_space_on_the_gallery_preview()
            .await;
        self.toggle.then_the_gallery_preview_is_clear(observed);
    }

    pub(super) async fn opening_detail_keeps_the_cleared_preview_and_the_default_size(&mut self) {
        self.toggle.given_the_gallery_preview_is_clear().await;
        let observed = self.toggle.when_i_open_toggle_detail().await;
        self.toggle
            .then_the_detail_preview_is_clear_at_medium(observed);
    }

    pub(super) async fn selecting_a_size_keeps_preview_clear(&mut self, step: usize) {
        self.toggle.given_the_previous_size_is_selected(step).await;
        let observed = self.toggle.when_i_select_the_next_size(step).await;
        self.toggle
            .then_the_chosen_size_is_selected_and_preview_stays_clear(observed);
    }

    pub(super) async fn returning_to_the_gallery_shows_favorite_pressed(&mut self) {
        self.toggle
            .given_large_and_favorite_are_selected_in_detail()
            .await;
        let observed = self.toggle.when_i_go_back_to_the_gallery().await;
        self.toggle.then_gallery_shows_favorite_pressed(observed);
    }

    pub(super) async fn reopening_detail_keeps_large_selected(&mut self) {
        self.toggle
            .given_i_returned_to_the_gallery_with_favorite_pressed()
            .await;
        let observed = self.toggle.when_i_reopen_toggle_detail().await;
        self.toggle.then_large_is_still_selected(observed);
    }

    pub(super) async fn reset_restores_preview_favorite_and_size(&mut self) {
        self.toggle
            .given_i_reopened_toggle_detail_with_changed_values()
            .await;
        let observed = self.toggle.when_i_reset_the_toggle_example().await;
        self.toggle
            .then_preview_favorite_and_size_return_to_their_defaults(observed);
    }
}
