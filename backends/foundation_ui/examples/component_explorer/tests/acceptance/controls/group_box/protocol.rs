//! Define the `GroupBox` acceptance protocol and observations.

use std::future::Future;

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) width: f32,
    pub(super) height: f32,
}

#[derive(Clone, Debug)]
pub(super) enum Input {
    OpenGroupBox,
    Enter(&'static str),
    Focus(&'static str),
    PressKey(&'static str),
}

pub(super) trait GroupBoxPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn checked(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn focused(&mut self) -> impl Future<Output = Option<String>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn is_dark(&mut self) -> impl Future<Output = bool>;
    fn modal_open(&mut self) -> impl Future<Output = bool>;
}
