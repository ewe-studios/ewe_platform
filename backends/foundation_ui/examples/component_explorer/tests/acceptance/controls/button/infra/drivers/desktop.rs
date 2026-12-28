use super::super::super::protocol::{ButtonPanel, PressState, Receipts};
use crate::simulated_button::open;
use foundation_ui_native::desktop::HeadlessDesktop;

const PRESS: &str = "custom-pressed-style";

pub(crate) struct SimulatedButton(DesktopButton);
pub(crate) struct DesktopButton {
    desktop: HeadlessDesktop,
    held: Option<gpui::Point<gpui::Pixels>>,
}

impl SimulatedButton {
    pub(crate) async fn setup(server: bool, width: f32) -> Self {
        Self(DesktopButton {
            desktop: open(server, width).await,
            held: None,
        })
    }
    pub(crate) fn driver(&mut self) -> &mut DesktopButton {
        &mut self.0
    }
}

impl ButtonPanel for DesktopButton {
    fn surface_error(&self) -> Option<String> {
        self.desktop.surface_error()
    }

    fn focus_press_me(&mut self) -> bool {
        self.desktop.focus_named(PRESS)
    }

    fn hold(&mut self) {
        let point = self
            .desktop
            .named_bounds(PRESS)
            .expect("Measure Press me")
            .center();
        self.desktop.pointer_press(point);
        self.held = Some(point);
        self.desktop.redraw();
    }

    fn release(&mut self) {
        self.desktop
            .pointer_release(self.held.take().expect("Press first"));
        self.desktop.redraw();
    }

    fn state(&mut self) -> PressState {
        let bounds = self.desktop.named_bounds(PRESS).expect("Measure Press me");
        let center = bounds.center();

        PressState {
            title: self
                .desktop
                .named_text("panel-title")
                .expect("Read the title"),
            label: self.desktop.named_text(PRESS).expect("Read the face"),
            center: (center.x.into(), center.y.into()),
            size: (bounds.size.width.into(), bounds.size.height.into()),
            in_view: self
                .desktop
                .named_bounds("panel-detail-scroll")
                .is_some_and(|viewport| viewport.contains(&center)),
            receipts: Receipts {
                last_action: self
                    .desktop
                    .named_bounds("button-demo-last-action")
                    .is_some(),
                activation_count: self
                    .desktop
                    .named_bounds("button-demo-activation-count")
                    .is_some(),
                status: self.desktop.named_bounds("button-status").is_some(),
            },
            save: self.desktop.named_bounds("button-save").is_some(),
            reset: self.desktop.named_bounds("button-demo-reset").is_some(),
        }
    }
}
