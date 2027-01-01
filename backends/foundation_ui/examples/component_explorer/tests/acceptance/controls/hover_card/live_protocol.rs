//! Define shared `HoverCard` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one gallery section card in the `HoverCard` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SectionCard {
    Default,
    RichContent,
    LongContent,
    Timing,
    Position,
}

impl SectionCard {
    pub(super) const ALL: [Self; 5] = [
        Self::Default,
        Self::RichContent,
        Self::LongContent,
        Self::Timing,
        Self::Position,
    ];

    /// Return the heading element identifier and expected text.
    pub(super) const fn heading(self) -> (&'static str, &'static str) {
        match self {
            Self::Default => ("hover-card-heading-1", "Default"),
            Self::RichContent => ("hover-card-heading-2", "Rich Content"),
            Self::LongContent => ("hover-card-heading-3", "Long Content"),
            Self::Timing => ("hover-card-heading-4", "Timing"),
            Self::Position => ("hover-card-heading-5", "Position"),
        }
    }

    /// Return the caption element identifier and expected text.
    pub(super) const fn caption(self) -> (&'static str, &'static str) {
        match self {
            Self::Default => (
                "hover-card-caption-1",
                "Shows supporting information without changing the current view.",
            ),
            Self::RichContent => (
                "hover-card-caption-2",
                "Cards can contain avatars, typography, and structured details.",
            ),
            Self::LongContent => (
                "hover-card-caption-3",
                "Bound the body and give the overflow one scroll owner, so a long card keeps its footprint.",
            ),
            Self::Timing => (
                "hover-card-caption-4",
                "Open and close delays can match the interaction context.",
            ),
            Self::Position => (
                "hover-card-caption-5",
                "Content can anchor to each side of its trigger.",
            ),
        }
    }

    /// Return the frame element identifier for this section card.
    pub(super) const fn frame_id(self) -> &'static str {
        match self {
            Self::Default => "hover-card-frame-1",
            Self::RichContent => "hover-card-frame-2",
            Self::LongContent => "hover-card-frame-3",
            Self::Timing => "hover-card-frame-4",
            Self::Position => "hover-card-frame-5",
        }
    }
}

/// Describe the expected edge of a revealed hover card relative to its trigger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(
    dead_code,
    reason = "Web verifies placement geometry while touch hosts keep desktop hover cards hidden"
)]
pub(super) enum CardSide {
    Top,
    Bottom,
}

/// Describe one user action on the live `HoverCard` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Observe,
    Hover(&'static str),
    ToggleTheme,
}

/// Describe one expected observable state of the live `HoverCard` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Check {
    Title(&'static str),
    Description(&'static str),
    ElementVisible(&'static str),
    TextEquals(&'static str, &'static str),
    CardHiddenFromTouch(&'static str),
    CardHiddenOnWeb(&'static str),
    CardRevealed {
        trigger_id: &'static str,
        card_id: &'static str,
        text_id: &'static str,
        expected_text: &'static str,
        side: CardSide,
    },
    ThemeDark(bool),
}

/// Drive a mounted `HoverCard` Explorer panel on one live host.
pub(super) trait LiveHoverCardPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
