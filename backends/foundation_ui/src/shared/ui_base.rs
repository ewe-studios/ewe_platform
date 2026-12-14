//! Calculate component state without dependencies on signals or host controls.

/// Marks a group whose enabled radio options share one keyboard tab stop.
pub const RADIO_GROUP_CLASS: &str = "ewe-radio-group";

use alloc::{string::String, vec::Vec};

/// The switch value and its availability in the application.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SwitchState {
    /// The committed setting.
    pub checked: bool,
    /// Whether the application accepts a change.
    pub enabled: bool,
}

impl SwitchState {
    /// Commit a different value when changes are enabled.
    /// Return whether the application value changed.
    pub fn request(&mut self, checked: bool) -> bool {
        if !self.enabled || self.checked == checked {
            return false;
        }
        self.checked = checked;
        true
    }
}

/// Selection state for a checkbox or its group.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CheckState {
    /// The item is selected.
    Checked,
    /// The item is clear.
    #[default]
    Unchecked,
    /// Some items in the group are selected.
    Indeterminate,
}

impl CheckState {
    /// Calculate the next state after an allowed activation.
    ///
    /// Select a clear or mixed item. Clear a selected item.
    #[must_use]
    pub const fn activate(self) -> Self {
        match self {
            Self::Checked => Self::Unchecked,
            Self::Unchecked | Self::Indeterminate => Self::Checked,
        }
    }

    /// Calculate the parent state from the selected keys and all group keys.
    ///
    /// Preserve the group contract when the selection contains old keys.
    /// An empty selection is clear. A nonempty selection with every group key is checked.
    #[must_use]
    pub fn for_group<T: Eq>(selected: &[T], all: &[T]) -> Self {
        if selected.is_empty() {
            Self::Unchecked
        } else if all.iter().all(|value| selected.contains(value)) {
            Self::Checked
        } else {
            Self::Indeterminate
        }
    }
}

/// Update the stored keys after an allowed toggle activation.
///
/// Remove the first matching key. If the key is new, append it in multiple mode or replace the selection.
pub fn toggle_selection(selected: &mut Vec<String>, key: &str, multiple: bool) {
    if let Some(index) = selected.iter().position(|value| value == key) {
        selected.remove(index);
    } else {
        if !multiple {
            selected.clear();
        }
        selected.push(String::from(key));
    }
}

/// Convert a slider, progress bar or meter value to a percentage of its range.
///
/// Limit the result to zero through one hundred. Return zero when the range has no positive span.
/// A floating point input of not a number (NaN) can produce NaN.
#[must_use]
pub fn range_percent(value: f64, min: f64, max: f64) -> f64 {
    if max <= min {
        return 0.0;
    }
    (((value - min) / (max - min)) * 100.0).clamp(0.0, 100.0)
}

/// Append a batch of decimal code digits, including fullwidth digits.
/// The result contains only ASCII digits and never exceeds the configured width.
#[must_use]
pub fn append_code_digits(
    current: &str,
    input: &str,
    width: core::num::NonZeroUsize,
) -> Option<String> {
    if input.is_empty() || !current.bytes().all(|digit| digit.is_ascii_digit()) {
        return None;
    }
    let mut code = String::from(current);
    for digit in input.chars() {
        if code.len() >= width.get() {
            return None;
        }
        let digit = match digit {
            '0'..='9' => digit,
            '０'..='９' => char::from_u32(digit as u32 - '０' as u32 + '0' as u32)?,
            _ => return None,
        };
        code.push(digit);
    }
    Some(code)
}
