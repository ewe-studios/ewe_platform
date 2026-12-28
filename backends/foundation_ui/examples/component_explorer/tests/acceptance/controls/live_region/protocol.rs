//! Define the `LiveRegion` acceptance protocol and observations.

use std::future::Future;

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) width: f32,
}

impl Rect {
    pub(super) fn right(self) -> f32 {
        self.left + self.width
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Priority {
    Polite,
    Assertive,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenLiveRegion,
    Focus(&'static str),
    ActivateKeyboard(&'static str),
    ActivatePointer(&'static str),
}

pub(super) trait LiveRegionPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn focused(&mut self, name: &str) -> impl Future<Output = bool>;
    fn priority(&mut self, name: &str) -> impl Future<Output = Option<Priority>>;
    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
}
