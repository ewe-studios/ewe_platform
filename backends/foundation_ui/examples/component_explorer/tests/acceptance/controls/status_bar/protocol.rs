//! Define the `StatusBar` acceptance protocol and observations.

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
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenStatusBar,
    Click(&'static str),
    Hover(&'static str),
    ToggleTheme,
    Redraw,
}

pub(super) trait StatusBarPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn value(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
}
