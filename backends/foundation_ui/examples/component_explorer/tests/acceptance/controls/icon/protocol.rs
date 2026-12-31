//! Define the `Icon` acceptance protocol and observations.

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
    OpenIcon,
    Click(&'static str),
    FocusAndPressKey(&'static str, &'static str),
    PressKey(&'static str),
}

pub(super) trait IconPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn color(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn mark_points(
        &mut self,
        plot: &str,
        mark: &str,
    ) -> impl Future<Output = Option<Vec<[f32; 2]>>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
}
