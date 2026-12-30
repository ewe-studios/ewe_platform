//! Define the Textarea acceptance protocol, targets, and observations.

use std::future::Future;

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    #[expect(dead_code, reason = "Retained for full Rect bounds observation")]
    pub(super) left: f32,
    pub(super) top: f32,
    pub(super) width: f32,
    pub(super) height: f32,
}

#[derive(Clone, Copy, Debug)]
#[expect(dead_code, reason = "Size options retained for full control protocol")]
pub(super) enum SizeOption {
    XSmall,
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy, Debug)]
#[expect(dead_code, reason = "Token options retained for full control protocol")]
pub(super) enum TokenKindOption {
    Command,
    Image,
    Skill,
    Mention,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenTextarea,
    OpenSizeMenu,
    SelectSize(SizeOption),
    FocusField(&'static str),
    TypeText(&'static str),
    PressKey(&'static str),
    ClickButton(&'static str),
    SecondaryClick(&'static str),
    InsertToken(TokenKindOption),
    TapTokenChip(usize),
    PasteText(&'static str, &'static str),
}

pub(super) trait TextareaPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn draft(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn placeholder(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn enabled(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn is_checked(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn menu_mark(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>>;
}
