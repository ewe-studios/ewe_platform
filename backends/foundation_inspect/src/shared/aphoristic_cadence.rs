//! Evaluate repeated contrast and short-rebuttal aphorisms in recorded body copy.
//!
//! Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
//! <https://github.com/pbakaus/impeccable>

use serde_json::json;

use super::{
    javascript_space, native_window_surface, utf16_prefix, CheckResult, Finding, RuleSettings,
    Severity, Snapshot, Status,
};

pub(super) const ID: &str = "aphoristic-cadence";

pub(super) fn evaluate(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "min_count": settings.aphoristic_min_count,
            "sample_limit_utf16": settings.aphoristic_sample_limit_utf16,
        }),
    );
    if native_window_surface(&snapshot.surface) {
        result.status = Status::Unknown;
        result.notes.push("The body copy is unavailable.".into());
        return result;
    }
    if !matches!(
        snapshot.surface.as_str(),
        "browser" | "server" | "html" | "svg"
    ) {
        result.status = Status::NotApplicable;
        result
            .notes
            .push("This surface does not supply body copy.".into());
        return result;
    }
    let Some(copy) = &snapshot.body_copy else {
        result.status = Status::Unknown;
        result.notes.push("The body copy is unavailable.".into());
        return result;
    };
    if let Some(reason) = &copy.truncated_reason {
        result.status = Status::Unknown;
        result.notes.push(reason.clone());
        return result;
    }

    let text = &copy.text;
    let sample_limit = settings.aphoristic_sample_limit_utf16 as usize;
    let mut contrast_count = 0usize;
    let mut rebuttal_count = 0usize;
    let mut first_sample = String::new();

    // Scan Pattern A ("Not a/an X. Y.") first so it sets the tie-break sample.
    let mut pos = 0usize;
    while pos < text.len() {
        if let Some(end) = match_not_a_contrast(text, pos) {
            contrast_count += 1;
            if first_sample.is_empty() {
                let trimmed = text[pos..end].trim_matches(javascript_space);
                first_sample = utf16_prefix(trimmed, sample_limit);
            }
            pos = end;
        } else {
            pos = next_char_boundary(text, pos);
        }
    }

    // Scan Pattern B ("X. No/Just Y.") second.
    let mut pos = 0usize;
    while pos < text.len() {
        if let Some(end) = match_short_rebuttal(text, pos) {
            rebuttal_count += 1;
            if first_sample.is_empty() {
                let trimmed = text[pos..end].trim_matches(javascript_space);
                first_sample = utf16_prefix(trimmed, sample_limit);
            }
            pos = end;
        } else {
            pos = next_char_boundary(text, pos);
        }
    }

    let count = contrast_count + rebuttal_count;
    if count < settings.aphoristic_min_count as usize || count == 0 {
        return result;
    }

    result.status = Status::Fail;
    result.findings.push(Finding {
        check: ID.into(),
        severity: Severity::Warning,
        message: "Copy repeats a short rebuttal or contrast aphorism.".into(),
        selector: None,
        target_identity: snapshot
            .document
            .as_ref()
            .unwrap_or(&snapshot.target)
            .clone(),
        file: matches!(snapshot.surface.as_str(), "html" | "svg").then(|| snapshot.target.clone()),
        line: 0,
        snippet: Some(format!(
            "{count} aphoristic constructions: \"{first_sample}\""
        )),
        values: json!({
            "count": count,
            "contrastCount": contrast_count,
            "rebuttalCount": rebuttal_count,
            "firstSample": first_sample,
        }),
        advisory: false,
    });
    result
}

/// Match `\bNot an? [a-z][^.!?]{1,40}[.!]\s+[A-Z][^.!?]{1,60}[.!]` starting at `start`.
fn match_not_a_contrast(text: &str, start: usize) -> Option<usize> {
    if !is_word_boundary_before(text, start) {
        return None;
    }
    let rest = &text[start..];
    let after_prefix = if let Some(tail) = rest.strip_prefix("Not a ") {
        start + (rest.len() - tail.len())
    } else {
        let tail = rest.strip_prefix("Not an ")?;
        start + (rest.len() - tail.len())
    };

    let after_first_lower = consume_ascii_lowercase(text, after_first_pos(after_prefix))?;
    let after_first_sentence = consume_clause_to_stop(text, after_first_lower, 1, 40)?;
    let after_ws = consume_whitespace(text, after_first_sentence)?;
    let after_upper = consume_ascii_uppercase(text, after_ws)?;
    consume_clause_to_stop(text, after_upper, 1, 60)
}

/// Match `\b[A-Z][^.!?]{4,80}[.!]\s+(No|Just)\s+[a-z][^.!?]{2,60}[.!]` starting at `start`.
fn match_short_rebuttal(text: &str, start: usize) -> Option<usize> {
    if !is_word_boundary_before(text, start) {
        return None;
    }
    let after_upper = consume_ascii_uppercase(text, start)?;
    let after_first_sentence = consume_clause_to_stop(text, after_upper, 4, 80)?;
    let after_ws1 = consume_whitespace(text, after_first_sentence)?;
    let rest = &text[after_ws1..];
    let after_keyword = if rest.starts_with("No") {
        after_ws1 + 2
    } else if rest.starts_with("Just") {
        after_ws1 + 4
    } else {
        return None;
    };
    let after_ws2 = consume_whitespace(text, after_keyword)?;
    let after_lower = consume_ascii_lowercase(text, after_ws2)?;
    consume_clause_to_stop(text, after_lower, 2, 60)
}

const fn after_first_pos(pos: usize) -> usize {
    pos
}

fn is_word_char(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}

fn is_word_boundary_before(text: &str, start: usize) -> bool {
    text[..start]
        .chars()
        .next_back()
        .is_none_or(|prev| !is_word_char(prev))
}

fn consume_ascii_lowercase(text: &str, pos: usize) -> Option<usize> {
    let ch = text[pos..].chars().next()?;
    if ch.is_ascii_lowercase() {
        Some(pos + ch.len_utf8())
    } else {
        None
    }
}

fn consume_ascii_uppercase(text: &str, pos: usize) -> Option<usize> {
    let ch = text[pos..].chars().next()?;
    if ch.is_ascii_uppercase() {
        Some(pos + ch.len_utf8())
    } else {
        None
    }
}

fn consume_clause_to_stop(text: &str, pos: usize, min: usize, max: usize) -> Option<usize> {
    for (count, (offset, ch)) in text[pos..].char_indices().enumerate() {
        if matches!(ch, '.' | '!') {
            return (count >= min && count <= max).then_some(pos + offset + ch.len_utf8());
        }
        if ch == '?' || count >= max {
            return None;
        }
    }
    None
}

fn consume_whitespace(text: &str, pos: usize) -> Option<usize> {
    let mut end = pos;
    for (offset, ch) in text[pos..].char_indices() {
        if javascript_space(ch) {
            end = pos + offset + ch.len_utf8();
        } else {
            break;
        }
    }
    (end > pos).then_some(end)
}

fn next_char_boundary(text: &str, pos: usize) -> usize {
    text[pos..]
        .chars()
        .next()
        .map_or(text.len(), |ch| pos + ch.len_utf8())
}
