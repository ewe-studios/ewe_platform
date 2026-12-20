//! Formatting and edit validation for single-line desktop fields.

use alloc::string::String;
#[cfg(feature = "components")]
use alloc::{borrow::Cow, format};

/// Clear the current draft on Escape. Other input fields retain their local value.
pub const CLEAR_ON_ESCAPE: &str = "input-clear-on-escape";
/// The button value names the field to clear.
pub const CLEAR_FIELD: &str = "input-clear-field";
/// Allow keyboard focus without accepting edits.
pub const READ_ONLY: &str = "input-read-only";

/// Describe the kind of content expected by a text field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputPurpose {
    /// Name.
    Name,
    /// Username.
    Username,
    /// Password.
    Password,
    /// New password.
    NewPassword,
    /// One-time code.
    OneTimeCode,
    /// Email.
    Email,
    /// Telephone.
    Telephone,
    /// URL.
    Url,
    /// Credit card number.
    CreditCardNumber,
    /// Credit card expiration.
    CreditCardExpiration,
    /// Credit card security code.
    CreditCardSecurityCode,
    /// Postal code.
    PostalCode,
}

impl InputPurpose {
    #[cfg(feature = "components")]
    pub(crate) const fn class(self) -> &'static str {
        match self {
            Self::Name => "input-purpose-name",
            Self::Username => "input-purpose-username",
            Self::Password => "input-purpose-password",
            Self::NewPassword => "input-purpose-new-password",
            Self::OneTimeCode => "input-purpose-one-time-code",
            Self::Email => "input-purpose-email",
            Self::Telephone => "input-purpose-telephone",
            Self::Url => "input-purpose-url",
            Self::CreditCardNumber => "input-purpose-card",
            Self::CreditCardExpiration => "input-purpose-expiration",
            Self::CreditCardSecurityCode => "input-purpose-security-code",
            Self::PostalCode => "input-purpose-postal-code",
        }
    }
    /// Read the first declared purpose, independent of visual styles.
    #[must_use]
    pub fn from_classes(classes: &str) -> Option<Self> {
        classes
            .split_ascii_whitespace()
            .find_map(|class| match class {
                "input-purpose-name" => Some(Self::Name),
                "input-purpose-username" => Some(Self::Username),
                "input-purpose-password" => Some(Self::Password),
                "input-purpose-new-password" => Some(Self::NewPassword),
                "input-purpose-one-time-code" => Some(Self::OneTimeCode),
                "input-purpose-email" => Some(Self::Email),
                "input-purpose-telephone" => Some(Self::Telephone),
                "input-purpose-url" => Some(Self::Url),
                "input-purpose-card" => Some(Self::CreditCardNumber),
                "input-purpose-expiration" => Some(Self::CreditCardExpiration),
                "input-purpose-security-code" => Some(Self::CreditCardSecurityCode),
                "input-purpose-postal-code" => Some(Self::PostalCode),
                _ => None,
            })
    }
}
/// Mark publicly readable drafts. Masked fields never qualify.
pub const PUBLIC_DRAFT: &str = "input-public-draft";
/// Display the current draft of a focused field that opted into this readout.
pub const FOCUSED_VALUE: &str = "input-focused-value";

/// A format preserves the editable value separately from its presentation.
#[derive(Clone, Copy, Debug)]
pub enum InputFormat<'a> {
    /// Group thousands with commas. Allow at most the requested number of fractional digits.
    Decimal { fraction_digits: usize },
    /// Use A for letters, 9 for digits and # for either. Use punctuation between groups.
    Pattern(&'a str),
    /// Accept decimal digits without a sign, separator or fraction.
    Digits,
    /// Accept only English letters and digits.
    AsciiAlphanumeric,
    /// Accept empty text or a complete floating-point value.
    Float,
}

