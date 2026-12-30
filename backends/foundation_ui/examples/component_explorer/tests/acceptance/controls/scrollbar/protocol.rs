//! Define the `Scrollbar` acceptance protocol and painted track observations.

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

    pub(super) fn bottom(self) -> f32 {
        self.top + self.height
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Axis {
    Vertical,
    Horizontal,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenScrollbar,
    Click(&'static str),
    Hover(&'static str),
    ScrollToEnd(&'static str),
    ScrollRightEnd(&'static str),
    Wheel(&'static str, f32, f32),
    DragThumb(&'static str, Axis, f32),
}

pub(super) trait ScrollbarPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn checked_flag(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn vertical_offset(&mut self, name: &str) -> impl Future<Output = f32>;
    fn row_left(&mut self, name: &str) -> impl Future<Output = Option<f32>>;
    fn track_edge(&mut self, viewport: &str, axis: Axis) -> impl Future<Output = Option<Rect>>;
}
