//! Define shared `OtpInput` live acceptance actions, checks, and panel driver trait.

use std::future::Future;

/// Identify one live input action on the `OtpInput` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Input {
    /// Tap an interactive control by its element identifier.
    Tap(&'static str),
    /// Attempt to tap a disabled control by its element identifier.
    TryTapDisabled(&'static str),
    /// Type American Standard Code for Information Interchange (ASCII) digits one keystroke at a time into the One-Time Password (OTP) field.
    TypeDigits(&'static str, &'static str),
    /// Press Backspace once inside the named OTP field.
    Backspace(&'static str),
    /// Toggle the host light and dark appearance mode.
    ToggleTheme,
}

/// Identify one live observation on the `OtpInput` Explorer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Check {
    /// Verify a named element is visible inside the viewport.
    Visible(&'static str),
    /// Verify a named element is absent from the active tree.
    Absent(&'static str),
    /// Verify a named element displays exact text.
    Text(&'static str, &'static str),
    /// Verify a named element is disabled.
    Disabled(&'static str),
    /// Verify the host dark mode matches the expected boolean.
    ThemeDark(bool),
}

/// Drive the `OtpInput` Explorer panel on Web, Android, or Apple iPhone Operating System (iOS).
pub(super) trait LiveOtpInputPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
