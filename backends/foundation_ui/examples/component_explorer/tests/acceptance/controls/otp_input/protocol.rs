//! Define the `OtpInput` acceptance protocol, targets, and observations.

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
pub(super) enum OtpSizeOption {
    XSmall,
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy, Debug)]
#[expect(
    clippy::enum_variant_names,
    reason = "Open action names the target panel"
)]
pub(super) enum Input {
    OpenOtpInput,
    OpenSizeMenu,
    SelectSize(OtpSizeOption),
    OpenOptions,
    ToggleMasked,
    ClickCell(&'static str),
    TypeKeys(&'static str),
    PressKey(&'static str),
    PasteInto(&'static str, &'static str),
}

pub(super) trait OtpInputPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn enabled(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn is_checked(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    #[expect(dead_code, reason = "Retained for full panel focus observation")]
    fn focused(&mut self) -> impl Future<Output = Option<String>>;
    fn menu_mark(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>>;
}
