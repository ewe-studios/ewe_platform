use super::super::super::protocol::{ButtonPanel, Control, SaveState};
use crate::simulated_button::{click, open};
use foundation_ui_native::desktop::HeadlessDesktop;
use std::future::{ready, Future};

pub(crate) struct SimulatedButton(DesktopButton);

pub(crate) struct DesktopButton(HeadlessDesktop);

impl SimulatedButton {
    pub(crate) async fn setup(server: bool, width: f32) -> Self {
        Self(DesktopButton(open(server, width).await))
    }

    pub(crate) fn driver(&mut self) -> &mut DesktopButton {
        &mut self.0
    }
}

impl ButtonPanel for DesktopButton {
    fn press_enter(&mut self, control: Control) -> impl Future<Output = bool> {
        let accepted = self.0.enter_named(name(control));
        self.0.redraw();
        ready(accepted)
    }

    async fn click(&mut self, control: Control) {
        click(&mut self.0, name(control));
    }

    fn save_state(&mut self) -> impl Future<Output = SaveState> {
        ready(SaveState {
            count_text: self.0.named_text("button-activation-count"),
            status: self.0.named_text("button-status"),
        })
    }
}

fn name(control: Control) -> &'static str {
    match control {
        Control::Locked => "button-locked",
        Control::Save => "button-save",
        Control::Finish => "button-finish",
    }
}
