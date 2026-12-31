//! Define shared `Checkbox` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one gallery section card in the `Checkbox` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SectionCard {
    Default,
    Unlabelled,
    Indeterminate,
    Disabled,
    Labels,
}

impl SectionCard {
    pub(super) const ALL: [Self; 5] = [
        Self::Default,
        Self::Unlabelled,
        Self::Indeterminate,
        Self::Disabled,
        Self::Labels,
    ];

    /// Return the frame element identifier for this section card.
    pub(super) const fn frame_id(self) -> &'static str {
        match self {
            Self::Default => "checkbox-default-frame",
            Self::Unlabelled => "checkbox-unlabelled-frame",
            Self::Indeterminate => "checkbox-indeterminate-frame",
            Self::Disabled => "checkbox-disabled-frame",
            Self::Labels => "checkbox-labels-frame",
        }
    }

    /// Return the title element identifier and expected text.
    pub(super) const fn title(self) -> (&'static str, &'static str) {
        match self {
            Self::Default => ("checkbox-default-title", "Default"),
            Self::Unlabelled => ("checkbox-unlabelled-title", "Without label"),
            Self::Indeterminate => ("checkbox-indeterminate-title", "Indeterminate"),
            Self::Disabled => ("checkbox-disabled-title", "Disabled"),
            Self::Labels => ("checkbox-labels-title", "Labels"),
        }
    }

    /// Return the description element identifier and expected text.
    pub(super) const fn description(self) -> (&'static str, &'static str) {
        match self {
            Self::Default => (
                "checkbox-default-description",
                "Checked and unchecked options can be mixed freely.",
            ),
            Self::Unlabelled => (
                "checkbox-unlabelled-description",
                "The label can be supplied by surrounding content.",
            ),
            Self::Indeterminate => (
                "checkbox-indeterminate-description",
                "A group checkbox shows a dash while only some items are checked.",
            ),
            Self::Disabled => (
                "checkbox-disabled-description",
                "Both checked and unchecked values remain visible.",
            ),
            Self::Labels => (
                "checkbox-labels-description",
                "Labels can wrap and include supporting content.",
            ),
        }
    }
}

/// Identify one size choice in the `Checkbox` toolbar Size menu.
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
            Self::XSmall => "checkbox-size-xsmall",
            Self::Small => "checkbox-size-small",
            Self::Medium => "checkbox-size-medium",
            Self::Large => "checkbox-size-large",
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

/// Identify the expected tri-state of a checkbox.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TriState {
    Unchecked,
    Checked,
    Indeterminate,
}

/// Describe one user action on the live `Checkbox` panel.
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

/// Describe one expected observable state of the live `Checkbox` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Check {
    Title(&'static str),
    Description(&'static str),
    SizeLabel(&'static str),
    ElementVisible(&'static str),
    SizesMenu(&'static [(&'static str, bool)]),
    SizeMenuClosed,
    TextEquals(&'static str, &'static str),
    CheckboxState(&'static str, TriState),
    CheckboxEnabled(&'static str, bool),
    IsDark(bool),
}

/// Drive a mounted `Checkbox` Explorer panel on one live host.
pub(super) trait LiveCheckboxPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
