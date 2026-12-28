use super::protocol::{ButtonPanel, PressState};

pub(super) struct ButtonDsl<'a, D> {
    panel: &'a mut D,
}

impl<'a, D: ButtonPanel> ButtonDsl<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self { panel }
    }

    pub(super) fn given_press_me_has_focus(&mut self) -> PressState {
        assert_eq!(self.panel.surface_error(), None);
        assert!(self.panel.focus_press_me());
        let state = self.panel.state();
        assert_eq!(state.title, "Button");
        assert_eq!(state.label, "Press me");
        assert!(state.size.0 > 0. && state.size.1 > 0.);
        assert!(state.in_view, "Press me must be reachable");
        state
    }

    pub(super) fn when_held(&mut self) {
        self.panel.hold();
    }
    pub(super) fn when_released(&mut self) {
        self.panel.release();
    }

    pub(super) fn then_the_control_stays_in_place(&mut self, initial: &PressState) {
        let current = self.panel.state();
        assert_eq!(current.label, initial.label);
        assert_eq!(current.title, initial.title);
        assert_eq!(current.center, initial.center);
        assert_eq!(current.size, initial.size);
        assert!(!current.receipts.last_action, "No last-action receipt");
        assert!(!current.receipts.activation_count, "No activation count");
        assert!(!current.receipts.status, "No status message");
        assert!(!current.save, "No Save control");
        assert!(!current.reset, "No Reset control");
    }
}
