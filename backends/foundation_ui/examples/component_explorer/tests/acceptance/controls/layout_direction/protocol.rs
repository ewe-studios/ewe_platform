//! Define the `LayoutDirection` acceptance protocol and observations.

use std::future::Future;

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub(super) left: f32,
    #[expect(dead_code)]
    pub(super) top: f32,
    pub(super) width: f32,
}

impl Rect {
    pub(super) fn right(self) -> f32 {
        self.left + self.width
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenLayoutDirection,
    Click(&'static str),
    Invoke(&'static str),
    TypeReplace(&'static str, &'static str),
    SetSlider(&'static str, f32),
}

pub(super) trait LayoutDirectionPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn value(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn placeholder(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn selected(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn checked(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn focused(&mut self, name: &str) -> impl Future<Output = bool>;
    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
}
