//! Keep the digits of a phone field independent of its printed form.

use alloc::string::String;

/// Marks a desktop field that displays a North American phone number.
pub const PHONE_MASK_CLASS: &str = "phone-input-mask";
/// Marks a single-line field that supports selection through its named addon.
pub const SELECTABLE_INPUT_CLASS: &str = "selectable-input";
/// Marks the addon that selects all text in a named field.
pub const SELECT_ALL_INPUT_CLASS: &str = "select-all-input";

/// The ten-digit phone pattern used by the desktop phone field.
pub struct PhoneMask;

const PATTERN: &str = "(999)-999-9999";

impl PhoneMask {
    /// Return the raw digits that fit the mask.
    #[must_use]
    pub fn raw(value: &str) -> String {
        value
            .chars()
            .filter(|digit| digit.is_ascii_digit())
            .take(PATTERN.bytes().filter(|symbol| *symbol == b'9').count())
            .collect()
    }

    /// Display the raw digits with the separators for the entered groups.
    #[must_use]
    pub fn format(value: &str) -> String {
        let raw = Self::raw(value);
        let mut digits = raw.chars().peekable();
        let mut formatted = String::new();
        for symbol in PATTERN.chars() {
            if digits.peek().is_none() {
                break;
            }
            formatted.push(if symbol == '9' {
                digits.next().expect("The current group has a digit")
            } else {
                symbol
            });
        }
        formatted
    }
}
