//! Drive the Resizable gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{Input, Rect, ResizablePanel};

pub(super) struct SimulatedResizable<const SERVER: bool>(DesktopResizable);

pub(super) struct DesktopResizable {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedResizable<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(2500.)));
        Self(DesktopResizable { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopResizable {
        &mut self.0
    }
}

impl ResizablePanel for DesktopResizable {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenResizable => self.app.enter_named("Resizable"),
            Input::Enter(name) => self.app.enter_named(name),
            Input::DragDivider { name, dx, dy } => {
                if let Some(bounds) = self.app.named_bounds(name) {
                    let start = bounds.center();
                    let mid = gpui::point(start.x + px(dx * 0.5), start.y + px(dy * 0.5));
                    let end = gpui::point(start.x + px(dx), start.y + px(dy));
                    self.app.pointer_press(start);
                    self.app.pointer_drag(mid);
                    self.app.pointer_drag(end);
                    self.app.pointer_release(end);
                    true
                } else {
                    false
                }
            }
            Input::HoverPoint(x, y) => {
                self.app.pointer_hover(gpui::point(px(x), px(y)));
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

    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>> {
        ready(self.app.named_bounds(name).map(|b| Rect {
            left: f32::from(b.left()),
            top: f32::from(b.top()),
            width: f32::from(b.size.width),
            height: f32::from(b.size.height),
        }))
    }

    fn painted_quads(&mut self) -> impl Future<Output = Vec<Rect>> {
        let scale = self.app.scale_factor();
        ready(
            self.app
                .painted_quads()
                .into_iter()
                .filter(|quad| !quad.background.is_transparent())
                .map(|quad| Rect {
                    left: quad.bounds.left().0 / scale,
                    top: quad.bounds.top().0 / scale,
                    width: quad.bounds.size.width.0 / scale,
                    height: quad.bounds.size.height.0 / scale,
                })
                .collect(),
        )
    }
}
