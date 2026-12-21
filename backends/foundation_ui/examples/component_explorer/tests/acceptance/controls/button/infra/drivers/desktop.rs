use super::super::super::protocol::{ButtonPanel, PressState};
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
    fn focus_press_me(&mut self) -> impl Future<Output = bool> {
        ready(self.desktop.focus_named(PRESS))
    }

    fn hold(&mut self) -> impl Future<Output = ()> {
        let point = self.desktop.named_bounds(PRESS).unwrap().center();
        assert!(self
            .desktop
            .named_bounds("panel-detail-scroll")
            .unwrap()
            .contains(&point));
        self.desktop.pointer_press(point);
        self.held = Some(point);
        self.desktop.redraw();
        ready(())
    }

    fn release(&mut self) -> impl Future<Output = ()> {
        self.desktop
            .pointer_release(self.held.take().expect("Press first"));
        self.desktop.redraw();
        ready(())
    }

    fn state(&mut self) -> impl Future<Output = PressState> {
        let bounds = self.desktop.named_bounds(PRESS).unwrap();
        let center = bounds.center();
        let unexpected = [
            "button-demo-last-action",
            "button-demo-activation-count",
            "button-status",
            "button-save",
            "button-demo-reset",
        ]
        .into_iter()
        .filter(|name| self.desktop.named_bounds(name).is_some())
        .collect();
        ready(PressState {
            title: self.desktop.named_text("panel-title").unwrap(),
            label: self.desktop.named_text(PRESS).unwrap(),
            center: (center.x.into(), center.y.into()),
            size: (bounds.size.width.into(), bounds.size.height.into()),
            unexpected,
        })
    }
}

use std::future::{ready, Future};
