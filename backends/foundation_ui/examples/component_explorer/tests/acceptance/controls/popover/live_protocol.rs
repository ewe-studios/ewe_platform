//! Define shared `Popover` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one gallery section card in the `Popover` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SectionCard {
    Default,
    Form,
    List,
    RightClick,
    CustomStyle,
    AsyncSubmenu,
    Boundary,
    Anchor,
}

impl SectionCard {
    pub(super) const ALL: [Self; 8] = [
        Self::Default,
        Self::Form,
        Self::List,
        Self::RightClick,
        Self::CustomStyle,
        Self::AsyncSubmenu,
        Self::Boundary,
        Self::Anchor,
    ];

    /// Return the section slug.
    pub(super) const fn slug(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Form => "form",
            Self::List => "list",
            Self::RightClick => "right",
            Self::CustomStyle => "style",
            Self::AsyncSubmenu => "async",
            Self::Boundary => "boundary",
            Self::Anchor => "anchor",
        }
    }

    /// Return the heading element identifier and expected text.
    pub(super) const fn heading(self) -> (&'static str, &'static str) {
        match self {
            Self::Default => ("popover-heading-default", "Default"),
            Self::Form => ("popover-heading-form", "Form"),
            Self::List => ("popover-heading-list", "List"),
            Self::RightClick => ("popover-heading-right", "Right click"),
            Self::CustomStyle => ("popover-heading-style", "Custom style"),
            Self::AsyncSubmenu => ("popover-heading-async", "Async submenu"),
            Self::Boundary => ("popover-heading-boundary", "Boundary"),
            Self::Anchor => ("popover-heading-anchor", "Anchor"),
        }
    }

    /// Return the caption element identifier and expected text.
    pub(super) const fn caption(self) -> (&'static str, &'static str) {
        match self {
            Self::Default => (
                "popover-caption-default",
                "Display lightweight contextual content.",
            ),
            Self::Form => (
                "popover-caption-form",
                "Keep focus and controlled open state around a form.",
            ),
            Self::List => (
                "popover-caption-list",
                "Place a scrollable selection list in the popover.",
            ),
            Self::RightClick => (
                "popover-caption-right",
                "Open from the secondary mouse button.",
            ),
            Self::CustomStyle => (
                "popover-caption-style",
                "Customize appearance, radius, and shadow.",
            ),
            Self::AsyncSubmenu => (
                "popover-caption-async",
                "Rebuild submenu content after asynchronous loading.",
            ),
            Self::Boundary => (
                "popover-caption-boundary",
                "Keep a popover inside the pane its trigger sits in, not just the window.",
            ),
            Self::Anchor => (
                "popover-caption-anchor",
                "Position content from each edge of the trigger.",
            ),
        }
    }

    /// Return the frame element identifier for this section card.
    pub(super) const fn frame_id(self) -> &'static str {
        match self {
            Self::Default => "popover-frame-default",
            Self::Form => "popover-frame-form",
            Self::List => "popover-frame-list",
            Self::RightClick => "popover-frame-right",
            Self::CustomStyle => "popover-frame-style",
            Self::AsyncSubmenu => "popover-frame-async",
            Self::Boundary => "popover-frame-boundary",
            Self::Anchor => "popover-frame-anchor",
        }
    }
}

/// Identify one placement trigger in the `Popover` Anchor card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AnchorEdge {
    TopLeft,
    TopCenter,
    TopRight,
    LeftCenter,
    RightCenter,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

impl AnchorEdge {
    pub(super) const ALL: [Self; 8] = [
        Self::TopLeft,
        Self::TopCenter,
        Self::TopRight,
        Self::LeftCenter,
        Self::RightCenter,
        Self::BottomLeft,
        Self::BottomCenter,
        Self::BottomRight,
    ];

    /// Return the trigger element identifier and visible label.
    pub(super) const fn trigger(self) -> (&'static str, &'static str) {
        match self {
            Self::TopLeft => ("popover-TopLeft", "TopLeft"),
            Self::TopCenter => ("popover-TopCenter", "TopCenter"),
            Self::TopRight => ("popover-TopRight", "TopRight"),
            Self::LeftCenter => ("popover-LeftCenter", "LeftCenter"),
            Self::RightCenter => ("popover-RightCenter", "RightCenter"),
            Self::BottomLeft => ("popover-BottomLeft", "BottomLeft"),
            Self::BottomCenter => ("popover-BottomCenter", "BottomCenter"),
            Self::BottomRight => ("popover-BottomRight", "BottomRight"),
        }
    }

    /// Return the expected directional arrow glyph when arrows are enabled.
    pub(super) const fn arrow_glyph(self) -> &'static str {
        match self {
            Self::TopLeft | Self::TopCenter | Self::TopRight => "▲",
            Self::BottomLeft | Self::BottomCenter | Self::BottomRight => "▼",
            Self::LeftCenter => "◀",
            Self::RightCenter => "▶",
        }
    }
}

/// Describe one user action on the live `Popover` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Observe,
    Tap(&'static str),
    SecondaryClick(&'static str),
    Type(&'static str, &'static str),
    ToggleArrow,
    DismissOutside,
    DismissEscape,
    WaitAsyncLoaded,
    ToggleTheme,
}

/// Describe one expected observable state of the live `Popover` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Check {
    Title(&'static str),
    Description(&'static str),
    ElementVisible(&'static str),
    ElementPresent(&'static str, bool),
    TextEquals(&'static str, &'static str),
    TextContains(&'static str, &'static str),
    InputValue(&'static str, &'static str),
    ArrowChecked(bool),
    ResultEquals(&'static str),
    IsDark(bool),
}

/// Drive a mounted `Popover` Explorer panel on one live host.
pub(super) trait LivePopoverPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
