//! Shared avatar fallback text.

use alloc::string::String;

/// Return the first and last initials, or a dot for an empty name.
#[must_use]
pub fn avatar_initials(person: &str) -> String {
    let mut parts = person.split_whitespace();
    let first = parts.next().and_then(|part| part.chars().next());
    let last = parts.last().and_then(|part| part.chars().next());
    let mut initials = first
        .into_iter()
        .chain(last)
        .flat_map(char::to_uppercase)
        .collect::<String>();
    if initials.is_empty() {
        initials.push('•');
    }
    initials
}
