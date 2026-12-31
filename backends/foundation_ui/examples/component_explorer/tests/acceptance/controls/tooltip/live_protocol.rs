//! Define shared `Tooltip` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one gallery section card in the `Tooltip` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SectionCard {
    Button,
    ShowDelay,
    Checkbox,
    Radio,
    Switch,
    Toggle,
    Clipboard,
    CustomContent,
    RemovedTrigger,
}

impl SectionCard {
    pub(super) const ALL: [Self; 9] = [
        Self::Button,
        Self::ShowDelay,
        Self::Checkbox,
        Self::Radio,
        Self::Switch,
        Self::Toggle,
        Self::Clipboard,
        Self::CustomContent,
        Self::RemovedTrigger,
    ];

    /// Return the heading element identifier and expected text.
    pub(super) const fn heading(self) -> (&'static str, &'static str) {
        match self {
            Self::Button => ("tooltip-button-heading", "Button"),
            Self::ShowDelay => ("tooltip-show-delay-heading", "Show delay"),
            Self::Checkbox => ("tooltip-checkbox-heading", "Checkbox"),
            Self::Radio => ("tooltip-radio-heading", "Radio"),
            Self::Switch => ("tooltip-switch-heading", "Switch"),
            Self::Toggle => ("tooltip-toggle-heading", "Toggle"),
            Self::Clipboard => ("tooltip-clipboard-heading", "Clipboard"),
            Self::CustomContent => ("tooltip-custom-content-heading", "Custom content"),
            Self::RemovedTrigger => ("tooltip-removed-trigger-heading", "Removed trigger"),
        }
    }

    /// Return the caption element identifier and expected text.
    pub(super) const fn caption(self) -> (&'static str, &'static str) {
        match self {
            Self::Button => (
                "tooltip-button-caption",
                "Prefer the left, bottom, or right side, with an optional keyboard shortcut hint.",
            ),
            Self::ShowDelay => (
                "tooltip-show-delay-caption",
                "Override the delay per trigger. Moving between triggers switches without waiting again.",
            ),
            Self::Checkbox => (
                "tooltip-checkbox-caption",
                "Tooltips work on selection controls.",
            ),
            Self::Radio => ("tooltip-radio-caption", "Explain an individual radio option."),
            Self::Switch => (
                "tooltip-switch-caption",
                "Add context without extending the visible label.",
            ),
            Self::Toggle => (
                "tooltip-toggle-caption",
                "Describe text and icon-only toggles.",
            ),
            Self::Clipboard => ("tooltip-clipboard-caption", "Clarify the copy action."),
            Self::CustomContent => (
                "tooltip-custom-content-caption",
                "Build tooltip content with an action hint.",
            ),
            Self::RemovedTrigger => (
                "tooltip-removed-trigger-caption",
                "Dismiss cleanly when the trigger leaves the view.",
            ),
        }
    }

    /// Return the frame element identifier for this section card.
    pub(super) const fn frame_id(self) -> &'static str {
        match self {
            Self::Button => "tooltip-button-frame",
            Self::ShowDelay => "tooltip-show-delay-frame",
            Self::Checkbox => "tooltip-checkbox-frame",
            Self::Radio => "tooltip-radio-frame",
            Self::Switch => "tooltip-switch-frame",
            Self::Toggle => "tooltip-toggle-frame",
            Self::Clipboard => "tooltip-clipboard-frame",
            Self::CustomContent => "tooltip-custom-content-frame",
            Self::RemovedTrigger => "tooltip-removed-trigger-frame",
        }
    }
}

/// Describe the expected edge of a rendered tooltip relative to its trigger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(
    dead_code,
    reason = "Web checks placement geometry while touch platforms keep desktop tooltips hidden"
)]
pub(super) enum HintSide {
    Top,
    Left,
    Right,
}

/// Describe one user action on the live `Tooltip` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Observe,
    Tap(&'static str),
    Hover(&'static str),
    Focus(&'static str),
    Blur(&'static str),
    ToggleTheme,
}

/// Describe one expected observable state of the live `Tooltip` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Check {
    Title(&'static str),
    Description(&'static str),
    ElementVisible(&'static str),
    ElementPresent(&'static str, bool),
    TextEquals(&'static str, &'static str),
    Checked(&'static str, bool),
    HintHiddenFromTouch(&'static str),
    HintRevealed {
        trigger_id: &'static str,
        hint_id: &'static str,
        expected_text: &'static str,
        side: HintSide,
    },
    HintHiddenOnWeb(&'static str),
    IsDark(bool),
}

/// Drive a mounted `Tooltip` Explorer panel on one live host.
pub(super) trait LiveTooltipPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
