//! Evaluate tracking, leading, casing, and justification rules.
//!
//! Covers `extreme-negative-tracking`, `wide-tracking`, `tight-leading`,
//! `all-caps-body`, and `justified-text`.
//!
//! Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
//! <https://github.com/pbakaus/impeccable>

use serde_json::json;

use super::{format_number, is_cjk_text, is_word_space_free_script, js_round, LeadingExemption};
use crate::shared::{
    collapse_whitespace_trimmed, utf16_prefix, CheckResult, Finding, RuleSettings, Severity,
    Snapshot, Status,
};

pub(crate) const EXTREME_NEGATIVE_TRACKING_ID: &str = "extreme-negative-tracking";
pub(crate) const WIDE_TRACKING_ID: &str = "wide-tracking";
pub(crate) const TIGHT_LEADING_ID: &str = "tight-leading";
pub(crate) const ALL_CAPS_BODY_ID: &str = "all-caps-body";
pub(crate) const JUSTIFIED_TEXT_ID: &str = "justified-text";

fn extract_spacing_slice<'a, T>(
    snapshot: &'a Snapshot,
    allowed_surfaces: &[&str],
    inapplicable_note: &str,
    missing_note: &str,
    getter: impl FnOnce(&'a super::TypographyObservation) -> Option<&'a [T]>,
    result: &mut CheckResult,
) -> Option<&'a [T]> {
    if !allowed_surfaces.contains(&snapshot.surface.as_str()) {
        result.status = Status::NotApplicable;
        result.notes.push(inapplicable_note.into());
        return None;
    }
    let Some(typography) = snapshot.typography.as_deref() else {
        result.status = Status::Unknown;
        result
            .notes
            .push("Typography observations are unavailable.".into());
        return None;
    };
    if let Some(reason) = &typography.truncated_reason {
        result.status = Status::Unknown;
        result.notes.push(reason.clone());
        return None;
    }
    let Some(samples) = getter(typography) else {
        result.status = Status::Unknown;
        result.notes.push(missing_note.into());
        return None;
    };
    Some(samples)
}

fn finalize_leading_result(
    result: &mut CheckResult,
    missing_line_pitch: bool,
    missing_wrap_state: bool,
) {
    if !result.findings.is_empty() {
        let all_advisory = result.findings.iter().all(|finding| finding.advisory);
        result.status = if all_advisory {
            Status::Advisory
        } else {
            Status::Fail
        };
        result.severity = if all_advisory {
            Severity::Advisory
        } else {
            Severity::Warning
        };
    } else if missing_line_pitch {
        result.status = Status::Unknown;
        result
            .notes
            .push("Line height could not be resolved to pixels.".into());
    } else if missing_wrap_state {
        result.status = Status::Unknown;
        result
            .notes
            .push("Rendered line wrap state is missing for browser leading evaluation.".into());
    }
}

fn finalize_justified_result(
    result: &mut CheckResult,
    unresolved_measure: bool,
    unresolved_lines: bool,
) {
    if !result.findings.is_empty() {
        result.status = Status::Fail;
    } else if unresolved_measure {
        result.status = Status::Unknown;
        result
            .notes
            .push("Column width could not be resolved for justified text.".into());
    } else if unresolved_lines {
        result.status = Status::Unknown;
        result
            .notes
            .push("Multi-line render state could not be resolved for justified text.".into());
    }
}

