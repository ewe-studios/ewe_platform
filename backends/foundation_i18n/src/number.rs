//! Locale-aware whole-number parsing and formatting without `std`.

use alloc::{string::String, vec::Vec};
use core::{fmt, ops::RangeInclusive};

/// The reason a whole-number string cannot be parsed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NumberError {
    /// The input contains no digits after trimming whitespace.
    Empty,
    /// The input contains invalid characters or malformed digit groups.
    Invalid,
    /// The parsed value falls outside the allowed range.
    OutOfRange,
}

impl fmt::Display for NumberError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("number input is empty"),
            Self::Invalid => formatter.write_str("number input is invalid"),
            Self::OutOfRange => formatter.write_str("number is out of range"),
        }
    }
}

impl core::error::Error for NumberError {}

/// Digits, grouping separators, and decimal separator for a locale.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NumberFormat {
    grouping_separators: &'static [char],
    zero_digit: char,
    decimal_separator: Option<char>,
}

impl Default for NumberFormat {
    fn default() -> Self {
        Self::new(&[','], '0', Some('.'))
    }
}

impl NumberFormat {
    /// Creates a number format with explicit grouping, digit, and decimal rules.
    #[must_use]
    pub const fn new(
        grouping_separators: &'static [char],
        zero_digit: char,
        decimal_separator: Option<char>,
    ) -> Self {
        Self {
            grouping_separators,
            zero_digit,
            decimal_separator,
        }
    }

    /// Resolves a Best Current Practice 47 (BCP-47) tag with base-language fallback.
    #[must_use]
    pub fn for_locale(tag: &str) -> Self {
        let base = tag.trim().split(['-', '_']).next().unwrap_or("");
        if base.eq_ignore_ascii_case("en")
            || base.eq_ignore_ascii_case("zh")
            || base.eq_ignore_ascii_case("ja")
        {
            return Self::new(&[','], '0', Some('.'));
        }
        if base.eq_ignore_ascii_case("fr") {
            return Self::new(&['\u{202f}', '\u{00a0}'], '0', Some(','));
        }
        if base.eq_ignore_ascii_case("de")
            || base.eq_ignore_ascii_case("es")
            || base.eq_ignore_ascii_case("it")
            || base.eq_ignore_ascii_case("pt")
        {
            return Self::new(&['.'], '0', Some(','));
        }
        if base.eq_ignore_ascii_case("ar") {
            return Self::new(&['\u{066c}'], '٠', Some('\u{066b}'));
        }
        if base.eq_ignore_ascii_case("fa") {
            return Self::new(&['\u{066c}'], '۰', Some('\u{066b}'));
        }
        if base.eq_ignore_ascii_case("hi") {
            return Self::new(&[','], '०', Some('.'));
        }
        Self::default()
    }

    /// Returns the accepted grouping separators, with the primary separator first.
    #[must_use]
    pub const fn grouping_separators(self) -> &'static [char] {
        self.grouping_separators
    }

    /// Returns the zero digit character for this locale.
    #[must_use]
    pub const fn zero_digit(self) -> char {
        self.zero_digit
    }

    /// Returns the optional decimal separator for this locale.
    #[must_use]
    pub const fn decimal_separator(self) -> Option<char> {
        self.decimal_separator
    }

    /// Parses a whole number in `allowed` using locale or ASCII digits.
    /// Leading and trailing non-separator whitespace is trimmed.
    ///
    /// # Errors
    /// Returns [`NumberError`] when the input is empty, invalid, or out of range.
    pub fn parse_u64(self, input: &str, allowed: RangeInclusive<u64>) -> Result<u64, NumberError> {
        let text = input.trim_matches(|symbol: char| {
            symbol.is_whitespace() && !self.grouping_separators.contains(&symbol)
        });
        if text.is_empty() {
            return Err(NumberError::Empty);
        }

        let separator = text
            .chars()
            .find(|symbol| self.grouping_separators.contains(symbol));
        let mut number = Some(0_u64);
        if let Some(separator) = separator {
            for (index, group) in text.split(separator).enumerate() {
                let width = group.chars().count();
                if width == 0 || width > 3 || (index != 0 && width != 3) {
                    return Err(NumberError::Invalid);
                }
                number = self.append_group(number, group)?;
            }
        } else {
            number = self.append_group(number, text)?;
        }

        number
            .filter(|value| allowed.contains(value))
            .ok_or(NumberError::OutOfRange)
    }

    /// Formats a whole number with the primary grouping separator and locale digits.
    #[must_use]
    pub fn format_u64(self, value: u64) -> String {
        format_digits(
            value,
            self.zero_digit,
            self.grouping_separators.first().copied(),
        )
    }

    /// Formats a whole number with locale digits and no grouping separators.
    #[must_use]
    pub fn format_u64_plain(self, value: u64) -> String {
        format_digits(value, self.zero_digit, None)
    }

    fn append_group(self, value: Option<u64>, group: &str) -> Result<Option<u64>, NumberError> {
        if group.is_empty() {
            return Err(NumberError::Invalid);
        }
        group.chars().try_fold(value, |acc, symbol| {
            let digit = symbol
                .to_digit(10)
                .or_else(|| {
                    u32::from(symbol)
                        .checked_sub(u32::from(self.zero_digit))
                        .filter(|digit| *digit < 10)
                })
                .ok_or(NumberError::Invalid)?;
            Ok(acc.and_then(|current| current.checked_mul(10)?.checked_add(u64::from(digit))))
        })
    }
}

fn locale_digit(zero_digit: char, digit: u8) -> char {
    char::from_u32(u32::from(zero_digit) + u32::from(digit)).unwrap_or(char::from(b'0' + digit))
}

fn format_digits(mut value: u64, zero_digit: char, separator: Option<char>) -> String {
    if value == 0 {
        let mut output = String::with_capacity(zero_digit.len_utf8());
        output.push(locale_digit(zero_digit, 0));
        return output;
    }

    let mut reversed = Vec::with_capacity(26);
    let mut digits = 0_usize;
    while value > 0 {
        if digits > 0 && digits.is_multiple_of(3) {
            if let Some(sep) = separator {
                reversed.push(sep);
            }
        }
        let digit = u8::try_from(value % 10).unwrap_or(0);
        reversed.push(locale_digit(zero_digit, digit));
        value /= 10;
        digits += 1;
    }
    reversed.into_iter().rev().collect()
}
