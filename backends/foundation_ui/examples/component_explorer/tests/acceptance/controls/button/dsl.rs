use super::protocol::{ButtonPanel, PressState};

pub(super) struct ButtonDsl<'a, D> {
    panel: &'a mut D,
}

impl<'a, D: ButtonPanel> ButtonDsl<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self { panel }
    }

    pub(super) async fn given_press_me_has_focus(&mut self) -> PressState {
        assert!(self.panel.focus_press_me().await);
        let state = self.panel.state().await;
        assert_eq!(state.title, "Button");
        assert_eq!(state.label, "Press me");
        assert!(state.size.0 > 0. && state.size.1 > 0.);
        state
    }

    pub(super) async fn when_held(&mut self) {
        self.panel.hold().await;
    }
    pub(super) async fn when_released(&mut self) {
        self.panel.release().await;
    }

    pub(super) async fn then_the_control_stays_in_place(&mut self, initial: &PressState) {
        let current = self.panel.state().await;
        assert_eq!(current.label, initial.label);
        assert_eq!(current.title, initial.title);
        assert_eq!(current.center, initial.center);
        assert_eq!(current.size, initial.size);
        assert!(
            current.unexpected.is_empty(),
            "Unexpected controls or receipts: {:?}",
            current.unexpected
        );
    }
}