// ---------------------------------------------------------------------------
// 7. extreme-negative-tracking
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_extreme_negative_tracking(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        EXTREME_NEGATIVE_TRACKING_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "display_font_px": settings.tracking_display_font_px,
            "reading_limit_em": settings.crushed_tracking_em,
            "display_limit_em": settings.crushed_tracking_em_display,
            "min_total_chars": settings.tracking_min_total_chars,
        }),
    );

    let Some(samples) = extract_spacing_slice(
        snapshot,
        &["browser", "html"],
        "This surface does not evaluate HTML or browser letter spacing.",
        "Tracking measurements are unavailable.",
        |typography| typography.tracking.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let mut unresolved = false;

    for sample in samples {
        if !sample.has_direct_text_gt_10
            || sample.total_text_utf16_len <= settings.tracking_min_total_chars
            || !sample.font_size_px.is_finite()
            || sample.font_size_px <= 0.0
        {
            continue;
        }
        if sample.letter_spacing_unresolved {
            unresolved = true;
            continue;
        }
        let Some(letter_spacing_px) = sample.letter_spacing_px else {
            continue;
        };
        if !letter_spacing_px.is_finite() || letter_spacing_px >= 0.0 {
            continue;
        }

        let tracking_em = letter_spacing_px / sample.font_size_px;
        let limit = if sample.font_size_px >= settings.tracking_display_font_px {
            settings.crushed_tracking_em_display
        } else {
            settings.crushed_tracking_em
        };
        if tracking_em >= limit {
            continue;
        }

        let collapsed = sample
            .text
            .as_deref()
            .map_or_default(collapse_whitespace_trimmed);
        if sample.is_mostly_cjk || (!collapsed.is_empty() && is_cjk_text(&collapsed)) {
            continue;
        }

        let size_str = format_number(sample.font_size_px);
        let excerpt = utf16_prefix(&collapsed, 40);
        let snippet = format!("letter-spacing: {tracking_em:.2}em at {size_str}px \"{excerpt}\"");
        let selector = sample.selector.clone().unwrap_or_else(|| "text".into());

        result.findings.push(Finding {
            check: EXTREME_NEGATIVE_TRACKING_ID.into(),
            severity: Severity::Warning,
            message: format!(
                "The letter spacing is {tracking_em:.2}em at {size_str}px, past the {limit:.2}em limit."
            ),
            selector: Some(selector.clone()),
            target_identity: selector,
            file: (snapshot.surface == "html").then(|| snapshot.target.clone()),
            line: sample.line.unwrap_or(0),
            snippet: Some(snippet),
            values: json!({
                "trackingEm": (tracking_em * 100.0).round() / 100.0,
                "fontSizePx": sample.font_size_px,
                "limitEm": limit,
            }),
            advisory: false,
        });
    }

    if !result.findings.is_empty() {
        result.status = Status::Fail;
    } else if unresolved {
        result.status = Status::Unknown;
        result
            .notes
            .push("Letter spacing could not be resolved to pixels.".into());
    }
    result
}

// ---------------------------------------------------------------------------
// 8. wide-tracking
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_wide_tracking(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        WIDE_TRACKING_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "threshold_em": settings.wide_tracking_em,
            "min_total_chars": settings.tracking_min_total_chars,
        }),
    );

    if !matches!(snapshot.surface.as_str(), "browser" | "html") {
        result.status = Status::NotApplicable;
        result
            .notes
            .push("This surface does not evaluate HTML or browser letter spacing.".into());
        return result;
    }

    let Some(typography) = &snapshot.typography else {
        result.status = Status::Unknown;
        result
            .notes
            .push("Typography observations are unavailable.".into());
        return result;
    };

    if let Some(reason) = &typography.truncated_reason {
        result.status = Status::Unknown;
        result.notes.push(reason.clone());
        return result;
    }

    let Some(samples) = &typography.tracking else {
        result.status = Status::Unknown;
        result
            .notes
            .push("Tracking measurements are unavailable.".into());
        return result;
    };

    let mut unresolved = false;

    for sample in samples {
        if !sample.has_direct_text_gt_10
            || sample.total_text_utf16_len <= settings.tracking_min_total_chars
            || !sample.font_size_px.is_finite()
            || sample.font_size_px <= 0.0
        {
            continue;
        }
        if sample.letter_spacing_unresolved {
            unresolved = true;
            continue;
        }
        let Some(letter_spacing_px) = sample.letter_spacing_px else {
            continue;
        };
        if !letter_spacing_px.is_finite() || letter_spacing_px <= 0.0 {
            continue;
        }

        let tracking_em = letter_spacing_px / sample.font_size_px;
        if tracking_em <= settings.wide_tracking_em {
            continue;
        }

        let collapsed = sample
            .text
            .as_deref()
            .map_or_default(collapse_whitespace_trimmed);
        if sample.is_caps_or_control_label
            || sample.is_mostly_cjk
            || (!collapsed.is_empty() && is_cjk_text(&collapsed))
        {
            continue;
        }

        let snippet = format!("letter-spacing: {tracking_em:.2}em on body text");
        let selector = sample.selector.clone().unwrap_or_else(|| "text".into());

        result.findings.push(Finding {
            check: WIDE_TRACKING_ID.into(),
            severity: Severity::Warning,
            message: format!(
                "Body text is set at {tracking_em:.2}em, above the {:.2}em limit.",
                settings.wide_tracking_em
            ),
            selector: Some(selector.clone()),
            target_identity: selector,
            file: (snapshot.surface == "html").then(|| snapshot.target.clone()),
            line: sample.line.unwrap_or(0),
            snippet: Some(snippet),
            values: json!({
                "trackingEm": (tracking_em * 100.0).round() / 100.0,
                "thresholdEm": settings.wide_tracking_em,
            }),
            advisory: false,
        });
    }

    if !result.findings.is_empty() {
        result.status = Status::Fail;
    } else if unresolved {
        result.status = Status::Unknown;
        result
            .notes
            .push("Letter spacing could not be resolved to pixels.".into());
    }
    result
}

