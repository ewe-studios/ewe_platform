//! Define the `Marker` acceptance protocol and observations.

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

    pub(super) fn center_y(self) -> f32 {
        self.top + self.height * 0.5
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Sweep {
    pub(super) bounds: Rect,
    pub(super) color: [f32; 4],
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenMarker,
    Click(&'static str),
    SetReducedMotion(bool),
    AdvanceMs(u64),
}

pub(super) trait MarkerPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn color(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn sweep(&mut self, name: &str) -> impl Future<Output = Option<Sweep>>;
    fn take_link_requests(&mut self) -> impl Future<Output = Vec<String>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
}
