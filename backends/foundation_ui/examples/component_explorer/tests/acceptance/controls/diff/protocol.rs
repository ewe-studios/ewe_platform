//! Define the Diff acceptance protocol and value types.

use std::future::Future;

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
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
    OpenDiff,
    Activate(&'static str),
    Focus(&'static str),
    Hover(&'static str),
    TypeSearch(&'static str),
    PressKey(&'static str),
    SelectRange(&'static str, &'static str),
    ToggleTheme,
}

pub(super) trait DiffPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn placeholder(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn enabled(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn selected(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn checked(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn has_class(&mut self, name: &str, class: &str) -> impl Future<Output = bool>;
    fn fill_color(&mut self, name: &str) -> impl Future<Output = Option<[u8; 3]>>;
    fn clipboard(&mut self) -> impl Future<Output = Option<String>>;
    fn tooltip_label(&mut self, name: &str) -> impl Future<Output = Option<String>>;
}