// ---------------------------------------------------------------------------
// 9. tight-leading
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_tight_leading(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        TIGHT_LEADING_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "min_ratio": settings.tight_leading_min_ratio,
            "display_type_px": settings.leading_display_type_px,
            "min_text_chars": settings.leading_min_text_chars,
        }),
    );

    let Some(samples) = extract_spacing_slice(
        snapshot,
        &["browser", "html", "server"],
        "This surface does not evaluate HTML or browser line height.",
        "Leading measurements are unavailable.",
        |typography| typography.leading.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let mut missing_line_pitch = false;
    let mut missing_wrap_state = false;

    for sample in samples {
        if !sample.has_direct_text
            || sample.total_text_utf16_len <= settings.leading_min_text_chars
            || sample.is_heading
            || !sample.font_size_px.is_finite()
            || sample.font_size_px <= 0.0
            || sample.font_size_px >= settings.leading_display_type_px
        {
            continue;
        }
        if sample.exemption != LeadingExemption::None {
            continue;
        }

        let Some(line_pitch_px) = sample.line_pitch_px else {
            missing_line_pitch = true;
            continue;
        };
        if !line_pitch_px.is_finite() || line_pitch_px <= 0.0 {
            continue;
        }

        let ratio = line_pitch_px / sample.font_size_px;
        let shown = js_round(ratio * 100.0) / 100.0;
        if ratio <= 0.0 || shown >= settings.tight_leading_min_ratio {
            continue;
        }

        match sample.wraps_multiline {
            Some(false) => continue,
            None if snapshot.surface == "browser" => {
                missing_wrap_state = true;
                continue;
            }
            _ => {}
        }

        let severity = if sample.is_fine_print {
            Severity::Advisory
        } else {
            Severity::Warning
        };
        let message = format!(
            "line-height {shown:.2}x (need >={})",
            format_number(settings.tight_leading_min_ratio)
        );
        let selector = sample.selector.clone().unwrap_or_else(|| "p".into());

        result.findings.push(Finding {
            check: TIGHT_LEADING_ID.into(),
            severity,
            message: message.clone(),
            selector: Some(selector.clone()),
            target_identity: selector,
            file: (snapshot.surface == "html").then(|| snapshot.target.clone()),
            line: sample.line.unwrap_or(0),
            snippet: Some(message),
            values: json!({
                "ratio": shown,
                "fontSizePx": sample.font_size_px,
                "lineHeightPx": line_pitch_px,
            }),
            advisory: sample.is_fine_print,
        });
    }

    finalize_leading_result(&mut result, missing_line_pitch, missing_wrap_state);
    result
}

