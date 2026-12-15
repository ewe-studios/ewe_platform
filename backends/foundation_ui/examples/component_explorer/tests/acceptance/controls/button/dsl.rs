use super::protocol::{ButtonPanel, Control};

pub(super) struct ButtonDsl<'a, D> {
    panel: &'a mut D,
}

impl<'a, D: ButtonPanel> ButtonDsl<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self { panel }
    }

    pub(super) async fn given_save_has_not_started(&mut self) {
        self.then_the_accepted_count_is(0).await;
    }

    pub(super) async fn given_locked_and_finish_have_rejected_input(&mut self) {
        self.given_save_has_not_started().await;
        let locked_accepted = self.panel.press_enter(Control::Locked).await;
        self.then_enter_is_rejected(locked_accepted);
        let finish_accepted = self.panel.press_enter(Control::Finish).await;
        self.then_enter_is_rejected(finish_accepted);
        self.panel.click(Control::Locked).await;
        self.then_the_accepted_count_is(0).await;
    }

    pub(super) async fn given_save_is_in_progress(&mut self) {
        self.given_save_has_not_started().await;
        assert!(self.panel.press_enter(Control::Save).await);
        self.then_the_accepted_count_is(1).await;
        self.then_save_is_in_progress().await;
    }

    pub(super) async fn given_save_rejected_a_second_activation(&mut self) {
        self.given_save_is_in_progress().await;
        let accepted = self.panel.press_enter(Control::Save).await;
        self.then_enter_is_rejected(accepted);
        self.then_the_accepted_count_is(1).await;
        self.then_save_is_in_progress().await;
    }

    pub(super) async fn given_save_has_completed(&mut self) {
        self.given_save_rejected_a_second_activation().await;
        self.panel.click(Control::Finish).await;
        self.then_the_accepted_count_is(2).await;
        self.then_no_save_is_in_progress().await;
    }

    pub(super) async fn when_i_press_enter_on(&mut self, control: Control) -> bool {
        self.panel.press_enter(control).await
    }

    pub(super) async fn when_i_click(&mut self, control: Control) {
        self.panel.click(control).await;
    }

    pub(super) fn then_enter_is_rejected(&self, accepted: bool) {
        assert!(!accepted, "Reject the Enter activation");
    }

    pub(super) fn then_enter_is_accepted(&self, accepted: bool) {
        assert!(accepted, "Accept the Enter activation");
    }

    pub(super) async fn then_the_accepted_count_is(&mut self, count: usize) {
        let expected = format!("Accepted activations: {count}");
        assert_eq!(
            self.panel.save_state().await.count_text.as_deref(),
            Some(expected.as_str())
        );
    }

    pub(super) async fn then_save_is_in_progress(&mut self) {
        assert_eq!(
            self.panel.save_state().await.status.as_deref(),
            Some("Save in progress. Activate Finish save to complete.")
        );
    }

    pub(super) async fn then_no_save_is_in_progress(&mut self) {
        assert_eq!(
            self.panel.save_state().await.status.as_deref(),
            Some("No save is in progress.")
        );
    }
}
