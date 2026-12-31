//! Define shared `Input` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one gallery section card in the `Input` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SectionCard {
    Default,
    States,
    ContentType,
    Alignment,
    PrefixSuffix,
    ComposedStates,
    Currency,
    PhoneMask,
    MaskPattern,
    Validation,
    ClearOnEscape,
    FocusedValue,
    CustomAppearance,
    ContextMenu,
    TextColor,
    AtomicInlineTokens,
    List,
    Completion,
}

impl SectionCard {
    pub(super) const ALL: [Self; 18] = [
        Self::Default,
        Self::States,
        Self::ContentType,
        Self::Alignment,
        Self::PrefixSuffix,
        Self::ComposedStates,
        Self::Currency,
        Self::PhoneMask,
        Self::MaskPattern,
        Self::Validation,
        Self::ClearOnEscape,
        Self::FocusedValue,
        Self::CustomAppearance,
        Self::ContextMenu,
        Self::TextColor,
        Self::AtomicInlineTokens,
        Self::List,
        Self::Completion,
    ];

    /// Return the frame element identifier for this section card.
    pub(super) const fn frame_id(self) -> &'static str {
        match self {
            Self::Default => "input-default-frame",
            Self::States => "input-states-frame",
            Self::ContentType => "input-content-type-frame",
            Self::Alignment => "input-alignment-frame",
            Self::PrefixSuffix => "input-prefix-suffix-frame",
            Self::ComposedStates => "input-composed-states-frame",
            Self::Currency => "input-currency-sec-frame",
            Self::PhoneMask => "input-phone-sec-frame",
            Self::MaskPattern => "input-pattern-sec-frame",
            Self::Validation => "input-validation-sec-frame",
            Self::ClearOnEscape => "input-escape-sec-frame",
            Self::FocusedValue => "input-focused-sec-frame",
            Self::CustomAppearance => "input-custom-sec-frame",
            Self::ContextMenu => "input-context-sec-frame",
            Self::TextColor => "input-color-sec-frame",
            Self::AtomicInlineTokens => "input-tokens-sec-frame",
            Self::List => "input-list-sec-frame",
            Self::Completion => "input-completion-sec-frame",
        }
    }
}

/// Identify one size choice in the `Input` toolbar Size menu.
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
            Self::XSmall => "input-story-size-xsmall",
            Self::Small => "input-story-size-small",
            Self::Medium => "input-story-size-medium",
            Self::Large => "input-story-size-large",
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

/// Describe one user action on the live `Input` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Observe,
    OpenSizes,
    ChooseSize(SizeOption),
    Tap(&'static str),
    TypeText(&'static str, &'static str),
    SubmitText(&'static str, &'static str),
    ToggleTheme,
}

/// Describe one expected observable state of the live `Input` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Check {
    Title(&'static str),
    SizeLabel(&'static str),
    ElementVisible(&'static str),
    ElementAbsent(&'static str),
    SizesMenu(&'static [(&'static str, bool)]),
    SizeMenuClosed,
    TextEquals(&'static str, &'static str),
    TextContains(&'static str, &'static str),
    FieldValue(&'static str, &'static str),
    FieldEnabled(&'static str, bool),
    FieldMasked(&'static str, bool),
    FieldReadOnly(&'static str, bool),
    FieldPlaceholder(&'static str, &'static str),
    IsDark(bool),
}

/// Drive a mounted `Input` Explorer panel on one live host.
pub(super) trait LiveInputPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
