//! Define shared `Clipboard` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one gallery section card in the `Clipboard` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SectionCard {
    Default,
    WithInput,
}

impl SectionCard {
    pub(super) const ALL: [Self; 2] = [Self::Default, Self::WithInput];

    /// Return the frame element identifier for this section card.
    pub(super) const fn frame_id(self) -> &'static str {
        match self {
            Self::Default => "clipboard-default-frame",
            Self::WithInput => "clipboard-input-frame",
        }
    }

    /// Return the heading element identifier and expected text.
    pub(super) const fn heading(self) -> (&'static str, &'static str) {
        match self {
            Self::Default => ("clipboard-default-title", "Default"),
            Self::WithInput => ("clipboard-input-title", "With Input"),
        }
    }

    /// Return the description element identifier and expected text.
    pub(super) const fn description(self) -> (&'static str, &'static str) {
        match self {
            Self::Default => (
                "clipboard-default-description",
                "Copies a value supplied by the application.",
            ),
            Self::WithInput => (
                "clipboard-input-description",
                "Copies the field's current value.",
            ),
        }
    }
}

/// Identify one `Clipboard` action button in the gallery or preview.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CopyControl {
    Default,
    Suffix,
    Preview,
}

impl CopyControl {
    /// Return the button element identifier for this control.
    pub(super) const fn id(self) -> &'static str {
        match self {
            Self::Default => "clipboard-default-copy",
            Self::Suffix => "clipboard-copy",
            Self::Preview => "gallery-clipboard-copy",
        }
    }
}

/// Describe one user action on the live `Clipboard` panel.
#[derive(Clone, Copy, Debug)]
#[allow(clippy::enum_variant_names)]
pub(super) enum Input {
    SeedClipboard(&'static str),
    EditField(&'static str),
    TapCopy(CopyControl),
    PressEnterCopy(CopyControl),
    AdvanceMs(u64),
    NarrowViewport,
    DefaultViewport,
    OpenPreview,
    EditPreview(&'static str),
    TapPreviewReset,
    TriggerRejectedCopy,
}

/// Describe one expected observable state of the live `Clipboard` panel.
#[derive(Clone, Copy, Debug)]
pub(super) enum Check {
    Title(&'static str),
    Description(&'static str),
    ElementVisible(&'static str),
    TextEquals(&'static str, &'static str),
    InputValue(&'static str, &'static str),
    Icons(&'static str, &'static str),
    NoticeVisible(bool),
    ConfirmationText(&'static str),
    ClipboardText(&'static str),
    ClipboardWriteCount(usize),
    SuffixFitsInRow,
}

/// Drive a mounted `Clipboard` Explorer panel on one live host.
pub(super) trait LiveClipboardPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
