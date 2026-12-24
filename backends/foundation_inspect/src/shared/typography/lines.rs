//! Evaluate rendered line-box and wrapping geometry rules.
//!
//! Covers `line-length`, `heading-rhythm`, `straggler`, and `unbalanced-heading`.
//!
//! Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
//! <https://github.com/pbakaus/impeccable>

use serde_json::json;

use super::{format_number, js_round, FinePrintTier, WrappingTargetKind};
use crate::shared::{
    collapse_whitespace_trimmed, utf16_prefix, CheckResult, Finding, RuleSettings, Severity,
    Snapshot, Status,
};

pub(crate) const LINE_LENGTH_ID: &str = "line-length";
pub(crate) const HEADING_RHYTHM_ID: &str = "heading-rhythm";
pub(crate) const STRAGGLER_ID: &str = "straggler";
pub(crate) const UNBALANCED_HEADING_ID: &str = "unbalanced-heading";

fn has_wrap_keyword(value: &str, keyword: &str) -> bool {
    value
        .split_whitespace()
        .any(|token| token.eq_ignore_ascii_case(keyword))
}

struct HeadingCandidate {
    tag: String,
    selector: String,
    text: String,
    above: f64,
    below: f64,
}

fn extract_browser_layout_slice<'a, T>(
    snapshot: &'a Snapshot,
    rule_id: &str,
    missing_note: &str,
    getter: impl FnOnce(&'a super::TypographyObservation) -> Option<&'a [T]>,
    result: &mut CheckResult,
) -> Option<&'a [T]> {
    if snapshot.surface != "browser" {
        result.status = Status::Unknown;
        result.notes.push(format!(
            "Rendered layout geometry is unavailable on this surface for {rule_id} evaluation."
        ));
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

fn finalize_line_length_result(result: &mut CheckResult, missing_line_widths: bool) {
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
    } else if missing_line_widths {
        result.status = Status::Unknown;
        result
            .notes
            .push("Rendered line-box widths are missing for one or more prose blocks.".into());
    }
}

fn finalize_straggler_result(
    result: &mut CheckResult,
    missing_line_widths: bool,
    missing_word_rects: bool,
    missing_column_chars: bool,
) {
    if !result.findings.is_empty() {
        result.status = Status::Advisory;
    } else if missing_line_widths {
        result.status = Status::Unknown;
        result
            .notes
            .push("Rendered line widths are missing for straggler evaluation.".into());
    } else if missing_word_rects {
        result.status = Status::Unknown;
        result
            .notes
            .push("Last-word rectangles are missing for straggler evaluation.".into());
    } else if missing_column_chars {
        result.status = Status::Unknown;
        result
            .notes
            .push("Column character density is missing for straggler evaluation.".into());
    }
}

// ---------------------------------------------------------------------------
// 12. line-length
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_line_length(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        LINE_LENGTH_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "line_length_max": settings.line_length_max,
            "overage": settings.line_length_overage,
            "min_long_lines": settings.line_length_min_long_lines,
        }),
    );

    let Some(samples) = extract_browser_layout_slice(
        snapshot,
        LINE_LENGTH_ID,
        "Rendered prose line-box samples are unavailable.",
        |typography| typography.prose_line_boxes.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let mut missing_line_widths = false;

    for sample in samples {
        if !sample.is_reading_block
            || !sample.box_width_px.is_finite()
            || sample.box_width_px <= 0.0
        {
            continue;
        }
        let line_max = sample
            .configured_line_max
            .filter(|value| value.is_finite() && *value > 0.0)
            .unwrap_or(settings.line_length_max);
        if f64::from(sample.own_rendered_chars) <= line_max {
            continue;
        }

        let Some(widths) = sample.own_line_widths_px.as_deref() else {
            missing_line_widths = true;
            continue;
        };
        let positive_widths: Vec<f64> = widths
            .iter()
            .copied()
            .filter(|width| width.is_finite() && *width > 0.0)
            .collect();
        let total_width: f64 = positive_widths.iter().sum();
        if total_width <= 0.0 {
            continue;
        }

        let rendered_chars = f64::from(sample.own_rendered_chars);
        let over_limit = line_max + settings.line_length_overage;
        let long_lines = positive_widths
            .iter()
            .filter(|&&width| rendered_chars * width / total_width > over_limit)
            .count();
        if long_lines < settings.line_length_min_long_lines as usize {
            continue;
        }

        if sample.fine_print_tier == FinePrintTier::Exempt {
            continue;
        }

        let widest = positive_widths.iter().copied().fold(0.0_f64, f64::max);
        let longest_chars = js_round(rendered_chars * widest / total_width);
        let advisory = sample.fine_print_tier == FinePrintTier::Advisory;
        let severity = if advisory {
            Severity::Advisory
        } else {
            Severity::Warning
        };
        let message = format!(
            "~{} chars on {long_lines} of {} rendered lines (aim for <{})",
            format_number(longest_chars),
            positive_widths.len(),
            format_number(line_max),
        );
        let selector = sample.selector.clone().unwrap_or_else(|| "p".into());

        result.findings.push(Finding {
            check: LINE_LENGTH_ID.into(),
            severity,
            message,
            selector: Some(selector.clone()),
            target_identity: selector,
            file: None,
            line: 0,
            snippet: None,
            values: json!({
                "longestChars": longest_chars,
                "longLines": long_lines,
                "renderedLines": positive_widths.len(),
                "lineMax": line_max,
            }),
            advisory,
        });
    }

    finalize_line_length_result(&mut result, missing_line_widths);
    result
}

