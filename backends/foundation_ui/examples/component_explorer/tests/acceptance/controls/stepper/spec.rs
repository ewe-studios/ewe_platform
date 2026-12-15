//! Check one Stepper outcome per scenario.

use super::{
    dsl::StepperDsl,
    protocol::{Size, Step, StepperPanel},
};

pub(super) struct StepperSpec<'a, D> {
    stepper: StepperDsl<'a, D>,
}

impl<'a, D: StepperPanel> StepperSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            stepper: StepperDsl::new(panel),
        }
    }

    pub async fn clicking_step_three_changes_only_the_horizontal_example(&mut self) {
        self.stepper.given_step_two_is_current().await;
        self.stepper.when_i_click(Step::Third).await;
        self.stepper.then_third_is_current();
    }

    pub async fn keyboard_activation_returns_to_step_two(&mut self) {
        self.stepper.given_step_three_is_current().await;
        self.stepper.when_i_activate(Step::Second).await;
        self.stepper.then_default_choices_are_current();
    }

    pub async fn changing_to_vertical_retains_the_choices(&mut self) {
        self.stepper.given_step_two_returns_to_current().await;
        self.stepper.when_i_change_direction().await;
        self.stepper.then_the_example_is_vertical();
    }

    pub async fn activating_the_first_vertical_step_changes_only_that_example(&mut self) {
        self.stepper.given_the_first_example_is_vertical().await;
        self.stepper.when_i_activate(Step::First).await;
        self.stepper.then_first_is_current();
    }

    pub async fn changing_to_horizontal_retains_the_choices(&mut self) {
        self.stepper
            .given_step_one_is_current_in_the_vertical_example()
            .await;
        self.stepper.when_i_change_direction().await;
        self.stepper.then_the_example_is_horizontal();
    }

    pub async fn clicking_shipping_changes_only_its_example(&mut self) {
        self.stepper
            .given_step_one_is_current_in_the_horizontal_example()
            .await;
        self.stepper.when_i_click(Step::Shipping).await;
        self.stepper.then_shipping_is_current();
    }

    pub async fn clicking_check_changes_only_its_example(&mut self) {
        self.stepper.given_shipping_is_current().await;
        self.stepper.when_i_click(Step::Check).await;
        self.stepper.then_check_is_current();
    }

    pub async fn clicking_center_third_changes_only_its_example(&mut self) {
        self.stepper.given_check_is_current().await;
        self.stepper.when_i_click(Step::CenterThird).await;
        self.stepper.then_center_third_is_current();
    }

    pub async fn disabling_the_panel_keeps_the_current_choices(&mut self) {
        self.stepper.given_each_example_has_a_new_choice().await;
        self.stepper.when_i_toggle_disabled().await;
        self.stepper.then_the_examples_are_disabled();
    }

    pub async fn enabling_the_panel_keeps_the_current_choices(&mut self) {
        self.stepper
            .given_the_prior_disabled_inputs_were_rejected(None)
            .await;
        self.stepper.when_i_toggle_disabled().await;
        self.stepper.then_the_examples_are_enabled();
    }

    pub async fn clicking_disabled_second_keeps_the_choices(&mut self) {
        self.stepper
            .given_the_prior_disabled_inputs_were_rejected(Some(Step::Second))
            .await;
        self.stepper.when_i_click(Step::Second).await;
        self.stepper
            .then_the_pointer_preserves_the_disabled_choices();
    }

    pub async fn keyboard_activation_of_disabled_second_is_rejected(&mut self) {
        self.stepper
            .given_the_pointer_input_was_rejected(Step::Second)
            .await;
        self.stepper.when_i_activate(Step::Second).await;
        self.stepper.then_keyboard_activation_is_rejected();
    }

    pub async fn clicking_disabled_order_keeps_the_choices(&mut self) {
        self.stepper
            .given_the_prior_disabled_inputs_were_rejected(Some(Step::Order))
            .await;
        self.stepper.when_i_click(Step::Order).await;
        self.stepper
            .then_the_pointer_preserves_the_disabled_choices();
    }

    pub async fn keyboard_activation_of_disabled_order_is_rejected(&mut self) {
        self.stepper
            .given_the_pointer_input_was_rejected(Step::Order)
            .await;
        self.stepper.when_i_activate(Step::Order).await;
        self.stepper.then_keyboard_activation_is_rejected();
    }

    pub async fn clicking_disabled_folder_keeps_the_choices(&mut self) {
        self.stepper
            .given_the_prior_disabled_inputs_were_rejected(Some(Step::Folder))
            .await;
        self.stepper.when_i_click(Step::Folder).await;
        self.stepper
            .then_the_pointer_preserves_the_disabled_choices();
    }

    pub async fn keyboard_activation_of_disabled_folder_is_rejected(&mut self) {
        self.stepper
            .given_the_pointer_input_was_rejected(Step::Folder)
            .await;
        self.stepper.when_i_activate(Step::Folder).await;
        self.stepper.then_keyboard_activation_is_rejected();
    }

    pub async fn clicking_disabled_center_first_keeps_the_choices(&mut self) {
        self.stepper
            .given_the_prior_disabled_inputs_were_rejected(Some(Step::CenterFirst))
            .await;
        self.stepper.when_i_click(Step::CenterFirst).await;
        self.stepper
            .then_the_pointer_preserves_the_disabled_choices();
    }

    pub async fn keyboard_activation_of_disabled_center_first_is_rejected(&mut self) {
        self.stepper
            .given_the_pointer_input_was_rejected(Step::CenterFirst)
            .await;
        self.stepper.when_i_activate(Step::CenterFirst).await;
        self.stepper.then_keyboard_activation_is_rejected();
    }

    pub async fn keyboard_activation_selects_preview_after_enabling(&mut self) {
        self.stepper.given_the_examples_are_enabled_again().await;
        self.stepper.when_i_activate(Step::Preview).await;
        self.stepper.then_preview_is_current();
    }

    pub async fn keyboard_activation_selects_finish(&mut self) {
        self.stepper.given_preview_is_current().await;
        self.stepper.when_i_activate(Step::Finish).await;
        self.stepper.then_finish_is_current();
    }

    pub async fn keyboard_activation_selects_building(&mut self) {
        self.stepper.given_finish_is_current().await;
        self.stepper.when_i_activate(Step::Building).await;
        self.stepper.then_building_is_current();
    }

    pub async fn keyboard_activation_selects_asterisk(&mut self) {
        self.stepper.given_building_is_current().await;
        self.stepper.when_i_activate(Step::Asterisk).await;
        self.stepper.then_asterisk_is_current();
    }

    pub async fn keyboard_activation_selects_center_second(&mut self) {
        self.stepper.given_asterisk_is_current().await;
        self.stepper.when_i_activate(Step::CenterSecond).await;
        self.stepper.then_center_second_is_current();
    }

    pub async fn reset_restores_the_default_choices(&mut self) {
        self.stepper.given_center_second_is_current().await;
        self.stepper.when_i_reset().await;
        self.stepper.then_default_choices_are_current();
    }

    pub async fn vertical_and_centered_examples_show_descriptions(&mut self) {
        self.stepper.given_step_two_is_current().await;
        self.stepper.when_i_read_descriptions().await;
        self.stepper
            .then_the_vertical_and_centered_examples_show_descriptions();
    }

    pub async fn extra_small_preserves_the_choices(&mut self) {
        self.stepper
            .given_the_previous_sizes_preserve_step_three(Size::ExtraSmall)
            .await;
        self.stepper.when_i_select_size(Size::ExtraSmall).await;
        self.stepper
            .then_the_size_changes_without_changing_choices();
    }

    pub async fn small_preserves_the_choices(&mut self) {
        self.stepper
            .given_the_previous_sizes_preserve_step_three(Size::Small)
            .await;
        self.stepper.when_i_select_size(Size::Small).await;
        self.stepper
            .then_the_size_changes_without_changing_choices();
    }

    pub async fn large_preserves_the_choices(&mut self) {
        self.stepper
            .given_the_previous_sizes_preserve_step_three(Size::Large)
            .await;
        self.stepper.when_i_select_size(Size::Large).await;
        self.stepper
            .then_the_size_changes_without_changing_choices();
    }

    pub async fn returning_to_medium_preserves_the_choices(&mut self) {
        self.stepper
            .given_the_previous_sizes_preserve_step_three(Size::Medium)
            .await;
        self.stepper.when_i_select_size(Size::Medium).await;
        self.stepper
            .then_the_size_changes_without_changing_choices();
    }
}
