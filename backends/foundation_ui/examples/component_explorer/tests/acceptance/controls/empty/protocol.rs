//! Define the `Empty` acceptance protocol and state observations.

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

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenEmpty,
    Click(&'static str),
    TypeInto(&'static str, &'static str),
    ScrollTo(&'static str),
}

pub(super) trait EmptyPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn draft(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn placeholder(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn focused_name(&mut self) -> impl Future<Output = Option<String>>;
    fn has_dashed_border(&mut self, name: &str) -> impl Future<Output = bool>;
    fn has_muted_fill(&mut self, name: &str) -> impl Future<Output = bool>;
    fn take_links(&mut self) -> impl Future<Output = Vec<String>>;
}
