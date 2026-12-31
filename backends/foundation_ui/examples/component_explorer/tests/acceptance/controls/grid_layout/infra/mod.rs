//! Drive the `GridLayout` gallery through `HeadlessDesktop` in local and signed server modes.

use std::future::{ready, Future};

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::protocol::{GridLayoutPanel, Input, Rect};

pub(super) struct SimulatedGridLayout<const SERVER: bool>(DesktopGridLayout);

pub(super) struct DesktopGridLayout {
    app: HeadlessDesktop,
}

impl<const SERVER: bool> SimulatedGridLayout<SERVER> {
    pub(super) async fn setup() -> Self {
        let mut app = crate::explorer(SERVER).await;
        app.resize(size(px(1141.), px(1399.)));
        Self(DesktopGridLayout { app })
    }

    pub(super) fn driver(&mut self) -> &mut DesktopGridLayout {
        &mut self.0
    }
}

fn col_step(app: &HeadlessDesktop, canvas: &str, cols: usize) -> f32 {
    let bounds = app
        .named_bounds(canvas)
        .unwrap_or_else(|| panic!("Measure canvas {canvas}"));
    let width = f32::from(bounds.size.width);
    let gap = 12.0_f32;
    let count = f32::from(u16::try_from(cols).expect("Valid column count"));
    let col_w = (width - gap * (count - 1.0)) / count;
    col_w + gap
}

impl GridLayoutPanel for DesktopGridLayout {
    fn act(&mut self, input: Input) -> impl Future<Output = bool> {
        let row_step = 52.0_f32;
        let ok = match input {
            Input::OpenGridLayout => self.app.enter_named("GridLayout"),
            Input::Enter(name) => self.app.enter_named(name),
            Input::DragTile {
                canvas,
                cols,
                tile,
                dx_cols,
                dy_rows,
            } => {
                if let Some(bounds) = self.app.named_bounds(tile) {
                    let step_x = col_step(&self.app, canvas, cols);
                    let start = bounds.center();
                    let dx = dx_cols * step_x;
                    let dy = dy_rows * row_step;
                    let nudge = gpui::point(
                        start.x
                            + px(if dx.abs() > 1.0 {
                                dx.signum() * 6.0
                            } else {
                                0.0
                            }),
                        start.y
                            + px(if dy.abs() > 1.0 {
                                dy.signum() * 6.0
                            } else {
                                0.0
                            }),
                    );
                    let end = gpui::point(start.x + px(dx), start.y + px(dy));
                    self.app.pointer_press(start);
                    self.app.pointer_drag(nudge);
                    self.app.pointer_drag(end);
                    self.app.pointer_release(end);
                    true
                } else {
                    false
                }
            }
            Input::DragResize {
                canvas,
                cols,
                tile_resize,
                dx_cols,
                dy_rows,
            } => {
                if let Some(bounds) = self.app.named_bounds(tile_resize) {
                    let step_x = col_step(&self.app, canvas, cols);
                    let start = bounds.center();
                    let dx = dx_cols * step_x;
                    let dy = dy_rows * row_step;
                    let nudge = gpui::point(
                        start.x
                            + px(if dx.abs() > 1.0 {
                                dx.signum() * 6.0
                            } else {
                                0.0
                            }),
                        start.y
                            + px(if dy.abs() > 1.0 {
                                dy.signum() * 6.0
                            } else {
                                0.0
                            }),
                    );
                    let end = gpui::point(start.x + px(dx), start.y + px(dy));
                    self.app.pointer_press(start);
                    self.app.pointer_drag(nudge);
                    self.app.pointer_drag(end);
                    self.app.pointer_release(end);
                    true
                } else {
                    false
                }
            }
            Input::PressKey(key) => {
                self.app.press_key(key);
                true
            }
            Input::PressShiftKey(key) => {
                self.app.press_key(&format!("shift-{key}"));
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
}
