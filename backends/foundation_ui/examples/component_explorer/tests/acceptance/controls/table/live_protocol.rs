//! Define shared `Table` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one gallery section card in the `Table` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SectionCard {
    Default,
    Bordered,
}

impl SectionCard {
    pub(super) const ALL: [Self; 2] = [Self::Default, Self::Bordered];

    /// Return the heading element identifier and expected text.
    pub(super) const fn heading(self) -> (&'static str, &'static str) {
        match self {
            Self::Default => ("table-default-heading", "Default"),
            Self::Bordered => ("table-bordered-heading", "Bordered"),
        }
    }

    /// Return the frame element identifier for this section card.
    pub(super) const fn frame_id(self) -> &'static str {
        match self {
            Self::Default => "table-default-frame",
            Self::Bordered => "table-bordered-frame",
        }
    }
}

/// Identify one size preset inside the `Table` toolbar menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SizeChoice {
    XSmall,
    Small,
    Medium,
    Large,
}

impl SizeChoice {
    /// Return the menu item identifier for this size choice.
    pub(super) const fn id(self) -> &'static str {
        match self {
            Self::XSmall => "table-size-xsmall",
            Self::Small => "table-size-small",
            Self::Medium => "table-size-medium",
            Self::Large => "table-size-large",
        }
    }
}

/// Identify one table card when checking row fills or hover behavior.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TableSection {
    Default,
    Bordered,
}

/// Measured screen bounds in logical points or pixels.
#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub left: f32,
    #[allow(dead_code)]
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub(super) fn right(self) -> f32 {
        self.left + self.width
    }
}

/// Describe one user action on the live `Table` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Observe,
    OpenSizeMenu,
    ChooseSize(SizeChoice),
    HoverRow(TableSection, usize),
    HoverAway,
    ToggleTheme,
}

/// Describe one expected observable state of the live `Table` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Check {
    Title(&'static str),
    Description(&'static str),
    ElementVisible(&'static str),
    ElementPresent(&'static str, bool),
    ElementHiddenOrAbsent(&'static str),
    TextEquals(&'static str, &'static str),
    MenuChecked(
        &'static str,
        &'static [&'static str],
        &'static [(&'static str, bool)],
    ),
    TagSemanticColor(usize, &'static str),
    BorderedRowsStriped,
    HoveredRowHighlighted(TableSection, usize),
    UnhoveredRowRestored(TableSection, usize),
    IsDark(bool),
}

/// Drive a mounted `Table` Explorer panel on one live host.
pub(super) trait LiveTablePanel {
    fn supports_hover(&self) -> bool {
        true
    }
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
    fn bounds(&mut self, id: &str) -> impl Future<Output = Option<Rect>>;
}
