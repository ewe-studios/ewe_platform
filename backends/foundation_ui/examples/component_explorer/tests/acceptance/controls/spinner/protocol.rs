//! Define the Spinner acceptance protocol and observations.

use std::future::Future;

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    #[expect(dead_code, reason = "Retained for full Rect bounds observation")]
    pub(super) left: f32,
    #[expect(dead_code, reason = "Retained for full Rect bounds observation")]
    pub(super) top: f32,
    pub(super) width: f32,
    pub(super) height: f32,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct PaintedSymbol {
    pub(super) rotation: f32,
    pub(super) center: [f32; 2],
    pub(super) color: [f32; 4],
}

#[derive(Clone, Copy, Debug)]
pub(super) enum SizeChoice {
    XSmall,
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenSpinner,
    OpenSizeMenu,
    SelectSize(SizeChoice),
    SetReducedMotion(bool),
    AdvanceMs(u64),
}

pub(super) trait SpinnerPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn symbol(&mut self, name: &str) -> impl Future<Output = Option<PaintedSymbol>>;
    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn menu_checked(&mut self, choice: SizeChoice) -> impl Future<Output = Option<bool>>;
}
