//! Define the Resizable acceptance protocol and observations.

use std::future::Future;

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) width: f32,
    pub(super) height: f32,
}

#[derive(Clone, Debug)]
pub(super) enum Input {
    OpenResizable,
    Enter(&'static str),
    DragDivider {
        name: &'static str,
        dx: f32,
        dy: f32,
    },
    HoverPoint(f32, f32),
}

pub(super) trait ResizablePanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn painted_quads(&mut self) -> impl Future<Output = Vec<Rect>>;
}