impl<'a> InputFormat<'a> {
    #[cfg(feature = "components")]
    pub(crate) fn class(self) -> Cow<'static, str> {
        match self {
            Self::Decimal { fraction_digits } => format!("input-decimal-{fraction_digits}").into(),
            Self::Pattern(pattern) => format!("input-pattern-{pattern}").into(),
            Self::Digits => "input-digits".into(),
            Self::AsciiAlphanumeric => "input-alphanumeric".into(),
            Self::Float => "input-float".into(),
        }
    }

    /// Read a field's format independently of its visual styles.
    #[must_use]
    pub fn from_classes(classes: &'a str) -> Option<Self> {
        classes.split_ascii_whitespace().find_map(|class| {
            if class == "input-digits" {
                Some(Self::Digits)
            } else if class == "input-alphanumeric" {
                Some(Self::AsciiAlphanumeric)
            } else if class == "input-float" {
                Some(Self::Float)
            } else if let Some(pattern) = class.strip_prefix("input-pattern-") {
                Some(Self::Pattern(pattern))
            } else {
                let fraction_digits = class.strip_prefix("input-decimal-")?.parse().ok()?;
                Some(Self::Decimal { fraction_digits })
            }
        })
    }

    /// Return the display text for a valid draft, including partial groups.
    /// Return no text for an invalid edit. The caller must keep the previous draft.
    #[must_use]
    pub fn display(self, raw: &str) -> Option<String> {
        if raw.is_empty() {
            return Some(String::new());
        }
        match self {
            Self::Decimal { fraction_digits } => decimal(raw, fraction_digits),
            Self::Pattern(pattern) => pattern_text(raw, pattern),
            Self::Digits => raw.bytes().all(|b| b.is_ascii_digit()).then(|| raw.into()),
            Self::AsciiAlphanumeric => raw
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric())
                .then(|| raw.into()),
            Self::Float => raw.parse::<f32>().ok().map(|_| raw.into()),
        }
    }
}

fn decimal(raw: &str, fraction_digits: usize) -> Option<String> {
    let unsigned = raw.strip_prefix(['-', '+']).unwrap_or(raw);
    let (whole, fraction) = unsigned
        .split_once('.')
        .map_or((unsigned, None), |(a, b)| (a, Some(b)));
    if !whole.bytes().all(|b| b.is_ascii_digit())
        || fraction.is_some_and(|s| {
            fraction_digits == 0
                || s.len() > fraction_digits
                || !s.bytes().all(|b| b.is_ascii_digit())
        })
    {
        return None;
    }
    let mut text = String::from(&raw[..raw.len() - unsigned.len()]);
    for (i, digit) in whole.char_indices() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    if let Some(fraction) = fraction {
        text.push('.');
        text.push_str(fraction);
    }
    Some(text)
}

fn pattern_text(raw: &str, pattern: &str) -> Option<String> {
    let mut text = String::new();
    let mut input = raw.chars().peekable();
    for slot in pattern.chars() {
        let Some(&value) = input.peek() else { break };
        let valid = match slot {
            'A' => value.is_ascii_alphabetic(),
            '9' => value.is_ascii_digit(),
            '#' => value.is_ascii_alphanumeric(),
            literal => {
                text.push(literal);
                continue;
            }
        };
        if !valid {
            return None;
        }
        text.push(input.next()?);
    }
    input.next().is_none().then_some(text)
}

/// Read the byte ranges of atomic labels. Ignore invalid boundaries and empty ranges.
pub fn atomic_ranges<'a>(
    classes: &'a str,
    text: &'a str,
) -> impl Iterator<Item = core::ops::Range<usize>> + 'a {
    classes.split_ascii_whitespace().filter_map(move |class| {
        let (start, end) = class.strip_prefix("input-token-")?.split_once('-')?;
        let range = start.parse().ok()?..end.parse().ok()?;
        text.get(range.clone())
            .filter(|part: &&str| !part.is_empty())
            .map(|_| range)
    })
}
