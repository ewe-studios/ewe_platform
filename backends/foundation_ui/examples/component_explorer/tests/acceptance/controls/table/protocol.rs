//! Define the Table acceptance protocol and value types.

use std::future::Future;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Size {
    XSmall,
    Small,
    Medium,
    Large,
}

impl Size {
    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::XSmall => "XSmall",
            Self::Small => "Small",
            Self::Medium => "Medium",
            Self::Large => "Large",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TableSection {
    Default,
    Bordered,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub(super) fn right(self) -> f32 {
        self.left + self.width
    }

    pub(super) fn bottom(self) -> f32 {
        self.top + self.height
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    OpenTable,
    OpenSizeMenu,
    ChooseSize(Size),
    HoverRow(TableSection, usize),
    HoverAway,
}

pub(super) trait TablePanel {
    fn act(&mut self, input: Input) -> impl Future<Output = bool>;
    fn text(&mut self, name: &str) -> impl Future<Output = Option<String>>;
    fn bounds(&mut self, name: &str) -> impl Future<Output = Option<Rect>>;
    fn has_node(&mut self, name: &str) -> impl Future<Output = bool>;
    fn menu_checked(&mut self, size: Size) -> impl Future<Output = Option<bool>>;
    fn row_fill(
        &mut self,
        section: TableSection,
        row: usize,
    ) -> impl Future<Output = Option<[u8; 3]>>;
    fn tag_outline(&mut self, row: usize) -> impl Future<Output = Option<[u8; 3]>>;
}
