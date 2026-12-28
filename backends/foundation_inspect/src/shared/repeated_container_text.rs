//! Evaluate repeated literal text across distinct spots inside one card-like container.
//!
//! Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
//! <https://github.com/pbakaus/impeccable>

use serde_json::json;

use super::{
    collapse_whitespace_trimmed, utf16_prefix, CheckResult, Finding, RuleSettings, Severity,
    Snapshot, Status,
};

pub(super) const ID: &str = "repeated-container-text";

/// HTML tags eligible to act as card-like containers.
pub(crate) const CONTAINER_TAGS: &[&str] = &[
    "div", "section", "article", "aside", "main", "figure", "form", "fieldset", "details", "li",
];

pub(super) fn evaluate(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "min_occurrences": settings.repeated_text_min_occurrences,
            "min_signatures": settings.repeated_text_min_signatures,
            "min_len_utf16": settings.repeated_text_min_len_utf16,
            "max_len_utf16": settings.repeated_text_max_len_utf16,
            "max_descendants": settings.repeated_text_max_descendants,
        }),
    );

    if !matches!(snapshot.surface.as_str(), "browser" | "server" | "html") {
        result.status = Status::NotApplicable;
        result
            .notes
            .push("This surface has no HTML card containers.".into());
        return result;
    }

    let Some(observation) = &snapshot.containers else {
        result.status = Status::Unknown;
        result
            .notes
            .push("The container tree is unavailable.".into());
        return result;
    };

    if let Some(reason) = &observation.truncated_reason {
        result.status = Status::Unknown;
        result.notes.push(reason.clone());
        return result;
    }

    for container in &observation.containers {
        evaluate_container(snapshot, settings, container, &mut result.findings);
    }

    if !result.findings.is_empty() {
        result.status = Status::Fail;
    }
    result
}

fn evaluate_container(
    snapshot: &Snapshot,
    settings: &RuleSettings,
    container: &super::TextContainer,
    findings: &mut Vec<Finding>,
) {
    let tag_lower = container.tag.to_ascii_lowercase();
    if !CONTAINER_TAGS.contains(&tag_lower.as_str()) {
        return;
    }
    if container.under_skip_region || !container.is_card_like || !container.visible {
        return;
    }
    if container.descendant_count > settings.repeated_text_max_descendants {
        return;
    }

    let min_occurrences = settings.repeated_text_min_occurrences as usize;
    let min_signatures = settings.repeated_text_min_signatures as usize;
    let min_len = settings.repeated_text_min_len_utf16 as usize;
    let max_len = settings.repeated_text_max_len_utf16 as usize;
    let snippet_limit = settings.repeated_text_snippet_limit_utf16 as usize;

    // Group descendant spots by exact cleaned text in first-seen order.
    let mut groups: Vec<(String, Vec<&str>)> = Vec::new();
    for spot in &container.spots {
        if !spot.visible || spot.under_skip_region || spot.is_icon || spot.signature.is_empty() {
            continue;
        }
        let direct = collapse_whitespace_trimmed(&spot.text);
        let len = direct.encode_utf16().count();
        if len < min_len || len > max_len || !direct.bytes().any(|byte| byte.is_ascii_alphabetic())
        {
            continue;
        }
        match groups.iter_mut().find(|(text, _)| *text == direct) {
            Some((_, signatures)) => signatures.push(spot.signature.as_str()),
            None => groups.push((direct, vec![spot.signature.as_str()])),
        }
    }

    for (text, signatures) in &groups {
        if signatures.len() < min_occurrences {
            continue;
        }
        let mut distinct: Vec<&str> = Vec::new();
        for signature in signatures {
            if !distinct.contains(signature) {
                distinct.push(*signature);
            }
        }
        if distinct.len() < min_signatures {
            continue;
        }

        let short_text = utf16_prefix(text, snippet_limit);
        findings.push(Finding {
            check: ID.into(),
            severity: Severity::Warning,
            message: format!(
                "\"{short_text}\" rendered {}x in distinct spots inside {}",
                signatures.len(),
                container.selector
            ),
            selector: Some(container.selector.clone()),
            target_identity: container.selector.clone(),
            file: (snapshot.surface == "html").then(|| snapshot.target.clone()),
            line: container.line.unwrap_or(0),
            snippet: Some(text.clone()),
            values: json!({
                "text": text,
                "occurrences": signatures.len(),
                "distinctSignatures": distinct.len(),
            }),
            advisory: false,
        });
    }
}
