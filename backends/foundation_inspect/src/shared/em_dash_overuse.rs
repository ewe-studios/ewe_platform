//! Evaluate em-dash saturation in recorded body copy.
//!
//! Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
//! <https://github.com/pbakaus/impeccable>

use serde_json::json;

use super::{CheckResult, Finding, RuleSettings, Severity, Snapshot, Status};

pub(super) const ID: &str = "em-dash-overuse";

pub(super) fn evaluate(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        ID,
        snapshot,
        Status::Pass,
        Severity::Advisory,
        json!({"separator_count": snapshot.body_copy.as_ref().map(|copy| copy.separator_count)}),
    );
    if super::native_window_surface(&snapshot.surface) {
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

    if !copy.separator_limits.is_empty() {
        result.status = Status::Unknown;
        result.inputs["separator_limits"] = json!(copy.separator_limits);
        result
            .notes
            .push("The list separator count is incomplete.".into());
        return result;
    }

    let text = collapse_whitespace(&copy.text);
    let adjusted = count_dashes(&text).saturating_sub(copy.separator_count as usize);
    let text_len = text.encode_utf16().count();
    if adjusted == 0
        || adjusted < settings.em_dash_floor as usize
        || text_len > adjusted.saturating_mul(settings.em_dash_chars_per_dash as usize)
    {
        return result;
    }

    result.status = Status::Advisory;
    result.findings.push(Finding {
        check: ID.into(),
        severity: Severity::Advisory,
        message: "Body copy saturates with em dashes.".into(),
        selector: None,
        target_identity: snapshot
            .document
            .as_ref()
            .unwrap_or(&snapshot.target)
            .clone(),
        file: matches!(snapshot.surface.as_str(), "html" | "svg").then(|| snapshot.target.clone()),
        line: 0,
        snippet: Some(format!("{adjusted} em-dashes in body text")),
        values: json!({
            "count": adjusted,
            "textLengthUtf16": text_len,
            "densityCharsPerDash": text_len / adjusted,
        }),
        advisory: true,
    });
    result
}

fn collapse_whitespace(text: &str) -> String {
    let mut compressed = String::with_capacity(text.len());
    let mut in_space = false;
    for character in text.chars() {
        let space = super::javascript_space(character);
        if !space {
            compressed.push(character);
        } else if !in_space {
            compressed.push(' ');
        }
        in_space = space;
    }
    compressed
}

fn count_dashes(text: &str) -> usize {
    let mut input = text.chars().peekable();
    let mut previous = None;
    let mut count = 0;
    while let Some(character) = input.next() {
        if !matches!(character, '—' | '-') {
            previous = Some(character);
            continue;
        }
        let mut run = 1;
        while input.next_if_eq(&character).is_some() {
            run += 1;
        }
        if character == '—' {
            count += if run == 2 { 1 } else { run };
        } else if run == 2
            && input
                .peek()
                .is_some_and(|next| !super::javascript_space(*next))
            || run == 3
                && previous.is_some_and(char::is_alphanumeric)
                && input.peek().is_some_and(|next| next.is_alphanumeric())
        {
            count += 1;
        }
        previous = Some(character);
    }
    count
}
