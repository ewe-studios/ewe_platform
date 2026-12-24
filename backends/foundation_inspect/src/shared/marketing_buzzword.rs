//! Evaluate generic marketing buzzwords in recorded body copy.
//!
//! Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
//! <https://github.com/pbakaus/impeccable>

use serde_json::json;

use super::{
    collapse_whitespace_trimmed, javascript_space, native_window_surface, utf16_slice, CheckResult,
    Finding, RuleSettings, Severity, Snapshot, Status,
};

pub(super) const ID: &str = "marketing-buzzword";

/// Closed list of 29 marketing buzzword phrases in fixed tie-break order.
const BUZZWORDS: &[&str] = &[
    "streamline your",
    "empower your",
    "supercharge your",
    "unleash your",
    "unleash the power",
    "leverage the power",
    "built for the modern",
    "trusted by leading",
    "trusted by the world",
    "best-in-class",
    "industry-leading",
    "world-class",
    "enterprise-grade",
    "next-generation",
    "cutting-edge",
    "transform your business",
    "revolutionize",
    "game-changer",
    "game changing",
    "mission-critical",
    "best of breed",
    "future-proof",
    "future proof",
    "seamless experience",
    "seamlessly integrate",
    "drive engagement",
    "drive growth",
    "drive results",
    "harness the power",
];

pub(super) fn evaluate(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "min_count": settings.buzzword_min_count,
            "sample_context_utf16": settings.buzzword_sample_context_utf16,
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

    let text = collapse_whitespace_trimmed(&copy.text);
    let lower = text.to_lowercase();
    let text_len = text.encode_utf16().count();
    let context = settings.buzzword_sample_context_utf16 as usize;

    let mut count = 0usize;
    let mut first_sample = String::new();

    for phrase in BUZZWORDS {
        let mut from = 0usize;
        while let Some(rel) = lower[from..].find(phrase) {
            let match_byte = from + rel;
            count += 1;
            if first_sample.is_empty() {
                let idx = lower[..match_byte].encode_utf16().count();
                let phrase_len = phrase.encode_utf16().count();
                let start = idx.saturating_sub(context);
                let end = (idx + phrase_len + context).min(text_len);
                first_sample = utf16_slice(&text, start, end)
                    .trim_matches(javascript_space)
                    .to_string();
            }
            from = match_byte + phrase.len();
        }
    }

    if count < settings.buzzword_min_count as usize || count == 0 {
        return result;
    }

    result.status = Status::Fail;
    result.findings.push(Finding {
        check: ID.into(),
        severity: Severity::Warning,
        message: "Copy uses a generic marketing buzzword phrase.".into(),
        selector: None,
        target_identity: snapshot
            .document
            .as_ref()
            .unwrap_or(&snapshot.target)
            .clone(),
        file: matches!(snapshot.surface.as_str(), "html" | "svg").then(|| snapshot.target.clone()),
        line: 0,
        snippet: Some(format!(
            "{count} buzzword phrase{}: \"{first_sample}\"",
            if count == 1 { "" } else { "s" }
        )),
        values: json!({
            "count": count,
            "firstSample": first_sample,
        }),
        advisory: false,
    });
    result
}
