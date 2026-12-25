//! Drive the `Shell` gallery through `HeadlessDesktop` in local and signed server modes.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{Input, Rect, ShellPanel};

pub(super) struct SimulatedShell<const SERVER: bool>(DesktopShell);

pub(super) struct DesktopShell {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedShell<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1600.)));
        Self(DesktopShell { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopShell {
        &mut self.0
    }
}

impl ShellPanel for DesktopShell {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenShell => self.app.enter_named("Shell"),
            Input::Click(name) => self.app.enter_named(name),
            Input::AdvanceMs(ms) => {
                self.app.advance_animation(Duration::from_millis(ms));
                true
            }
            Input::AdvanceSteps(count, step_ms) => {
                for _ in 0..count {
                    self.app.advance_animation(Duration::from_millis(step_ms));
                }
                true
            }
        };
        self.app.redraw();
        ready(ok)
    }

    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(
            self.app
                .named_text(name)
                .or_else(|| self.app.hidden_text(name)),
        )
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.app.named_bounds(name).is_some())
    }

    fn enabled(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.app.named_enabled(name))
    }

    fn selected(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.app.selected_flag(name))
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        ready(self.app.named_bounds(name).map(|b| Rect {
            left: f32::from(b.left()),
            top: f32::from(b.top()),
            width: f32::from(b.size.width),
            height: f32::from(b.size.height),
        }))
    }

    fn text_color(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.named_text_color(name))
    }
}
