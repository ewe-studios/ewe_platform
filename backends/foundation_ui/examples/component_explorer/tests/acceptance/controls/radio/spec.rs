//! Read and change choices in the Radio examples.

use super::{
    dsl::{RadioDsl, BILLING, KEYBOARD, SIZES},
    protocol::{Choice, Control, Focus, RadioPanel},
};

pub(super) struct RadioSpec<'a, D> {
    steps: RadioDsl<'a, D>,
}

impl<'a, D: RadioPanel> RadioSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            steps: RadioDsl::new(panel),
        }
    }

    pub(super) async fn descriptions_explain_delivery_options(&mut self) {
        self.steps.given_the_detail_is_open().await;
        let descriptions = self.steps.when_i_read_the_descriptions().await;
        RadioDsl::<D>::then_the_descriptions_explain_each_delivery_option(&descriptions);
    }

    pub(super) async fn express_replaces_standard_and_keeps_billing(&mut self) {
        self.steps.given_the_detail_is_open().await;
        let groups = self.steps.when_i_click(Choice::Express).await;
        RadioDsl::<D>::then_the_groups_show(&groups, Choice::Express, Choice::Yearly);
    }

    pub(super) async fn clicking_pickup_keeps_express_and_billing(&mut self) {
        self.steps
            .given_detail_with_choices(Choice::Express, Choice::Yearly)
            .await;
        let groups = self.steps.when_i_click(Choice::Pickup).await;
        RadioDsl::<D>::then_the_groups_show(&groups, Choice::Express, Choice::Yearly);
    }

    pub(super) async fn pickup_rejects_keyboard_activation(&mut self) {
        self.steps.given_pickup_was_clicked().await;
        let (activated, groups) = self
            .steps
            .when_i_activate_detail_control(Control::Choice(Choice::Pickup))
            .await;
        RadioDsl::<D>::then_pickup_rejects_keyboard_activation(activated);
        RadioDsl::<D>::then_the_groups_show(&groups, Choice::Express, Choice::Yearly);
    }

    pub(super) async fn changing_billing_keeps_express(&mut self, index: usize) {
        let (current, next) = BILLING[index];
        self.steps
            .given_detail_with_choices(Choice::Express, current)
            .await;
        let groups = self.steps.when_i_click(next).await;
        RadioDsl::<D>::then_the_groups_show(&groups, Choice::Express, next);
    }

    pub(super) async fn standard_replaces_express_and_keeps_billing(&mut self) {
        self.steps
            .given_detail_with_choices(Choice::Express, Choice::Yearly)
            .await;
        let groups = self.steps.when_i_click(Choice::Standard).await;
        RadioDsl::<D>::then_the_groups_show(&groups, Choice::Standard, Choice::Yearly);
    }

    pub(super) async fn keyboard_moves_focus_to_the_next_choice(&mut self, index: usize) {
        self.steps.given_keyboard_path(&KEYBOARD[..index]).await;
        let (key, choice) = KEYBOARD[index];
        let focus = self.steps.when_i_press(key).await;
        RadioDsl::<D>::then_focus_is(focus, Focus::Choice(choice));
    }

    pub(super) async fn up_skips_pickup_and_keeps_the_billing_choice(&mut self) {
        let (prior, last) = KEYBOARD.split_at(KEYBOARD.len() - 1);
        self.steps.given_keyboard_path(prior).await;
        let (key, choice) = last[0];
        let (focus, groups) = self.steps.when_i_press_and_read_both_groups(key).await;
        RadioDsl::<D>::then_focus_is(focus, Focus::Choice(choice));
        RadioDsl::<D>::then_the_groups_show(&groups, Choice::Express, Choice::Lifetime);
    }

    pub(super) async fn changing_size_preserves_both_choices(&mut self, index: usize) {
        self.steps.given_size_examples(&SIZES[..index]).await;
        let size = SIZES[index];
        let (activated, selected, groups) = self.steps.when_i_choose_size(size).await;
        RadioDsl::<D>::then_activation_succeeds(activated, Control::Size(size));
        RadioDsl::<D>::then_size_is_selected(selected, size);
        RadioDsl::<D>::then_the_groups_show(&groups, Choice::Express, Choice::Monthly);
    }

    pub(super) async fn the_two_groups_follow_their_orientations(&mut self) {
        self.steps
            .given_both_choices_at_the_comparison_viewport()
            .await;
        let layout = self.steps.when_i_compare_the_groups().await;
        RadioDsl::<D>::then_the_options_follow_the_group_orientations(&layout);
    }

    pub(super) async fn the_billing_choices_fit_in_the_panel(&mut self) {
        self.steps
            .given_both_choices_at_the_comparison_viewport()
            .await;
        let layout = self.steps.when_i_compare_the_groups().await;
        RadioDsl::<D>::then_billing_fits_in_the_panel(&layout);
    }

    pub(super) async fn opening_detail_keeps_the_preview_choice(&mut self) {
        self.steps.given_the_preview_has_express_selected().await;
        let (activated, groups) = self
            .steps
            .when_i_activate_detail_control(Control::Card)
            .await;
        RadioDsl::<D>::then_activation_succeeds(activated, Control::Card);
        RadioDsl::<D>::then_the_groups_show(&groups, Choice::Express, Choice::Yearly);
    }

    pub(super) async fn going_back_keeps_express_and_restores_card_focus(&mut self) {
        self.steps.given_both_choices_changed_in_detail().await;
        let (activated, preview) = self.steps.when_i_go_back().await;
        RadioDsl::<D>::then_activation_succeeds(activated, Control::Back);
        RadioDsl::<D>::then_the_preview_keeps_express_and_card_focus(&preview);
    }

    pub(super) async fn reopening_detail_keeps_both_choices(&mut self) {
        self.steps.given_i_returned_to_the_preview().await;
        let (activated, groups) = self
            .steps
            .when_i_activate_detail_control(Control::Card)
            .await;
        RadioDsl::<D>::then_activation_succeeds(activated, Control::Card);
        RadioDsl::<D>::then_the_groups_show(&groups, Choice::Express, Choice::Monthly);
    }

    pub(super) async fn reset_restores_both_defaults(&mut self) {
        self.steps.given_i_reopened_detail().await;
        let (activated, groups) = self
            .steps
            .when_i_activate_detail_control(Control::Reset)
            .await;
        RadioDsl::<D>::then_activation_succeeds(activated, Control::Reset);
        RadioDsl::<D>::then_the_groups_show(&groups, Choice::Standard, Choice::Yearly);
    }

    pub(super) async fn headings_and_descriptions_match_radio_cards(&mut self) {
        self.steps.given_the_detail_is_open().await;
        let copy = self.steps.when_i_read_the_section_copy().await;
        RadioDsl::<D>::then_section_copy_matches(&copy);
    }

    pub(super) async fn reset_in_detail_restores_both_defaults(&mut self) {
        self.steps.given_detail_selections_changed().await;
        let (activated, groups) = self
            .steps
            .when_i_activate_detail_control(Control::Reset)
            .await;
        RadioDsl::<D>::then_activation_succeeds(activated, Control::Reset);
        RadioDsl::<D>::then_the_groups_show(&groups, Choice::Standard, Choice::Yearly);
    }
}
