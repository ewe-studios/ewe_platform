//! Define the `List` acceptance protocol, fixture seeds, and observations.

use std::future::Future;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ListFixture {
    KitDefault,
    FiveCompany,
    JumpSet,
    TwoVeums,
    ZeroChange,
    LazyThreshold,
    LazyGroupFilter,
    LazyCap,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub(super) top: f32,
    pub(super) width: f32,
    pub(super) height: f32,
    pub(super) left: f32,
}

impl Rect {
    pub(super) fn right(self) -> f32 {
        self.left + self.width
    }

    pub(super) fn bottom(self) -> f32 {
        self.top + self.height
    }

    pub(super) fn center_y(self) -> f32 {
        self.top + self.height * 0.5
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenList,
    Click(&'static str),
    TypeSearch(&'static str),
    Key(&'static str),
    RightClick(&'static str),
    ClickOutside,
    AdvanceOneSecond,
    ScrollToBottom(&'static str),
    ScrollBy(&'static str, f32),
    DragAboveCenter(&'static str, &'static str),
    DragBelowCenter(&'static str, &'static str),
    DragOutside(&'static str),
    HoverDragAbove(&'static str, &'static str),
    HoverDragBelow(&'static str, &'static str),
    CancelActiveDrag,
}

pub(super) trait ListPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn draft(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn placeholder(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn enabled(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn selected_flag(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn checked_flag(&mut self, name: &str) -> impl Future<Output = Option<bool>>;
    fn image_source(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn text_color(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn has_blue_insertion_line(&mut self, row_id: &str) -> impl Future<Output = bool>;
}
