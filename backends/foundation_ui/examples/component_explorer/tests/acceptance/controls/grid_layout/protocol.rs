//! Define the `GridLayout` acceptance protocol and observations.

use std::future::Future;

#[derive(Clone, Copy, Debug)]
#[expect(
    dead_code,
    reason = "Rect preserves full layout geometry across drivers"
)]
pub(super) struct Rect {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) width: f32,
    pub(super) height: f32,
}

#[derive(Clone, Debug)]
pub(super) enum Input {
    OpenGridLayout,
    Enter(&'static str),
    DragTile {
        canvas: &'static str,
        cols: usize,
        tile: &'static str,
        dx_cols: f32,
        dy_rows: f32,
    },
    DragResize {
        canvas: &'static str,
        cols: usize,
        tile_resize: &'static str,
        dx_cols: f32,
        dy_rows: f32,
    },
    PressKey(&'static str),
    PressShiftKey(&'static str),
}

pub(super) trait GridLayoutPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn checked(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
}
