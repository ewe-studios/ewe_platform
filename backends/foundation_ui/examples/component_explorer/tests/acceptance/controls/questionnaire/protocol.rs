//! Define the Questionnaire acceptance protocol and observations.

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
pub(super) enum SizeChoice {
    XSmall,
    Small,
    Medium,
    Large,
}

#[derive(Clone, Debug)]
pub(super) enum Input {
    OpenQuestionnaire,
    OpenSizeMenu,
    SelectSize(SizeChoice),
    Enter(&'static str),
    Focus(&'static str),
    TypeText(&'static str, &'static str),
    PressKey(&'static str),
    AdvanceMs(u64),
}

pub(super) trait QuestionnairePanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    #[expect(dead_code, reason = "Retained for full panel value observation")]
    fn value(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn draft(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn enabled(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn checked(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn focused(&mut self) -> impl Future<Output = Option<String>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn menu_checked(&mut self, choice: SizeChoice) -> impl Future<Output = Option<bool>>;
}
