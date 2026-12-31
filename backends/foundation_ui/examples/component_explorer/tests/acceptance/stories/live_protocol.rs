//! Define shared Explorer Stories live acceptance actions, checks, and host driver trait.

use std::future::Future;

/// Identify one live input action on the Explorer Stories catalog or an open story.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Input {
    /// Tap or click a named element identifier.
    Click(&'static str),
    /// Replace the text inside a named input element.
    FillText(&'static str, &'static str),
    /// Replace the text inside a named input element and submit it.
    SubmitText(&'static str, &'static str),
    /// Toggle the host light and dark appearance mode.
    ToggleTheme,
}

/// Identify one live observation on the Explorer Stories catalog or an open story.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Check {
    /// Verify a named element is visible inside the viewport.
    Visible(&'static str),
    /// Verify a named element is absent from the active view hierarchy.
    Absent(&'static str),
    /// Verify a named element displays exact text.
    Text(&'static str, &'static str),
    /// Verify the host dark mode matches the expected boolean.
    ThemeDark(bool),
}

/// Drive the Explorer Stories section on a live host (Web, Android, or iOS).
pub(super) trait LiveStoriesPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
