//! Define the `Label` acceptance protocol and observations.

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
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenLabel,
    Click(&'static str),
    TypeQuery(&'static str),
    ClearQueryWithEscape,
    Redraw,
}

pub(super) trait LabelPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn value(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn placeholder(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn checked(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn bold_spans(&mut self, name: &str) -> impl Future<Output = Option<Vec<String>>>;
    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn accessibility_tree(&mut self) -> impl Future<Output = Option<String>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
}
