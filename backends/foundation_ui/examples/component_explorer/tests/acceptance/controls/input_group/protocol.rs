//! Define the `InputGroup` acceptance protocol, targets, and observations.

use std::future::Future;

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    #[expect(dead_code, reason = "Retained for full Rect bounds observation")]
    pub(super) left: f32,
    pub(super) top: f32,
    #[expect(dead_code, reason = "Retained for full Rect bounds observation")]
    pub(super) width: f32,
    pub(super) height: f32,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenInputGroup,
    TypeInto(&'static str, &'static str),
    Submit(&'static str, &'static str),
    Click(&'static str),
}

pub(super) trait InputGroupPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn draft(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn enabled(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn focused(&mut self) -> impl Future<Output = Option<String>>;
    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn clipboard(&mut self) -> impl Future<Output = Option<String>>;
    fn border_color(&mut self, name: &str) -> impl Future<Output = Option<[f32; 4]>>;
}
