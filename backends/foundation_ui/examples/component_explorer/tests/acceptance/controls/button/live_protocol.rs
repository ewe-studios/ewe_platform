//! Define shared `Button` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one gallery section card in the `Button` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SectionCard {
    Pressed,
    Variants,
    Icons,
    Progress,
    Outline,
    Dropdown,
    Horizontal,
    Vertical,
    Selection,
    IconOnly,
    CustomSize,
    CustomColor,
}

impl SectionCard {
    pub(super) const ALL: [Self; 12] = [
        Self::Pressed,
        Self::Variants,
        Self::Icons,
        Self::Progress,
        Self::Outline,
        Self::Dropdown,
        Self::Horizontal,
        Self::Vertical,
        Self::Selection,
        Self::IconOnly,
        Self::CustomSize,
        Self::CustomColor,
    ];

    /// Return the frame element identifier for this section card.
    pub(super) const fn frame_id(self) -> &'static str {
        match self {
            Self::Pressed => "button-section-pressed-frame",
            Self::Variants => "button-section-variants-frame",
            Self::Icons => "button-section-icons-frame",
            Self::Progress => "button-section-progress-frame",
            Self::Outline => "button-section-outline-frame",
            Self::Dropdown => "button-section-dropdown-frame",
            Self::Horizontal => "button-section-horizontal-frame",
            Self::Vertical => "button-section-vertical-frame",
            Self::Selection => "button-section-selection-frame",
            Self::IconOnly => "button-section-icon-only-frame",
            Self::CustomSize => "button-section-custom-size-frame",
            Self::CustomColor => "button-section-custom-color-frame",
        }
    }
}

/// Identify one size choice in the `Button` toolbar Size menu.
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
            Self::XSmall => "button-size-xs",
            Self::Small => "button-size-small",
            Self::Medium => "button-size-medium",
            Self::Large => "button-size-large",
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

/// Identify one option toggle in the toolbar Options menu or selection group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OptionToggle {
    Disabled,
    Loading,
    Selected,
    Compact,
    Shadow,
    Multiple,
}

impl OptionToggle {
    /// Return the toolbar Options menu entry identifier.
    pub(super) const fn menu_id(self) -> &'static str {
        match self {
            Self::Disabled => "button-option-disabled",
            Self::Loading => "button-option-loading",
            Self::Selected => "button-option-selected",
            Self::Compact => "button-option-compact",
            Self::Shadow => "button-option-shadow",
            Self::Multiple => "button-option-multiple",
        }
    }

    /// Return the selection group chip identifier when present.
    pub(super) const fn chip_id(self) -> &'static str {
        match self {
            Self::Disabled => "disabled-toggle-button",
            Self::Loading => "loading-toggle-button",
            Self::Selected => "selected-toggle-button",
            Self::Compact => "compact-toggle-button",
            Self::Shadow => "button-option-shadow",
            Self::Multiple => "button-option-multiple",
        }
    }
}

/// Describe one user action on the live `Button` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Observe,
    OpenSizes,
    ChooseSize(SizeOption),
    OpenOptions,
    ToggleMenuOption(OptionToggle),
    ToggleSelectionChip(OptionToggle),
    ActivateButton(&'static str),
    ToggleTheme,
}

/// Describe one expected observable state of the live `Button` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Check {
    Title(&'static str),
    SizeLabel(&'static str),
    ElementVisible(&'static str),
    SizesMenu(&'static [(&'static str, bool)]),
    OptionsMenu(&'static [(&'static str, bool)]),
    MenusClosed,
    ButtonLabel(&'static str, &'static str),
    ButtonEnabled(&'static str, bool),
    ButtonSelected(&'static str, bool),
    SpinnerVisible(&'static str, bool),
    IsDark(bool),
}

/// Drive a mounted `Button` Explorer panel on one live host.
pub(super) trait LiveButtonPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
