//! Validate a whole number without changing the text in the input field.

use core::ops::RangeInclusive;

/// The reason a whole number cannot be accepted.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WholeNumberError {
    /// The value has no digits, has extra text, or uses invalid groups.
    InvalidFormat,
    /// The number is outside the allowed range.
    OutOfRange,
}

/// Digits and grouping symbols for a whole number in the current locale.
#[derive(Clone, Copy, Debug)]
pub struct WholeNumberFormat {
    separators: &'static [char],
    zero_digit: char,
}

impl WholeNumberFormat {
    /// Use groups of three and a contiguous set of ten decimal digits.
    /// ASCII digits are also accepted when the locale uses other digits.
    #[must_use]
    pub const fn new(separators: &'static [char], zero_digit: char) -> Self {
        Self {
            separators,
            zero_digit,
        }
    }

    /// Parse all of the draft and check its inclusive range.
    /// Leave the original draft available for correction.
    /// # Errors
    /// Return an error for a malformed draft or a value outside the range.
    pub fn parse(self, draft: &str, allowed: RangeInclusive<u64>) -> Result<u64, WholeNumberError> {
        let text = draft.trim_matches(|symbol: char| {
            symbol.is_whitespace() && !self.separators.contains(&symbol)
        });
        let separator = text.chars().find(|symbol| self.separators.contains(symbol));
        let mut number = Some(0_u64);
        if let Some(separator) = separator {
            for (index, group) in text.split(separator).enumerate() {
                let width = group.chars().count();
                if width == 0 || width > 3 || (index != 0 && width != 3) {
                    return Err(WholeNumberError::InvalidFormat);
                }
                number = self.append_group(number, group)?;
            }
        } else {
            number = self.append_group(number, text)?;
        }
        number
            .filter(|value| allowed.contains(value))
            .ok_or(WholeNumberError::OutOfRange)
    }

    fn append_group(
        self,
        value: Option<u64>,
        group: &str,
    ) -> Result<Option<u64>, WholeNumberError> {
        if group.is_empty() {
            return Err(WholeNumberError::InvalidFormat);
        }
        group.chars().try_fold(value, |value, symbol| {
            let digit = symbol
                .to_digit(10)
                .or_else(|| {
                    u32::from(symbol)
                        .checked_sub(u32::from(self.zero_digit))
                        .filter(|digit| *digit < 10)
                })
                .ok_or(WholeNumberError::InvalidFormat)?;
            Ok(value.and_then(|value| value.checked_mul(10)?.checked_add(u64::from(digit))))
        })
    }
}
