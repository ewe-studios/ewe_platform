//! Define the `VirtualList` acceptance protocol and viewport observations.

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

    pub(super) fn center_y(self) -> f32 {
        self.top + self.height * 0.5
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenBeforeLayout,
    SettleLayout,
    Click(&'static str),
    Wheel(&'static str, f32, f32),
    ScrollToEnd(&'static str),
    ScrollRightEnd(&'static str),
}

pub(super) trait VirtualListPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn checked_flag(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn vertical_offset(&mut self, name: &str) -> impl Future<Output = f32>;
}
