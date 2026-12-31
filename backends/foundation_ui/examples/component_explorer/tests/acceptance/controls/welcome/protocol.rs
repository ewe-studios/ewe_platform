//! Define the `Welcome` acceptance protocol and observations.

use std::future::Future;

#[derive(Clone, Copy, Debug)]
#[expect(
    dead_code,
    reason = "Rect preserves full layout geometry across drivers"
)]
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

    pub(super) fn center_x(self) -> f32 {
        self.left + self.width * 0.5
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenWelcome,
    Click(&'static str),
    ScrollTo(&'static str),
    ScrollTop,
    SelectSubstring(&'static str, &'static str, &'static str),
    CopySelection,
}

pub(super) trait WelcomePanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn clipboard(&mut self) -> impl Future<Output = Option<String>>;
    fn scroll_offset(&mut self, name: &str) -> impl Future<Output = Option<f32>>;
}
