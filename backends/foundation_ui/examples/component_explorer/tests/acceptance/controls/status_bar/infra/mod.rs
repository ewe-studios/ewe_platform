//! Drive the `StatusBar` gallery through `HeadlessDesktop` in local and signed server modes.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{Input, Rect, StatusBarPanel};

pub(super) struct SimulatedStatusBar<const SERVER: bool>(DesktopStatusBar);

pub(super) struct DesktopStatusBar {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedStatusBar<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopStatusBar { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopStatusBar {
        &mut self.0
    }
}

impl StatusBarPanel for DesktopStatusBar {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenStatusBar => self.app.enter_named("StatusBar"),
            Input::Click(name) => {
                if let Some(bounds) = self.app.named_bounds(name) {
                    let center = bounds.center();
                    self.app.pointer_press(center);
                    self.app.pointer_release(center);
                    true
                } else {
                    false
                }
            }
            Input::Hover(name) => {
                if let Some(bounds) = self.app.named_bounds(name) {
                    self.app.pointer_hover(bounds.center());
                    self.app.advance_animation(Duration::from_secs(1));
                    true
                } else {
                    false
                }
            }
            Input::ToggleTheme => self.app.invoke_named("catalog-theme"),
            Input::Redraw => {
                self.app.redraw();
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

    fn value(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.named_value(name))
    }

    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.image_source(name))
    }

    fn has_node(&mut self, name: &str) -> impl Future<Output = bool> {
        ready(self.app.named_bounds(name).is_some())
    }

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        ready(self.app.named_bounds(name).map(|b| Rect {
            left: f32::from(b.left()),
            top: f32::from(b.top()),
            width: f32::from(b.size.width),
            height: f32::from(b.size.height),
        }))
    }
}
