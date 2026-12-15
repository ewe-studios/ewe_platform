use super::protocol::{Action, Choices, Direction, Outcome, Size, Step, StepperPanel};

const DEFAULT_CHOICES: [usize; 4] = [1, 0, 2, 0];
const CHANGED_CHOICES: [usize; 4] = [0, 1, 3, 2];
const DISABLED_ATTEMPTS: [Step; 4] = [Step::Second, Step::Order, Step::Folder, Step::CenterFirst];
const SIZES: [Size; 4] = [Size::ExtraSmall, Size::Small, Size::Medium, Size::Large];

pub(super) struct StepperDsl<'a, D> {
    panel: &'a mut D,
    outcome: Option<Outcome>,
    descriptions: Option<[Vec<Option<String>>; 2]>,
}

impl<'a, D: StepperPanel> StepperDsl<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            panel,
            outcome: None,
            descriptions: None,
        }
    }

    pub(super) async fn given_step_two_is_current(&mut self) {
        assert_eq!(self.panel.title().await.as_deref(), Some("Stepper"));
        check_choices(&self.panel.choices().await, DEFAULT_CHOICES, false);
    }

    pub(super) async fn given_step_three_is_current(&mut self) {
        self.given_step_two_is_current().await;
        self.when_i_click(Step::Third).await;
        self.then_third_is_current();
    }

    pub(super) async fn given_the_first_example_is_vertical(&mut self) {
        self.given_step_two_returns_to_current().await;
        self.when_i_change_direction().await;
        self.then_the_example_is_vertical();
    }

    pub(super) async fn given_step_one_is_current_in_the_vertical_example(&mut self) {
        self.given_the_first_example_is_vertical().await;
        self.when_i_activate(Step::First).await;
        self.then_first_is_current();
    }

    pub(super) async fn given_step_one_is_current_in_the_horizontal_example(&mut self) {
        self.given_step_one_is_current_in_the_vertical_example()
            .await;
        self.when_i_change_direction().await;
        self.then_the_example_is_horizontal();
    }

    pub(super) async fn given_shipping_is_current(&mut self) {
        self.given_step_one_is_current_in_the_horizontal_example()
            .await;
        self.when_i_click(Step::Shipping).await;
        self.then_shipping_is_current();
    }

    pub(super) async fn given_check_is_current(&mut self) {
        self.given_shipping_is_current().await;
        self.when_i_click(Step::Check).await;
        self.then_check_is_current();
    }

    pub(super) async fn given_each_example_has_a_new_choice(&mut self) {
        self.given_check_is_current().await;
        self.when_i_click(Step::CenterThird).await;
        self.then_center_third_is_current();
    }

    pub(super) async fn given_the_examples_are_disabled(&mut self) {
        self.given_each_example_has_a_new_choice().await;
        self.when_i_toggle_disabled().await;
        self.then_the_examples_are_disabled();
    }

    pub(super) async fn given_the_prior_disabled_inputs_were_rejected(
        &mut self,
        next: Option<Step>,
    ) {
        self.given_the_examples_are_disabled().await;
        for step in DISABLED_ATTEMPTS
            .into_iter()
            .take_while(|step| Some(*step) != next)
        {
            self.when_i_click(step).await;
            self.then_the_pointer_preserves_the_disabled_choices();
            self.when_i_activate(step).await;
            self.then_keyboard_activation_is_rejected();
        }
    }

    pub(super) async fn given_the_pointer_input_was_rejected(&mut self, step: Step) {
        self.given_the_prior_disabled_inputs_were_rejected(Some(step))
            .await;
        self.when_i_click(step).await;
        self.then_the_pointer_preserves_the_disabled_choices();
    }

    pub(super) async fn given_the_examples_are_enabled_again(&mut self) {
        self.given_the_prior_disabled_inputs_were_rejected(None)
            .await;
        self.when_i_toggle_disabled().await;
        self.then_the_examples_are_enabled();
    }

    pub(super) async fn given_step_two_returns_to_current(&mut self) {
        self.given_step_three_is_current().await;
        self.when_i_activate(Step::Second).await;
        self.then_default_choices_are_current();
        assert_eq!(self.panel.direction().await, Some(Direction::Horizontal));
    }

    pub(super) async fn given_preview_is_current(&mut self) {
        self.given_the_examples_are_enabled_again().await;
        self.when_i_activate(Step::Preview).await;
        self.then_preview_is_current();
    }

    pub(super) async fn given_finish_is_current(&mut self) {
        self.given_preview_is_current().await;
        self.when_i_activate(Step::Finish).await;
        self.then_finish_is_current();
    }

    pub(super) async fn given_building_is_current(&mut self) {
        self.given_finish_is_current().await;
        self.when_i_activate(Step::Building).await;
        self.then_building_is_current();
    }

    pub(super) async fn given_asterisk_is_current(&mut self) {
        self.given_building_is_current().await;
        self.when_i_activate(Step::Asterisk).await;
        self.then_asterisk_is_current();
    }

    pub(super) async fn given_center_second_is_current(&mut self) {
        self.given_asterisk_is_current().await;
        self.when_i_activate(Step::CenterSecond).await;
        self.then_center_second_is_current();
    }

    pub(super) async fn given_the_previous_sizes_preserve_step_three(&mut self, next: Size) {
        self.given_step_three_is_current().await;
        assert_eq!(
            self.panel.size_selected(Size::Medium).await,
            Some(true),
            "Start at Medium"
        );
        for size in SIZES.into_iter().take_while(|size| *size != next) {
            self.when_i_select_size(size).await;
            self.then_the_size_changes_without_changing_choices();
        }
    }

    pub(super) async fn when_i_click(&mut self, step: Step) {
        self.act(Action::Click(step)).await;
    }

    pub(super) async fn when_i_activate(&mut self, step: Step) {
        self.act(Action::Activate(step)).await;
    }

    pub(super) async fn when_i_change_direction(&mut self) {
        self.act(Action::ChangeDirection).await;
    }

    pub(super) async fn when_i_toggle_disabled(&mut self) {
        self.act(Action::ToggleDisabled).await;
    }

    pub(super) async fn when_i_reset(&mut self) {
        self.act(Action::Reset).await;
    }

    pub(super) async fn when_i_select_size(&mut self, size: Size) {
        self.act(Action::SelectSize(size)).await;
    }

    pub(super) async fn when_i_read_descriptions(&mut self) {
        self.descriptions = Some(self.panel.descriptions().await);
    }

    pub(super) fn then_the_vertical_and_centered_examples_show_descriptions(&self) {
        let descriptions = self.descriptions.as_ref().expect("Read descriptions first");
        for (actual, expected) in descriptions.iter().zip([
            &[
                "Description for step 1.",
                "Description for step 2.",
                "Description for step 3.",
                "Description for step 4.",
            ][..],
            &["Desc for step 1.", "Desc for step 2.", "Desc for step 3."],
        ]) {
            assert_eq!(actual.len(), expected.len(), "Read each description");
            for (text, expected) in actual.iter().zip(expected) {
                assert_eq!(
                    text.as_deref(),
                    Some(*expected),
                    "Show the step description"
                );
            }
        }
    }

    pub(super) fn then_third_is_current(&self) {
        self.check_click([2, 0, 2, 0], false);
    }

    pub(super) fn then_first_is_current(&self) {
        self.check_activation([0, 0, 2, 0], false);
    }

    pub(super) fn then_shipping_is_current(&self) {
        self.check_click([0, 1, 2, 0], false);
    }

    pub(super) fn then_check_is_current(&self) {
        self.check_click([0, 1, 3, 0], false);
    }

    pub(super) fn then_center_third_is_current(&self) {
        self.check_click(CHANGED_CHOICES, false);
    }

    pub(super) fn then_default_choices_are_current(&self) {
        self.check_activation(DEFAULT_CHOICES, false);
    }

    pub(super) fn then_the_example_is_vertical(&self) {
        self.check_activation(DEFAULT_CHOICES, false);
        assert_eq!(
            self.outcome().direction,
            Some(Direction::Vertical),
            "Show the steps vertically"
        );
    }

    pub(super) fn then_the_example_is_horizontal(&self) {
        self.check_activation([0, 0, 2, 0], false);
        assert_eq!(
            self.outcome().direction,
            Some(Direction::Horizontal),
            "Show the steps horizontally"
        );
    }

    pub(super) fn then_the_examples_are_disabled(&self) {
        self.check_activation(CHANGED_CHOICES, true);
    }

    pub(super) fn then_the_examples_are_enabled(&self) {
        self.check_activation(CHANGED_CHOICES, false);
    }

    pub(super) fn then_the_pointer_preserves_the_disabled_choices(&self) {
        self.check_click(CHANGED_CHOICES, true);
    }

    pub(super) fn then_keyboard_activation_is_rejected(&self) {
        let outcome = self.outcome();
        assert_eq!(
            outcome.keyboard_activation,
            Some(false),
            "Reject keyboard activation"
        );
        check_choices(&outcome.choices, CHANGED_CHOICES, true);
    }

    pub(super) fn then_preview_is_current(&self) {
        self.check_activation([0, 2, 3, 2], false);
    }

    pub(super) fn then_finish_is_current(&self) {
        self.check_activation([0, 3, 3, 2], false);
    }

    pub(super) fn then_building_is_current(&self) {
        self.check_activation([0, 3, 0, 2], false);
    }

    pub(super) fn then_asterisk_is_current(&self) {
        self.check_activation([0, 3, 1, 2], false);
    }

    pub(super) fn then_center_second_is_current(&self) {
        self.check_activation([0, 3, 1, 1], false);
    }

    pub(super) fn then_the_size_changes_without_changing_choices(&self) {
        self.check_activation([2, 0, 2, 0], false);
        assert_eq!(
            self.outcome().size_selected,
            Some(true),
            "Select the requested size"
        );
    }

    async fn act(&mut self, action: Action) {
        self.outcome = Some(self.panel.act(action).await);
    }

    fn outcome(&self) -> &Outcome {
        self.outcome.as_ref().expect("Perform the action first")
    }

    fn check_activation(&self, current: [usize; 4], disabled: bool) {
        let outcome = self.outcome();
        assert_eq!(
            outcome.keyboard_activation,
            Some(true),
            "Activate the requested control"
        );
        assert_eq!(outcome.surface_error, None, "Update the Stepper panel");
        check_choices(&outcome.choices, current, disabled);
    }

    fn check_click(&self, current: [usize; 4], disabled: bool) {
        let outcome = self.outcome();
        assert_eq!(outcome.surface_error, None, "Update the Stepper panel");
        check_choices(&outcome.choices, current, disabled);
    }
}

fn check_choices(choices: &Choices, current: [usize; 4], disabled: bool) {
    for (group_index, (group, selected)) in choices.groups.iter().zip(current).enumerate() {
        assert_eq!(group.len(), [3, 4, 4, 3][group_index], "Read each step");
        for (index, mark) in group.iter().enumerate() {
            let group = group_index + 1;
            let step = index + 1;
            assert_eq!(
                mark.current,
                Some(index == selected),
                "Read current state for group {group}, step {step}"
            );
            assert_eq!(
                mark.disabled,
                Some(disabled),
                "Read disabled state for group {group}, step {step}"
            );
        }
    }
}
