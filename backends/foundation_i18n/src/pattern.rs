use alloc::collections::BTreeSet;
use core::fmt;

/// An invalid brace or argument in a catalog pattern.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PatternError {
    offset: usize,
}

impl PatternError {
    /// The byte position of the invalid brace.
    #[must_use]
    pub const fn offset(self) -> usize {
        self.offset
    }
}

impl fmt::Display for PatternError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "invalid pattern brace at byte {}", self.offset)
    }
}

impl core::error::Error for PatternError {}

/// Finds the unique named arguments in a catalog pattern.
/// A doubled brace is literal text.
///
/// # Errors
/// Returns the byte position of an invalid brace or name.
pub fn pattern_arguments(pattern: &str) -> Result<BTreeSet<&str>, PatternError> {
    let mut arguments = BTreeSet::new();
    for part in pattern_parts(pattern) {
        if let PatternPart::Argument(name) = part? {
            arguments.insert(name);
        }
    }
    Ok(arguments)
}

pub(super) enum PatternPart<'a> {
    Text(&'a str),
    Argument(&'a str),
}

pub(super) fn pattern_parts(
    pattern: &str,
) -> impl Iterator<Item = Result<PatternPart<'_>, PatternError>> {
    let mut remaining = pattern;
    core::iter::from_fn(move || {
        if remaining.is_empty() {
            return None;
        }
        match remaining.find(['{', '}']) {
            None => return Some(Ok(PatternPart::Text(core::mem::take(&mut remaining)))),
            Some(index) if index > 0 => {
                let (text, rest) = remaining.split_at(index);
                remaining = rest;
                return Some(Ok(PatternPart::Text(text)));
            }
            Some(_) => {}
        }
        for (escaped, literal) in [("{{", "{"), ("}}", "}")] {
            if let Some(rest) = remaining.strip_prefix(escaped) {
                remaining = rest;
                return Some(Ok(PatternPart::Text(literal)));
            }
        }
        let argument = remaining
            .strip_prefix('{')
            .and_then(|body| body.split_once('}'))
            .filter(|(name, _)| {
                !name.is_empty() && !name.contains(|ch: char| ch == '{' || ch.is_whitespace())
            });
        if let Some((name, rest)) = argument {
            remaining = rest;
            return Some(Ok(PatternPart::Argument(name)));
        }
        let offset = pattern.len() - remaining.len();
        remaining = "";
        Some(Err(PatternError { offset }))
    })
}
