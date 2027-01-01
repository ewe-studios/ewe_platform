//! Define shared `Tag` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Enumerate every toolbar size option on the `Tag` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SizeOption {
    XSmall,
    Small,
    Medium,
    Large,
}

impl SizeOption {
    /// Return the element identifier for this size menu entry.
    pub(super) const fn id(self) -> &'static str {
        match self {
            Self::XSmall => "tag-size-xsmall",
            Self::Small => "tag-size-small",
            Self::Medium => "tag-size-medium",
            Self::Large => "tag-size-large",
        }
    }

    /// Return the toolbar button text shown after selecting this size.
    pub(super) const fn toolbar_label(self) -> &'static str {
        match self {
            Self::XSmall => "Size: XSmall",
            Self::Small => "Size: Small",
            Self::Medium => "Size: Medium",
            Self::Large => "Size: Large",
        }
    }
}

/// Identify one live input action on the `Tag` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Input {
    /// Open the toolbar size selector menu.
    OpenSizes,
    /// Select a size entry from the open size selector menu.
    ChooseSize(SizeOption),
    /// Tap or click a named element identifier.
    Click(&'static str),
    /// Toggle the host light and dark appearance mode.
    ToggleTheme,
}

/// Identify one live observation on the `Tag` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Check {
    /// Verify the toolbar size menu is closed.
    SizeMenuClosed,
    /// Verify the toolbar size menu displays the expected labels and checked states.
    SizesMenu(&'static [(&'static str, bool)]),
    /// Verify a named element is visible inside the viewport.
    Visible(&'static str),
    /// Verify a named element is absent from the panel.
    Absent(&'static str),
    /// Verify a named element displays exact text.
    Text(&'static str, &'static str),
    /// Verify the host dark mode matches the expected boolean.
    ThemeDark(bool),
}

/// Drive the `Tag` Explorer panel on a live host (Web, Android, or iOS).
pub(super) trait LiveTagPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
