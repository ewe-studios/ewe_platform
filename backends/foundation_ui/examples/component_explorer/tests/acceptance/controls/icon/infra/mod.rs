//! Drive the `Icon` gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{IconPanel, Input, Rect};

pub(super) struct SimulatedIcon<const SERVER: bool>(DesktopIcon);

pub(super) struct DesktopIcon {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedIcon<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopIcon { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopIcon {
        &mut self.0
    }
}

impl IconPanel for DesktopIcon {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenIcon => self.app.enter_named("Icon"),
            Input::Click(name) => self.app.enter_named(name),
            Input::FocusAndPressKey(name, key) => {
                if self.app.focus_named(name) {
                    self.app.press_key(key);
                    true
                } else {
                    false
                }
            }
            Input::PressKey(key) => {
                self.app.press_key(key);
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

    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.image_source(name))
    }

    fn color(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.named_text_color(name))
    }

    fn mark_points(
        &mut self,
        plot: &str,
        mark: &str,
    ) -> impl Future<Output = Option<Vec<[f32; 2]>>> {
        ready(self.app.plot_mark_points(plot, mark).map(|pts| {
            pts.into_iter()
                .map(|p| [f32::from(p.x), f32::from(p.y)])
                .collect()
        }))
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
