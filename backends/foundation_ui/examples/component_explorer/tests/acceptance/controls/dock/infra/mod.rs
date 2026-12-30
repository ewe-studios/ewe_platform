//! Drive the Dock gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{DockPanel, DropTarget, Input, Rect};

pub(super) struct SimulatedDock<const SERVER: bool>(DesktopDock);

pub(super) struct DesktopDock {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedDock<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopDock { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopDock {
        &mut self.0
    }
}

impl DockPanel for DesktopDock {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let ok = match input {
            Input::OpenDock => self.app.enter_named("Dock"),
            Input::Enter(name) => self.app.enter_named(name),
            Input::DragPanelToGroup { tab, group, target } => {
                if let (Some(src), Some(dst)) =
                    (self.app.named_bounds(tab), self.app.named_bounds(group))
                {
                    let start = src.center();
                    let end = match target {
                        DropTarget::Center => dst.center(),
                        DropTarget::RightEdge => {
                            gpui::point(dst.right() - px(8.0), dst.center().y)
                        }
                    };
                    let nudge = gpui::point(start.x + px(12.0), start.y + px(4.0));
                    self.app.pointer_press(start);
                    self.app.pointer_drag(nudge);
                    self.app.pointer_drag(end);
                    self.app.pointer_release(end);
                    true
                } else {
                    false
                }
            }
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
            Input::ResizeWindow(w, h) => {
                self.app.resize(size(px(w), px(h)));
                true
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

    fn enabled(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(self.app.named_enabled(name))
    }

    fn checked(&mut self, name: &str) -> impl Future<Output = Option<bool>> {
        ready(
            self.app
                .selected_flag(name)
                .or_else(|| self.app.checked_flag(name)),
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

    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>> {
        ready(self.app.image_source(name))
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
