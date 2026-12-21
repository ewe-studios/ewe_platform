//! Change settings and keep state across the Switch gallery and detail.

use super::{
    dsl::{SwitchDsl, ENABLED, LOCKED, SIZES},
    protocol::SwitchPanel,
};

pub(super) struct SwitchSpec<'a, D> {
    steps: SwitchDsl<'a, D>,
}

impl<'a, D: SwitchPanel> SwitchSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            steps: SwitchDsl::new(panel),
        }
    }

    pub(super) async fn clicking_an_enabled_setting_changes_only_that_setting(
        &mut self,
        index: usize,
    ) {
        let setting = ENABLED[index];
        self.steps
            .given_prior_settings_changed_twice(&ENABLED[..index])
            .await;
        self.steps
            .given_the_enabled_setting_has_its_initial_value(setting)
            .await;
        let (reading, enabled_values) = self.steps.when_i_click_the_enabled_setting(setting).await;
        SwitchDsl::<D>::then_only_the_clicked_setting_changes(setting, &reading, enabled_values);
        SwitchDsl::<D>::then_the_click_adds_one_change(&reading, index);
    }

    pub(super) async fn space_restores_the_setting_and_keeps_focus(&mut self, index: usize) {
        let setting = ENABLED[index];
        self.steps
            .given_prior_settings_changed_twice(&ENABLED[..index])
            .await;
        self.steps
            .given_the_enabled_setting_has_its_initial_value(setting)
            .await;
        self.steps
            .given_a_setting_changed_and_has_focus(setting)
            .await;
        let reading = self.steps.when_i_press_space_on_the_setting(setting).await;
        SwitchDsl::<D>::then_the_setting_is_restored_and_keeps_focus(setting, &reading);
        SwitchDsl::<D>::then_space_adds_one_change(&reading, index);
    }

    pub(super) async fn clicking_a_locked_setting_leaves_it_unchanged(&mut self, index: usize) {
        let setting = LOCKED[index];
        self.steps.given_the_setting_is_locked(setting).await;
        let reading = self.steps.when_i_click_the_locked_setting(setting).await;
        SwitchDsl::<D>::then_the_locked_value_remains(setting, &reading);
    }

    pub(super) async fn a_locked_setting_rejects_keyboard_activation(&mut self, index: usize) {
        let setting = LOCKED[index];
        self.steps.given_the_setting_is_locked(setting).await;
        let (activated, reading) = self.steps.when_i_try_keyboard_activation(setting).await;
        SwitchDsl::<D>::then_keyboard_activation_is_rejected(activated);
        SwitchDsl::<D>::then_the_locked_value_remains(setting, &reading);
    }

    pub(super) async fn choosing_a_size_preserves_the_setting(&mut self, index: usize) {
        self.steps
            .given_the_size_examples_are_ready(&SIZES[..index])
            .await;
        let reading = self.steps.when_i_choose_size(SIZES[index]).await;
        SwitchDsl::<D>::then_the_size_is_selected_and_the_value_stays_on(SIZES[index], &reading);
    }

    pub(super) async fn space_turns_on_the_preview(&mut self) {
        self.steps.given_the_preview_has_focus().await;
        let preview = self.steps.when_i_press_space_on_the_preview().await;
        SwitchDsl::<D>::then_the_preview_is_on(&preview);
    }

    pub(super) async fn opening_detail_shows_the_preview_change(&mut self) {
        self.steps.given_the_preview_is_on().await;
        let detail = self.steps.when_i_open_detail().await;
        SwitchDsl::<D>::then_the_detail_shows_the_preview_change(&detail);
    }

    pub(super) async fn returning_keeps_the_preview_and_restores_card_focus(&mut self) {
        self.steps
            .given_large_is_selected_and_updates_are_on()
            .await;
        let preview = self.steps.when_i_go_back().await;
        SwitchDsl::<D>::then_the_preview_is_on_and_focus_returns_to_its_card(&preview);
    }

    pub(super) async fn reopening_keeps_the_size_and_change_count(&mut self) {
        self.steps
            .given_i_have_returned_to_the_gallery_with_large_selected()
            .await;
        let detail = self.steps.when_i_open_detail().await;
        SwitchDsl::<D>::then_large_and_the_change_count_remain(&detail);
    }

    pub(super) async fn reset_restores_the_default_values_and_size(&mut self) {
        self.steps
            .given_i_have_returned_to_the_gallery_with_large_selected()
            .await;
        self.steps.given_i_have_reopened_the_detail().await;
        let detail = self.steps.when_i_reset().await;
        SwitchDsl::<D>::then_the_defaults_return(&detail);
    }
}
