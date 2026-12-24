//! Evaluate skipped levels in an ordered document outline.
//!
//! Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
//! <https://github.com/pbakaus/impeccable>

use serde_json::json;

use super::{CheckResult, Finding, RuleSettings, Severity, Snapshot, Status};

pub(super) const ID: &str = "skipped-heading";

pub(super) fn evaluate(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({"heading_count": snapshot.headings.as_ref().map(Vec::len)}),
    );
    if super::native_window_surface(&snapshot.surface) {
        result.status = Status::Unknown;
        result
            .notes
            .push("The ordered heading list is unavailable.".into());
        return result;
    }
    if !matches!(snapshot.surface.as_str(), "browser" | "server" | "html") {
        result.status = Status::NotApplicable;
        result
            .notes
            .push("This surface has no numbered document outline.".into());
        return result;
    }
    let Some(headings) = snapshot.headings.as_ref().filter(|headings| {
        headings
            .iter()
            .all(|heading| !heading.identity.is_empty() && (1..=6).contains(&heading.level))
    }) else {
        result.status = Status::Unknown;
        result
            .notes
            .push("The ordered heading list is unavailable.".into());
        return result;
    };

    let mut previous = None;
    let mut previous_opens_footer = false;
    for heading in headings {
        let opens_footer = heading.footer.as_ref().is_some_and(|footer| {
            previous.and_then(|previous: &super::Heading| previous.footer.as_ref()) != Some(footer)
        });
        let into_footer = heading.footer.is_some() && (opens_footer || previous_opens_footer);
        let mut skips = false;
        if let Some(previous) = previous {
            let missing_level = previous.level + 1;
            skips = heading.level > missing_level;
            if skips && !into_footer {
                let text = heading_text(&heading.text, settings.heading_text_limit_utf16);
                let previous_text = heading_text(&previous.text, settings.heading_text_limit_utf16);
                result.findings.push(Finding {
                    check: ID.into(),
                    severity: Severity::Warning,
                    message: format!(
                        "<h{}> \"{}\" followed by <h{}> \"{}\" (missing h{})",
                        previous.level, previous_text, heading.level, text, missing_level
                    ),
                    selector: Some(format!("h{}", heading.level)),
                    target_identity: heading.identity.clone(),
                    file: (snapshot.surface == "html").then(|| snapshot.target.clone()),
                    line: heading.line.unwrap_or(0),
                    snippet: Some(text),
                    values: json!({
                        "prevLevel": previous.level,
                        "level": heading.level,
                        "missingLevel": missing_level,
                    }),
                    advisory: false,
                });
            }
        }
        previous_opens_footer = opens_footer && previous.is_some() && !skips;
        previous = Some(heading);
    }
    if !result.findings.is_empty() {
        result.status = Status::Fail;
    }
    result
}

fn heading_text(text: &str, limit: u32) -> String {
    let normalized = text
        .split(super::javascript_space)
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let units = normalized
        .encode_utf16()
        .take(limit as usize)
        .collect::<Vec<_>>();
    String::from_utf16_lossy(&units)
}
