//! Define shared `Alert` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one gallery section card in the `Alert` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SectionCard {
    Default,
    Variants,
    Banner,
    Custom,
}

impl SectionCard {
    pub(super) const ALL: [Self; 4] = [Self::Default, Self::Variants, Self::Banner, Self::Custom];

    /// Return the frame element identifier for this section card.
    pub(super) const fn frame_id(self) -> &'static str {
        match self {
            Self::Default => "alert-default-frame",
            Self::Variants => "alert-variants-frame",
            Self::Banner => "alert-banner-frame",
            Self::Custom => "alert-custom-frame",
        }
    }

    /// Return the heading element identifier and expected text.
    pub(super) const fn heading(self) -> (&'static str, &'static str) {
        match self {
            Self::Default => ("alert-default-heading", "Default"),
            Self::Variants => ("alert-variants-heading", "Variants"),
            Self::Banner => ("alert-banner-heading", "Banner"),
            Self::Custom => ("alert-custom-heading", "Custom icon"),
        }
    }

    /// Return the description element identifier and expected text.
    pub(super) const fn description(self) -> (&'static str, &'static str) {
        match self {
            Self::Default => (
                "alert-default-description",
                "Title, icon, and rich text content.",
            ),
            Self::Variants => (
                "alert-variants-description",
                "Info, success, warning, and error states.",
            ),
            Self::Banner => (
                "alert-banner-description",
                "Full-width and closable alerts.",
            ),
            Self::Custom => ("alert-custom-description", "Custom icon and long content."),
        }
    }
}

/// Identify one density choice in the `Alert` toolbar Size menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SizeOption {
    XSmall,
    Small,
    Medium,
    Large,
}

impl SizeOption {
    /// Return the radio choice identifier for this density option.
    pub(super) const fn id(self) -> &'static str {
        match self {
            Self::XSmall => "alert-size-xsmall",
            Self::Small => "alert-size-small",
            Self::Medium => "alert-size-medium",
            Self::Large => "alert-size-large",
        }
    }

    /// Return the toolbar button text when this density is active.
    pub(super) const fn toolbar_label(self) -> &'static str {
        match self {
            Self::XSmall => "Size: XSmall",
            Self::Small => "Size: Small",
            Self::Medium => "Size: Medium",
            Self::Large => "Size: Large",
        }
    }
}

/// Describe one user action on the live `Alert` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Observe,
    OpenSizes,
    ChooseSize(SizeOption),
    Tap(&'static str),
    ToggleTheme,
}

/// Describe one expected observable state of the live `Alert` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Check {
    Title(&'static str),
    Description(&'static str),
    SizeLabel(&'static str),
    ElementVisible(&'static str),
    ElementPresent(&'static str, bool),
    SizesMenu(&'static [(&'static str, bool)]),
    SizeMenuClosed,
    TextEquals(&'static str, &'static str),
    IsDark(bool),
}

/// Drive a mounted `Alert` Explorer panel on one live host.
pub(super) trait LiveAlertPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
