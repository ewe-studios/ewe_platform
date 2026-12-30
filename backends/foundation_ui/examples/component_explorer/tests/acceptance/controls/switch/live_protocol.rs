//! Define shared `Switch` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one gallery section card in the `Switch` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SectionCard {
    Default,
    LongLabels,
    Disabled,
    Color,
}

impl SectionCard {
    pub(super) const ALL: [Self; 4] =
        [Self::Default, Self::LongLabels, Self::Disabled, Self::Color];

    /// Return the frame element identifier for this section card.
    pub(super) const fn frame_id(self) -> &'static str {
        match self {
            Self::Default => "switch-default-frame",
            Self::LongLabels => "switch-long-frame",
            Self::Disabled => "switch-disabled-sec-frame",
            Self::Color => "switch-color-frame",
        }
    }

    /// Return the heading element identifier and expected text.
    pub(super) const fn heading(self) -> (&'static str, &'static str) {
        match self {
            Self::Default => ("switch-default-heading", "Default"),
            Self::LongLabels => ("switch-long-heading", "Long labels"),
            Self::Disabled => ("switch-disabled-sec-heading", "Disabled"),
            Self::Color => ("switch-color-heading", "Color"),
        }
    }

    /// Return the description element identifier and expected text.
    pub(super) const fn description(self) -> (&'static str, &'static str) {
        match self {
            Self::Default => (
                "switch-default-description",
                "Switches work well in a compact settings list.",
            ),
            Self::LongLabels => (
                "switch-long-description",
                "Long setting names wrap while the track keeps its size.",
            ),
            Self::Disabled => (
                "switch-disabled-sec-description",
                "Unavailable switches preserve their current value.",
            ),
            Self::Color => (
                "switch-color-description",
                "Semantic colors can reinforce the setting state.",
            ),
        }
    }
}

/// Identify one size choice in the `Switch` toolbar Size menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SizeOption {
    XSmall,
    Small,
    Medium,
    Large,
}

impl SizeOption {
    /// Return the menu entry identifier for this size option.
    pub(super) const fn id(self) -> &'static str {
        match self {
            Self::XSmall => "switch-size-xsmall",
            Self::Small => "switch-size-small",
            Self::Medium => "switch-size-medium",
            Self::Large => "switch-size-large",
        }
    }

    /// Return the toolbar button text when this size is active.
    pub(super) const fn toolbar_label(self) -> &'static str {
        match self {
            Self::XSmall => "Size: XSmall",
            Self::Small => "Size: Small",
            Self::Medium => "Size: Medium",
            Self::Large => "Size: Large",
        }
    }
}

/// Describe one user action on the live `Switch` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Observe,
    OpenSizes,
    ChooseSize(SizeOption),
    Tap(&'static str),
    TapDisabled(&'static str),
    PressSpace(&'static str),
    ToggleTheme,
}

/// Describe one expected observable state of the live `Switch` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Check {
    Title(&'static str),
    Description(&'static str),
    SizeLabel(&'static str),
    ElementVisible(&'static str),
    SizesMenu(&'static [(&'static str, bool)]),
    SizeMenuClosed,
    TextEquals(&'static str, &'static str),
    SwitchState(&'static str, bool),
    SwitchEnabled(&'static str, bool),
    IsDark(bool),
}

/// Drive a mounted `Switch` Explorer panel on one live host.
pub(super) trait LiveSwitchPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
