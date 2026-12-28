//! Define the Skeleton acceptance protocol and observations.

use std::future::Future;

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) width: f32,
    pub(super) height: f32,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenSkeleton,
    Resize(f32, f32),
    SetReducedMotion(bool),
    AdvanceMs(u64),
    ClickShape(&'static str),
}

pub(super) trait SkeletonPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn fill_alpha(&mut self, name: &str) -> impl Future<Output = Option<f32>>;
    fn focused_name(&mut self) -> impl Future<Output = Option<String>>;
    fn control_count(&mut self) -> impl Future<Output = usize>;
}
