//! Evaluate dismissive "X theater" framing phrases in recorded body copy.
//!
//! Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
//! <https://github.com/pbakaus/impeccable>

use serde_json::json;

use super::{
    javascript_space, native_window_surface, CheckResult, Finding, RuleSettings, Severity,
    Snapshot, Status,
};

pub(super) const ID: &str = "theater-slop-phrase";

/// Closed list of 27 dismissive head words before "theater".
const THEATER_DISMISSIVE_HEADS: &[&str] = &[
    "accessibility",
    "accountability",
    "agile",
    "alignment",
    "compliance",
    "diversity",
    "engagement",
    "governance",
    "growth",
    "hiring",
    "hygiene",
    "innovation",
    "inclusion",
    "kindness",
    "leadership",
    "metrics",
    "privacy",
    "process",
    "productivity",
    "quality",
    "safety",
    "security",
    "strategy",
    "sustainability",
    "transparency",
    "trust",
    "wellness",
];

pub(super) fn evaluate(snapshot: &Snapshot, _settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(ID, snapshot, Status::Pass, Severity::Advisory, json!({}));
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

    let Some((head, phrase)) = find_first_theater_phrase(&copy.text) else {
        return result;
    };

    result.status = Status::Advisory;
    result.findings.push(Finding {
        check: ID.into(),
        severity: Severity::Advisory,
        message: "Copy dismisses a practice as theater.".into(),
        selector: None,
        target_identity: snapshot
            .document
            .as_ref()
            .unwrap_or(&snapshot.target)
            .clone(),
        file: matches!(snapshot.surface.as_str(), "html" | "svg").then(|| snapshot.target.clone()),
        line: 0,
        snippet: Some(format!("\"{phrase}\"")),
        values: json!({
            "head": head,
            "phrase": phrase,
        }),
        advisory: true,
    });
    result
}

fn is_word_char(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

/// Find the first `\b(\w+)\s+theater\b` match whose lowercased head word is in the closed list.
fn find_first_theater_phrase(text: &str) -> Option<(String, String)> {
    let mut idx = 0usize;
    while idx < text.len() {
        let ch = text[idx..].chars().next()?;
        if !is_word_char(ch) {
            idx += ch.len_utf8();
            continue;
        }
        let word_start = idx;
        while idx < text.len() {
            let Some(next) = text[idx..].chars().next() else {
                break;
            };
            if is_word_char(next) {
                idx += next.len_utf8();
            } else {
                break;
            }
        }
        let word_end = idx;

        let mut ws_end = word_end;
        while ws_end < text.len() {
            let Some(next) = text[ws_end..].chars().next() else {
                break;
            };
            if javascript_space(next) {
                ws_end += next.len_utf8();
            } else {
                break;
            }
        }
        if ws_end == word_end {
            continue;
        }

        let after_ws = &text[ws_end..];
        let theater_len = "theater".len();
        if after_ws.len() < theater_len {
            continue;
        }
        if !after_ws.is_char_boundary(theater_len) {
            continue;
        }
        if !after_ws[..theater_len].eq_ignore_ascii_case("theater") {
            continue;
        }
        let match_end = ws_end + theater_len;
        if text[match_end..].chars().next().is_some_and(is_word_char) {
            continue;
        }

        let head = text[word_start..word_end].to_lowercase();
        if THEATER_DISMISSIVE_HEADS.contains(&head.as_str()) {
            let phrase = text[word_start..match_end]
                .trim_matches(javascript_space)
                .to_string();
            return Some((head, phrase));
        }
    }
    None
}
