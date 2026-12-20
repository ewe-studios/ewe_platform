use super::{
    dsl::ButtonDsl,
    protocol::{ButtonPanel, Control},
};

pub(super) struct ButtonSpec<'a, D> {
    button: ButtonDsl<'a, D>,
}

impl<'a, D: ButtonPanel> ButtonSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            button: ButtonDsl::new(panel),
        }
    }

    pub(super) async fn locked_rejects_enter(&mut self) {
        self.button.given_save_has_not_started().await;
        let accepted = self.button.when_i_press_enter_on(Control::Locked).await;
        ButtonDsl::<D>::then_enter_is_rejected(accepted);
        self.button.then_the_accepted_count_is(0).await;
    }

    pub(super) async fn locked_rejects_click(&mut self) {
        self.button.given_save_has_not_started().await;
        self.button.when_i_click(Control::Locked).await;
        self.button.then_the_accepted_count_is(0).await;
    }

    pub(super) async fn finish_rejects_enter_before_save(&mut self) {
        self.button.given_save_has_not_started().await;
        let accepted = self.button.when_i_press_enter_on(Control::Finish).await;
        ButtonDsl::<D>::then_enter_is_rejected(accepted);
        self.button.then_the_accepted_count_is(0).await;
    }

    pub(super) async fn finish_rejects_click_before_save(&mut self) {
        self.button
            .given_locked_and_finish_have_rejected_input()
            .await;
        self.button.when_i_click(Control::Finish).await;
        self.button.then_the_accepted_count_is(0).await;
    }

    pub(super) async fn save_accepts_enter_once(&mut self) {
        self.button.given_save_has_not_started().await;
        let accepted = self.button.when_i_press_enter_on(Control::Save).await;
        ButtonDsl::<D>::then_enter_is_accepted(accepted);
        self.button.then_the_accepted_count_is(1).await;
        self.button.then_save_is_in_progress().await;
    }

    pub(super) async fn busy_save_rejects_a_second_enter(&mut self) {
        self.button.given_save_is_in_progress().await;
        let accepted = self.button.when_i_press_enter_on(Control::Save).await;
        ButtonDsl::<D>::then_enter_is_rejected(accepted);
        self.button.then_the_accepted_count_is(1).await;
        self.button.then_save_is_in_progress().await;
    }

    pub(super) async fn finish_completes_pending_save(&mut self) {
        self.button.given_save_rejected_a_second_activation().await;
        self.button.when_i_click(Control::Finish).await;
        self.button.then_the_accepted_count_is(2).await;
        self.button.then_no_save_is_in_progress().await;
    }

    pub(super) async fn finish_rejects_enter_after_completion(&mut self) {
        self.button.given_save_has_completed().await;
        let accepted = self.button.when_i_press_enter_on(Control::Finish).await;
        ButtonDsl::<D>::then_enter_is_rejected(accepted);
        self.button.then_the_accepted_count_is(2).await;
    }
}
