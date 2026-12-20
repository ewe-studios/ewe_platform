//! Select options and files through the Checkbox gallery examples.

use super::{
    dsl::{CheckboxDsl, LockedExample, OptionExample, ProjectStep, WindowExample},
    protocol::{CheckboxPanel, Input, Size},
};

pub(super) struct CheckboxSpec<'a, D> {
    steps: CheckboxDsl<'a, D>,
}

impl<'a, D: CheckboxPanel> CheckboxSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            steps: CheckboxDsl::new(panel),
        }
    }

    pub(super) async fn clicking_an_option_changes_only_that_option(
        &mut self,
        example: OptionExample,
    ) {
        self.steps.given_prior_options_changed_twice(example).await;
        self.steps.given_the_option_has_its_default(example).await;
        let (reading, choices) = self.steps.when_i_click_the_option(example).await;
        CheckboxDsl::<D>::then_only_the_clicked_option_changes(example, &reading, choices);
    }

    pub(super) async fn the_option_is_visible_and_reachable_in_the_window(
        &mut self,
        example: OptionExample,
        window: WindowExample,
    ) {
        self.steps
            .given_the_option_is_ready_in_the_window(example, window)
            .await;
        let reading = self
            .steps
            .when_i_click_the_option_in_the_window(example)
            .await;
        CheckboxDsl::<D>::then_the_option_is_visible_and_accepts_the_click(
            example, window, &reading,
        );
    }

    pub(super) async fn space_restores_the_option(&mut self, example: OptionExample) {
        self.steps.given_prior_options_changed_twice(example).await;
        self.steps.given_the_option_has_its_default(example).await;
        self.steps
            .given_the_option_changed_and_has_focus(example)
            .await;
        let reading = self.steps.when_i_press_space_on_the_option(example).await;
        CheckboxDsl::<D>::then_the_option_returns(example, &reading);
    }

    pub(super) async fn notes_selection_makes_all_files_mixed_in_detail(&mut self) {
        self.steps.given_notes_are_selected_in_the_gallery().await;
        let (title, reading) = self.steps.when_i_open_detail_with_notes_selected().await;
        CheckboxDsl::<D>::then_all_files_are_mixed(title.as_deref(), &reading);
    }

    pub(super) async fn changing_the_project_updates_its_files_and_parent(
        &mut self,
        step: ProjectStep,
    ) {
        self.steps.given_the_project_is_ready_for(step).await;
        let reading = self.steps.when_i_change_the_project(step).await;
        CheckboxDsl::<D>::then_the_project_shows_the_new_selection(step, &reading);
    }

    pub(super) async fn returning_keeps_the_gallery_selection(&mut self) {
        self.steps.given_all_project_files_are_selected().await;
        let values = self.steps.when_i_go_back_to_the_gallery().await;
        CheckboxDsl::<D>::then_the_gallery_keeps_only_notes_selected(values);
    }

    pub(super) async fn reset_restores_initial_file_selections(&mut self) {
        self.steps.given_i_reopened_the_project().await;
        let (reading, notes) = self.steps.when_i_reset_the_project().await;
        CheckboxDsl::<D>::then_the_initial_files_are_restored(&reading, notes);
    }

    pub(super) async fn clicking_a_locked_checkbox_leaves_it_unchanged(
        &mut self,
        example: LockedExample,
    ) {
        self.steps.given_the_checkbox_is_locked(example).await;
        let reading = self.steps.when_i_click_the_locked_checkbox(example).await;
        CheckboxDsl::<D>::then_the_locked_value_remains(example, &reading);
    }

    pub(super) async fn a_locked_checkbox_rejects_enter(&mut self, example: LockedExample) {
        self.steps.given_i_clicked_a_locked_checkbox(example).await;
        let (accepted, reading) = self
            .steps
            .when_i_try_enter_on_the_locked_checkbox(example)
            .await;
        CheckboxDsl::<D>::then_enter_is_rejected(accepted);
        CheckboxDsl::<D>::then_the_locked_value_remains(example, &reading);
    }

    pub(super) async fn choosing_a_size_preserves_the_checked_value(&mut self, size: Size) {
        self.steps.given_the_size_example_is_ready_for(size).await;
        let reading = self.steps.when_i_choose_size(size).await;
        CheckboxDsl::<D>::then_the_size_is_selected_and_the_value_stays_checked(size, &reading);
    }

    pub(super) async fn reset_restores_medium_and_clears_the_checkbox(&mut self) {
        self.steps.given_i_chose_all_sizes().await;
        let reading = self.steps.when_i_reset_the_size_example().await;
        CheckboxDsl::<D>::then_the_default_size_and_value_return(&reading);
    }

    pub(super) async fn automatic_updates_explain_when_downloads_occur(&mut self) {
        self.steps.given_the_detail_is_open().await;
        let help = self.steps.when_i_read_the_automatic_updates_help().await;
        CheckboxDsl::<D>::then_the_help_explains_when_updates_download(help.as_deref());
    }

    pub(super) async fn terms_description_includes_the_link(&mut self) {
        self.steps.given_the_detail_is_open().await;
        let description = self.steps.when_i_read_the_terms_description().await;
        CheckboxDsl::<D>::then_the_description_includes_the_link(description);
    }

    pub(super) async fn clicking_the_link_leaves_terms_unaccepted(&mut self) {
        self.steps.given_the_terms_link_is_available().await;
        let reading = self
            .steps
            .when_i_follow_the_terms_link(Input::Pointer)
            .await;
        CheckboxDsl::<D>::then_the_link_opens_without_changing_terms(&reading, false);
    }

    pub(super) async fn entering_the_link_keeps_terms_accepted(&mut self) {
        self.steps
            .given_i_opened_the_link_and_accepted_terms()
            .await;
        let reading = self.steps.when_i_follow_the_terms_link(Input::Enter).await;
        CheckboxDsl::<D>::then_the_link_opens_without_changing_terms(&reading, true);
    }
}
