use super::{dsl::ButtonDsl, protocol::ButtonPanel};

pub(super) struct ButtonSpec<'a, D> {
    button: ButtonDsl<'a, D>,
}

impl<'a, D: ButtonPanel> ButtonSpec<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self {
            button: ButtonDsl::new(panel),
        }
    }

    pub(super) fn holding_preserves_the_label_and_target(&mut self) {
        let initial = self.button.given_press_me_has_focus();
        self.button.when_held();
        self.button.then_the_control_stays_in_place(&initial);
    }

    pub(super) fn release_keeps_the_story_without_a_receipt(&mut self) {
        let initial = self.button.given_press_me_has_focus();
        self.button.when_held();
        self.button.when_released();
        self.button.then_the_control_stays_in_place(&initial);
    }
}
