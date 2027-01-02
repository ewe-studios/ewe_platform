//! Define shared `InputGroup` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one live input action on the `InputGroup` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Input {
    /// Tap an interactive control by its element identifier.
    Tap(&'static str),
    /// Attempt to tap a disabled control by its element identifier.
    TryTapDisabled(&'static str),
    /// Replace the text inside an editable input or textarea control.
    TypeText(&'static str, &'static str),
    /// Replace the text inside an input control and press Enter to submit it.
    SubmitText(&'static str, &'static str),
    /// Toggle the host light and dark appearance mode.
    ToggleTheme,
}

/// Identify one live observation on the `InputGroup` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Check {
    /// Verify a named element is visible inside the viewport.
    Visible(&'static str),
    /// Verify a named element is absent from the active tree.
    Absent(&'static str),
    /// Verify a named element displays exact text.
    Text(&'static str, &'static str),
    /// Verify an editable field or textarea holds the expected draft value.
    Draft(&'static str, &'static str),
    /// Verify a named element is disabled.
    Disabled(&'static str),
    /// Verify a named element is enabled.
    Enabled(&'static str),
    /// Verify the host dark mode matches the expected boolean.
    ThemeDark(bool),
}

/// Drive the `InputGroup` Explorer panel on a live host (Web, Android, or iOS).
pub(super) trait LiveInputGroupPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
