//! Define the `Shell` acceptance protocol and observations.

use std::future::Future;

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) width: f32,
    #[expect(dead_code, reason = "Retained for full Rect bounds inspection")]
    pub(super) height: f32,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenShell,
    Click(&'static str),
    AdvanceMs(u64),
    AdvanceSteps(u32, u64),
}

pub(super) trait ShellPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn enabled(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn selected(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn text_color(&mut self, name: &str) -> impl Future<Output = Option<String>>;
}
