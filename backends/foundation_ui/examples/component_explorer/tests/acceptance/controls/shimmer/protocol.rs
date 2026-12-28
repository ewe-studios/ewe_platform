//! Define the Shimmer acceptance protocol and observations.

use std::future::Future;

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) width: f32,
    pub(super) height: f32,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Sweep {
    pub(super) bounds: Rect,
    pub(super) color: [f32; 4],
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenShimmer,
    Resize(f32, f32),
    SetReducedMotion(bool),
    AdvanceMs(u64),
    Replay,
}

pub(super) trait ShimmerPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn sweep(&mut self, name: &str) -> impl Future<Output = Option<Sweep>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
}