// ---------------------------------------------------------------------------
// 13. heading-rhythm
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_heading_rhythm(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        HEADING_RHYTHM_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "min_violations": settings.heading_rhythm_min_violations,
            "min_below_px": settings.heading_rhythm_min_below_px,
            "max_below_px": settings.heading_rhythm_max_below_px,
            "min_deficit_px": settings.heading_rhythm_min_deficit_px,
            "crowded_ratio": settings.heading_rhythm_crowded_ratio,
            "even_slack_px": settings.heading_rhythm_even_slack_px,
        }),
    );

    let Some(samples) = extract_browser_layout_slice(
        snapshot,
        HEADING_RHYTHM_ID,
        "Rendered heading gap samples are unavailable.",
        |typography| typography.heading_gaps.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let mut candidates: Vec<HeadingCandidate> = Vec::new();
    for sample in samples {
        let tag = sample.heading_tag.to_ascii_lowercase();
        if !matches!(tag.as_str(), "h2" | "h3" | "h4") {
            continue;
        }
        if sample.inside_small_card || sample.above_separates {
            continue;
        }
        let text = collapse_whitespace_trimmed(&sample.trimmed_text);
        if text.encode_utf16().count() < settings.heading_rhythm_min_text_chars as usize {
            continue;
        }
        let above = sample.above_gap_px;
        let below = sample.below_gap_px;
        if !above.is_finite()
            || !below.is_finite()
            || above < 0.0
            || below < settings.heading_rhythm_min_below_px
            || below > settings.heading_rhythm_max_below_px
        {
            continue;
        }

        let crowded = above < below * settings.heading_rhythm_crowded_ratio
            && (below - above) >= settings.heading_rhythm_min_deficit_px;
        let even_under_prose = !crowded
            && above <= below + settings.heading_rhythm_even_slack_px
            && sample.above_ends_in_prose;

        if crowded || even_under_prose {
            let selector = sample.selector.clone().unwrap_or_else(|| tag.clone());
            candidates.push(HeadingCandidate {
                tag,
                selector,
                text: utf16_prefix(&text, settings.heading_text_limit_utf16 as usize),
                above,
                below,
            });
        }
    }

    if candidates.len() < settings.heading_rhythm_min_violations as usize {
        return result;
    }

    let total = candidates.len();
    for candidate in candidates {
        let above_rounded = js_round(candidate.above);
        let below_rounded = js_round(candidate.below);
        result.findings.push(Finding {
            check: HEADING_RHYTHM_ID.into(),
            severity: Severity::Warning,
            message: format!(
                "{} \"{}\" has {}px above vs {}px below - it reads as bound to the block above ({total} headings on page)",
                candidate.tag,
                candidate.text,
                format_number(above_rounded),
                format_number(below_rounded),
            ),
            selector: Some(candidate.selector.clone()),
            target_identity: candidate.selector,
            file: None,
            line: 0,
            snippet: Some(candidate.text),
            values: json!({
                "abovePx": above_rounded,
                "belowPx": below_rounded,
                "headingsOnPage": total,
            }),
            advisory: false,
        });
    }

    result.status = Status::Fail;
    result
}

// ---------------------------------------------------------------------------
// 14. straggler
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_straggler(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        STRAGGLER_ID,
        snapshot,
        Status::Pass,
        Severity::Advisory,
        json!({
            "max_fill": settings.straggler_max_fill,
            "min_column_chars": settings.straggler_min_column_chars,
            "balance_max_lines": settings.straggler_balance_max_lines,
            "min_words": settings.wrapping_min_words,
        }),
    );

    let Some(samples) = extract_browser_layout_slice(
        snapshot,
        STRAGGLER_ID,
        "Rendered wrapping balance samples are unavailable.",
        |typography| typography.wrapping_balance.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let mut missing = StragglerMissing::default();

    for sample in samples {
        if let Some(finding) = evaluate_straggler_sample(sample, settings, &mut missing) {
            result.findings.push(finding);
        }
    }

    finalize_straggler_result(
        &mut result,
        missing.line_widths,
        missing.word_rects,
        missing.column_chars,
    );
    result
}

#[derive(Default)]
struct StragglerMissing {
    line_widths: bool,
    column_chars: bool,
    word_rects: bool,
}

