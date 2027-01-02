//! Define shared `Tabs` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one gallery section card in the `Tabs` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SectionCard {
    Standard,
    Underline,
    Pill,
    Outline,
    Segmented,
    Folder,
    Dynamic,
    Fill,
}

impl SectionCard {
    pub(super) const ALL: [Self; 8] = [
        Self::Standard,
        Self::Underline,
        Self::Pill,
        Self::Outline,
        Self::Segmented,
        Self::Folder,
        Self::Dynamic,
        Self::Fill,
    ];

    /// Return the title element identifier and expected heading text.
    pub(super) const fn title(self) -> (&'static str, &'static str) {
        match self {
            Self::Standard => ("tabs-standard-title", "Tabs"),
            Self::Underline => ("tabs-underline-title", "Underline Tabs"),
            Self::Pill => ("tabs-pill-title", "Pill Tabs"),
            Self::Outline => ("tabs-outline-title", "Outline Tabs"),
            Self::Segmented => ("tabs-segmented-title", "Segmented Tabs"),
            Self::Folder => ("tabs-folder-title", "Folder Tabs"),
            Self::Dynamic => ("tabs-dynamic-title", "Dynamic Tabs"),
            Self::Fill => ("tabs-fill-title", "Filling Space"),
        }
    }

    /// Return the frame element identifier for this section card.
    pub(super) const fn frame_id(self) -> &'static str {
        match self {
            Self::Standard => "tabs-standard-frame",
            Self::Underline => "tabs-underline-frame",
            Self::Pill => "tabs-pill-frame",
            Self::Outline => "tabs-outline-frame",
            Self::Segmented => "tabs-segmented-frame",
            Self::Folder => "tabs-folder-frame",
            Self::Dynamic => "tabs-dynamic-frame",
            Self::Fill => "tabs-fill-frame",
        }
    }
}

/// Identify one size option in the `Tabs` toolbar Size menu.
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
            Self::XSmall => "tabs-size-xsmall",
            Self::Small => "tabs-size-small",
            Self::Medium => "tabs-size-medium",
            Self::Large => "tabs-size-large",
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

/// Identify one width limit option in the `Tabs` toolbar Max width menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WidthOption {
    Unlimited,
    Px60,
    Px90,
    Px120,
    Px160,
}

impl WidthOption {
    /// Return the menu entry identifier for this width limit option.
    pub(super) const fn id(self) -> &'static str {
        match self {
            Self::Unlimited => "tabs-width-unlimited",
            Self::Px60 => "tabs-width-60",
            Self::Px90 => "tabs-width-90",
            Self::Px120 => "tabs-width-120",
            Self::Px160 => "tabs-width-160",
        }
    }

    /// Return the toolbar button text when this width limit is active.
    pub(super) const fn toolbar_label(self) -> &'static str {
        match self {
            Self::Unlimited => "Max width: Unlimited",
            Self::Px60 => "Max width: 60px",
            Self::Px90 => "Max width: 90px",
            Self::Px120 => "Max width: 120px",
            Self::Px160 => "Max width: 160px",
        }
    }
}

/// Describe one user action on the live `Tabs` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Observe,
    OpenSizeMenu,
    ChooseSize(SizeOption),
    OpenWidthMenu,
    ChooseWidth(WidthOption),
    OpenOptionsMenu,
    ToggleShowMore,
    Tap(&'static str),
    TapDisabled(&'static str),
    FocusAndArrowRight(&'static str),
    ActivateFocusedEnter(&'static str),
    ToggleTheme,
}

/// Describe one expected observable state of the live `Tabs` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Check {
    Title(&'static str),
    Description(&'static str),
    ElementVisible(&'static str),
    ElementPresent(&'static str, bool),
    ElementEnabled(&'static str, bool),
    TabSelected(&'static str, bool),
    FocusedId(&'static str),
    TextEquals(&'static str, &'static str),
    MenuChecked(
        &'static str,
        &'static [&'static str],
        &'static [(&'static str, bool)],
    ),
    IsDark(bool),
}

/// Drive a mounted `Tabs` Explorer panel on one live host.
pub(super) trait LiveTabsPanel {
    fn supports_keyboard_roving(&self) -> bool {
        true
    }
    fn sample_overflow_collapsed(&self) -> bool {
        false
    }
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
