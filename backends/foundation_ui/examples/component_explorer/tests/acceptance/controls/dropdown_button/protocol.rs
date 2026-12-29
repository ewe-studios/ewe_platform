//! Define the `DropdownButton` domain actions, observations, and driver trait.

use std::future::Future;

/// Identify one split button section in the `DropdownButton` gallery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Group {
    Export,
    Save,
    Recent,
}

impl Group {
    /// Return the stable element identifier segment for this split button group.
    pub(super) const fn key(self) -> &'static str {
        match self {
            Self::Export => "export",
            Self::Save => "save",
            Self::Recent => "recent",
        }
    }
}

/// Identify one toggleable entry in the toolbar Options menu.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OptionName {
    Disabled,
    Loading,
    Selected,
    Compact,
    Shadow,
}

impl OptionName {
    /// Return the stable element identifier for this options menu entry.
    pub(super) const fn id(self) -> &'static str {
        match self {
            Self::Disabled => "dropdown-option-disabled",
            Self::Loading => "dropdown-option-loading",
            Self::Selected => "dropdown-option-selected",
            Self::Compact => "dropdown-option-compact",
            Self::Shadow => "dropdown-option-shadow",
        }
    }
}

/// Identify one entry in the toolbar Size menu.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SizeChoice {
    XSmall,
    Small,
    Medium,
    Large,
}

impl SizeChoice {
    /// Return the stable element identifier for this size menu entry.
    pub(super) const fn id(self) -> &'static str {
        match self {
            Self::XSmall => "dropdown-size-xs",
            Self::Small => "dropdown-size-small",
            Self::Medium => "dropdown-size-medium",
            Self::Large => "dropdown-size-large",
        }
    }
}

/// Describe one user action on the `DropdownButton` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Observe,
    ChoosePrimary(Group),
    OpenMenu(Group),
    ChooseItem(Group, usize),
    OpenOptions,
    ToggleOption(OptionName),
    OpenSizes,
    ChooseSize(SizeChoice),
    Dismiss,
    ClickOutside,
}

/// Describe one expected observable state of the `DropdownButton` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Check {
    LastAction(&'static str),
    MenuOpen(Group, &'static [&'static str]),
    AllMenusClosed,
    OptionsMenu(&'static [(&'static str, bool)]),
    SizesMenu(&'static [(&'static str, bool)]),
    SizeLabel(&'static str),
    PrimaryLabel(Group, &'static str),
    Disabled(Group, bool),
    Busy(Group, bool),
    Selected(Group, bool),
}

/// Drive a mounted `DropdownButton` panel on one host.
pub(super) trait DropdownButtonPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