fn evaluate_straggler_sample(
    sample: &super::WrappingBalanceSample,
    settings: &RuleSettings,
    missing: &mut StragglerMissing,
) -> Option<Finding> {
    if sample.target_kind != WrappingTargetKind::Prose {
        return None;
    }
    if has_wrap_keyword(&sample.text_wrap_value, "pretty") || sample.authored_breaks {
        return None;
    }
    let Some(widths) = sample.line_widths_px.as_deref() else {
        missing.line_widths = true;
        return None;
    };
    if widths.len() < 2
        || (widths.len() <= settings.straggler_balance_max_lines as usize
            && has_wrap_keyword(&sample.text_wrap_value, "balance"))
    {
        return None;
    }

    let widest = widths.iter().copied().fold(0.0_f64, f64::max);
    let &last = widths.last()?;
    if !widest.is_finite()
        || widest <= 0.0
        || !last.is_finite()
        || last > widest * settings.straggler_max_fill
    {
        return None;
    }
    if sample.word_count < settings.wrapping_min_words
        || sample.is_cjk
        || !sample.is_single_face
        || !sample.is_painted
    {
        return None;
    }

    let Some(widest_chars) = sample.estimated_widest_chars else {
        missing.column_chars = true;
        return None;
    };
    if !widest_chars.is_finite() || widest_chars < settings.straggler_min_column_chars {
        return None;
    }

    let Some(share_row) = sample.last_words_share_row else {
        missing.word_rects = true;
        return None;
    };
    if share_row {
        return None;
    }

    let share = last / widest;
    let pct = format_number(js_round(share * 100.0));
    let word = sample
        .last_word
        .as_deref()
        .unwrap_or("word")
        .replace('"', "'");
    let selector = sample.selector.clone().unwrap_or_else(|| "p".into());

    Some(Finding {
        check: STRAGGLER_ID.into(),
        severity: Severity::Advisory,
        message: format!(
            "\"{word}\" alone on the last of {} lines ({pct}% of the measure)",
            widths.len()
        ),
        selector: Some(selector.clone()),
        target_identity: selector,
        file: None,
        line: 0,
        snippet: Some(word.clone()),
        values: json!({
            "lastLineShare": (share * 100.0).round() / 100.0,
            "lines": widths.len(),
            "word": word,
        }),
        advisory: true,
    })
}

// ---------------------------------------------------------------------------
// 15. unbalanced-heading
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_unbalanced_heading(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        UNBALANCED_HEADING_ID,
        snapshot,
        Status::Pass,
        Severity::Advisory,
        json!({
            "max_lines": settings.unbalanced_heading_max_lines,
            "min_tail_ratio": settings.unbalanced_heading_min_tail_ratio,
            "min_column_chars": settings.unbalanced_heading_min_column_chars,
            "min_words": settings.wrapping_min_words,
        }),
    );

    let Some(samples) = extract_browser_layout_slice(
        snapshot,
        UNBALANCED_HEADING_ID,
        "Rendered wrapping balance samples are unavailable.",
        |typography| typography.wrapping_balance.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let mut missing_line_widths = false;
    let mut missing_column_chars = false;

    for sample in samples {
        if sample.target_kind != WrappingTargetKind::Heading {
            continue;
        }
        if has_wrap_keyword(&sample.text_wrap_value, "balance") || sample.authored_breaks {
            continue;
        }
        let Some(widths) = sample.line_widths_px.as_deref() else {
            missing_line_widths = true;
            continue;
        };
        if widths.len() < 2 || widths.len() > settings.unbalanced_heading_max_lines as usize {
            continue;
        }

        let tail = widths[widths.len() - 1];
        let above = widths[widths.len() - 2];
        if !tail.is_finite()
            || !above.is_finite()
            || above <= 0.0
            || tail >= above * settings.unbalanced_heading_min_tail_ratio
        {
            continue;
        }
        if sample.word_count < settings.wrapping_min_words || !sample.is_painted {
            continue;
        }

        if sample.is_single_face {
            let Some(widest_chars) = sample.estimated_widest_chars else {
                missing_column_chars = true;
                continue;
            };
            if !widest_chars.is_finite()
                || widest_chars < settings.unbalanced_heading_min_column_chars
            {
                continue;
            }
        }

        let tail_share = tail / above;
        let pct = format_number(js_round(tail_share * 100.0));
        let selector = sample.selector.clone().unwrap_or_else(|| "h1".into());

        result.findings.push(Finding {
            check: UNBALANCED_HEADING_ID.into(),
            severity: Severity::Advisory,
            message: format!(
                "last of {} lines is {pct}% as wide as the line above",
                widths.len()
            ),
            selector: Some(selector.clone()),
            target_identity: selector,
            file: None,
            line: 0,
            snippet: None,
            values: json!({
                "lines": widths.len(),
                "tailShare": (tail_share * 100.0).round() / 100.0,
            }),
            advisory: true,
        });
    }

    if !result.findings.is_empty() {
        result.status = Status::Advisory;
    } else if missing_line_widths {
        result.status = Status::Unknown;
        result
            .notes
            .push("Rendered line widths are missing for unbalanced-heading evaluation.".into());
    } else if missing_column_chars {
        result.status = Status::Unknown;
        result
            .notes
            .push("Column character density is missing for unbalanced-heading evaluation.".into());
    }
    result
}
