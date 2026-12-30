//! Define shared `Select` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one gallery section card in the `Select` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SectionCard {
    SearchAndClear,
    MenuWidth,
    Disabled,
    TitlePrefix,
    MenuHeight,
    VariableHeight,
    VariableLongText,
    Search,
    Empty,
    CustomAppearance,
    Values,
}

impl SectionCard {
    pub(super) const ALL: [Self; 11] = [
        Self::SearchAndClear,
        Self::MenuWidth,
        Self::Disabled,
        Self::TitlePrefix,
        Self::MenuHeight,
        Self::VariableHeight,
        Self::VariableLongText,
        Self::Search,
        Self::Empty,
        Self::CustomAppearance,
        Self::Values,
    ];

    /// Return the frame element identifier for this section card.
    pub(super) const fn frame_id(self) -> &'static str {
        match self {
            Self::SearchAndClear => "select-country-frame",
            Self::MenuWidth => "select-fruit-frame",
            Self::Disabled => "select-locked-frame",
            Self::TitlePrefix => "select-interface-frame",
            Self::MenuHeight => "select-compact-frame",
            Self::VariableHeight => "var-select-location-frame",
            Self::VariableLongText => "var-select-channel-frame",
            Self::Search => "select-language-frame",
            Self::Empty => "select-empty-frame",
            Self::CustomAppearance => "select-region-frame",
            Self::Values => "select-values-frame",
        }
    }

    /// Return the heading element identifier and expected text.
    pub(super) const fn heading(self) -> (&'static str, &'static str) {
        match self {
            Self::SearchAndClear => ("select-country-heading", "Search and clear"),
            Self::MenuWidth => ("select-fruit-heading", "Menu width"),
            Self::Disabled => ("select-locked-heading", "Disabled"),
            Self::TitlePrefix => ("select-interface-heading", "Title prefix"),
            Self::MenuHeight => ("select-compact-heading", "Menu height"),
            Self::VariableHeight => ("var-select-location-heading", "Variable item height"),
            Self::VariableLongText => (
                "var-select-channel-heading",
                "Variable item height with long text",
            ),
            Self::Search => ("select-language-heading", "Search"),
            Self::Empty => ("select-empty-heading", "Empty"),
            Self::CustomAppearance => ("select-region-heading", "Custom appearance"),
            Self::Values => ("select-values-heading", "Values"),
        }
    }

    /// Return the description element identifier and expected text.
    pub(super) const fn description(self) -> (&'static str, &'static str) {
        match self {
            Self::SearchAndClear => (
                "select-country-description",
                "Search options and clear the value.",
            ),
            Self::MenuWidth => (
                "select-fruit-description",
                "Set trigger and menu widths independently.",
            ),
            Self::Disabled => (
                "select-locked-description",
                "Keep the selected value visible.",
            ),
            Self::TitlePrefix => ("select-interface-description", "Prefix the selected value."),
            Self::MenuHeight => ("select-compact-description", "Limit the popup height."),
            Self::VariableHeight => (
                "var-select-location-description",
                "Size each option to its own content.",
            ),
            Self::VariableLongText => (
                "var-select-channel-description",
                "Text too long for the menu wraps, and its option grows.",
            ),
            Self::Search => (
                "select-language-description",
                "Filter options from the popup.",
            ),
            Self::Empty => ("select-empty-description", "Render a custom empty state."),
            Self::CustomAppearance => (
                "select-region-description",
                "Compose an appearance-free select with another control.",
            ),
            Self::Values => (
                "select-values-description",
                "Read selected values from state.",
            ),
        }
    }
}

/// Identify one size option in the `Select` toolbar Size menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SizeOption {
    XSmall,
    Small,
    Medium,
    Large,
}

impl SizeOption {
    /// Return the menu item identifier for this size option.
    pub(super) const fn id(self) -> &'static str {
        match self {
            Self::XSmall => "select-size-extra-small",
            Self::Small => "select-size-small",
            Self::Medium => "select-size-medium",
            Self::Large => "select-size-large",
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

/// Describe one user action on the live `Select` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Observe,
    Tap(&'static str),
    TapDisabled(&'static str),
    TypeText(&'static str, &'static str),
    ChooseSize(SizeOption),
    Dismiss,
    ToggleTheme,
}

/// Describe one expected observable state of the live `Select` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Check {
    Title(&'static str),
    Description(&'static str),
    ElementVisible(&'static str),
    ElementPresent(&'static str, bool),
    ElementEnabled(&'static str, bool),
    OptionSelected(&'static str, bool),
    TextEquals(&'static str, &'static str),
    InputValueEquals(&'static str, &'static str),
    IsDark(bool),
}

/// Drive a mounted `Select` Explorer panel on one live host.
pub(super) trait LiveSelectPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
