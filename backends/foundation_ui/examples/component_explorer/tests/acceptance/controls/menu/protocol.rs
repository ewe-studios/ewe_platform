//! Define shared `Menu` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one gallery section card in the `Menu` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SectionCard {
    Popup,
    Context,
    Scrollable,
}

impl SectionCard {
    pub(super) const ALL: [Self; 3] = [Self::Popup, Self::Context, Self::Scrollable];

    /// Return the frame element identifier for this section card.
    pub(super) const fn frame_id(self) -> &'static str {
        match self {
            Self::Popup => "menu-popup-frame",
            Self::Context => "menu-context-frame",
            Self::Scrollable => "menu-scrollable-frame",
        }
    }

    /// Return the heading element identifier and expected text.
    pub(super) const fn heading(self) -> (&'static str, &'static str) {
        match self {
            Self::Popup => ("menu-popup-heading", "Popup Menu"),
            Self::Context => ("menu-context-heading", "Context Menu"),
            Self::Scrollable => ("menu-scrollable-heading", "Scrollable"),
        }
    }

    /// Return the description element identifier and expected text.
    pub(super) const fn description(self) -> (&'static str, &'static str) {
        match self {
            Self::Popup => (
                "menu-popup-description",
                "Supports actions, links, checks, icons, destructive items, custom rows, and nested menus.",
            ),
            Self::Context => (
                "menu-context-description",
                "Different regions can provide their own right-click actions.",
            ),
            Self::Scrollable => (
                "menu-scrollable-description",
                "Long menus constrain their height while short menus stay compact.",
            ),
        }
    }
}

/// Describe one user action on the live `Menu` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Observe,
    Tap(&'static str),
    TapDisabled(&'static str),
    Dismiss,
    ToggleTheme,
}

/// Describe one expected observable state of the live `Menu` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Check {
    Title(&'static str),
    Description(&'static str),
    ElementVisible(&'static str),
    ElementPresent(&'static str, bool),
    ElementEnabled(&'static str, bool),
    TextEquals(&'static str, &'static str),
    ResultEquals(&'static str),
    IsDark(bool),
}

/// Drive a mounted `Menu` Explorer panel on one live host.
pub(super) trait LiveMenuPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