// ---------------------------------------------------------------------------
// 10. all-caps-body
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_all_caps_body(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        ALL_CAPS_BODY_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "min_chars": settings.all_caps_min_chars,
            "min_direct_chars": settings.all_caps_min_direct_chars,
        }),
    );

    if !matches!(snapshot.surface.as_str(), "browser" | "html") {
        result.status = Status::NotApplicable;
        result
            .notes
            .push("This surface does not evaluate HTML or browser uppercase body runs.".into());
        return result;
    }

    let Some(typography) = &snapshot.typography else {
        result.status = Status::Unknown;
        result
            .notes
            .push("Typography observations are unavailable.".into());
        return result;
    };

    if let Some(reason) = &typography.truncated_reason {
        result.status = Status::Unknown;
        result.notes.push(reason.clone());
        return result;
    }

    let Some(samples) = &typography.casing else {
        result.status = Status::Unknown;
        result
            .notes
            .push("Casing run records are unavailable.".into());
        return result;
    };

    for sample in samples {
        if sample.is_heading
            || !sample.text_transform.eq_ignore_ascii_case("uppercase")
            || sample.own_text_utf16_len <= settings.all_caps_min_direct_chars
            || sample.own_text_utf16_len < settings.all_caps_min_chars
        {
            continue;
        }

        let snippet = format!(
            "text-transform: uppercase on {} chars of body text",
            sample.own_text_utf16_len
        );
        let selector = sample.selector.clone().unwrap_or_else(|| "p".into());

        result.findings.push(Finding {
            check: ALL_CAPS_BODY_ID.into(),
            severity: Severity::Warning,
            message: format!(
                "A {}-character run is set in uppercase and reads as a sentence.",
                sample.own_text_utf16_len
            ),
            selector: Some(selector.clone()),
            target_identity: selector,
            file: (snapshot.surface == "html").then(|| snapshot.target.clone()),
            line: sample.line.unwrap_or(0),
            snippet: Some(snippet),
            values: json!({
                "characters": sample.own_text_utf16_len,
                "threshold": settings.all_caps_min_chars,
            }),
            advisory: false,
        });
    }

    if !result.findings.is_empty() {
        result.status = Status::Fail;
    }
    result
}

// ---------------------------------------------------------------------------
// 11. justified-text
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_justified_text(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        JUSTIFIED_TEXT_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "narrow_chars_per_line": settings.justify_narrow_chars_per_line,
            "avg_char_width_em": settings.justify_avg_char_width_em,
        }),
    );

    let Some(samples) = extract_spacing_slice(
        snapshot,
        &["browser", "html", "server"],
        "This surface does not evaluate HTML or browser text justification.",
        "Justification column records are unavailable.",
        |typography| typography.justified.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let mut unresolved_measure = false;
    let mut unresolved_lines = false;

    for sample in samples {
        if !sample.has_direct_text
            || !sample.text_align.eq_ignore_ascii_case("justify")
            || !sample.font_size_px.is_finite()
            || sample.font_size_px <= 0.0
        {
            continue;
        }
        if sample.effective_hyphens.eq_ignore_ascii_case("auto") {
            continue;
        }
        if sample.word_space_free_script
            || sample
                .text
                .as_deref()
                .is_some_and(is_word_space_free_script)
        {
            continue;
        }

        let Some(measure_px) = sample.measure_px else {
            unresolved_measure = true;
            continue;
        };
        if !measure_px.is_finite() || measure_px <= 0.0 {
            continue;
        }

        let chars_per_line =
            measure_px / (sample.font_size_px * settings.justify_avg_char_width_em);
        if chars_per_line > settings.justify_narrow_chars_per_line {
            continue;
        }

        let multi_line = if let Some(flag) = sample.renders_two_lines {
            flag
        } else {
            let text_len = sample.own_text_utf16_len.or_else(|| {
                sample.text.as_deref().map(|text| {
                    u32::try_from(collapse_whitespace_trimmed(text).encode_utf16().count())
                        .unwrap_or(u32::MAX)
                })
            });
            let Some(len) = text_len else {
                unresolved_lines = true;
                continue;
            };
            f64::from(len) > chars_per_line
        };
        if !multi_line {
            continue;
        }

        let selector = sample.selector.clone().unwrap_or_else(|| "p".into());
        result.findings.push(Finding {
            check: JUSTIFIED_TEXT_ID.into(),
            severity: Severity::Warning,
            message: "text-align: justify without hyphens: auto".into(),
            selector: Some(selector.clone()),
            target_identity: selector,
            file: (snapshot.surface == "html").then(|| snapshot.target.clone()),
            line: sample.line.unwrap_or(0),
            snippet: Some("text-align: justify;".into()),
            values: json!({
                "charsPerLine": js_round(chars_per_line),
                "measurePx": js_round(measure_px),
                "fontSizePx": sample.font_size_px,
            }),
            advisory: false,
        });
    }

    finalize_justified_result(&mut result, unresolved_measure, unresolved_lines);
    result
}
