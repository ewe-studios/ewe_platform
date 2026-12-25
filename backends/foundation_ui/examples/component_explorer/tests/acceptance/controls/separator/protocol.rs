//! Define the `Separator` acceptance protocol and observations.

use std::future::Future;

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) width: f32,
    pub(super) height: f32,
}

impl Rect {
    pub(super) fn right(self) -> f32 {
        self.left + self.width
    }

    pub(super) fn center_x(self) -> f32 {
        self.left + self.width / 2.0
    }

    pub(super) fn center_y(self) -> f32 {
        self.top + self.height / 2.0
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Search(&'static str),
    OpenSeparator,
}

pub(super) trait SeparatorPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn focus(&mut self, name: &str) -> impl Future<Output = bool>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn painted_strokes_in(&mut self, rect: Rect) -> impl Future<Output = Vec<Rect>>;
    fn has_reset_or_buttons(&mut self) -> impl Future<Output = bool>;
}
