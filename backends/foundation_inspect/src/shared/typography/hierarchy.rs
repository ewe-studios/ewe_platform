//! Evaluate font face, size floor, and type hierarchy rules.
//!
//! Covers `overused-font`, `flat-type-hierarchy`, `italic-serif-display`,
//! `oversized-h1`, `tiny-text`, and `undersized-ui-text`.
//!
//! Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
//! <https://github.com/pbakaus/impeccable>

use serde_json::json;

use super::{
    format_number, is_brand_font_on_own_domain, js_round, overused_font_name,
    primary_font_from_stack, resolve_serif, strip_font_quotes, FinePrintTier, FontFaceStatus,
    RenderedFontFace, UiTextRole, KNOWN_SERIF_FONTS, OVERUSED_FONTS, OVERUSED_SYSTEM_FACES,
};
use crate::shared::{
    collapse_whitespace_trimmed, utf16_prefix, CheckResult, Finding, RuleSettings, Severity,
    Snapshot, Status,
};

pub(crate) const OVERUSED_FONT_ID: &str = "overused-font";
pub(crate) const FLAT_TYPE_HIERARCHY_ID: &str = "flat-type-hierarchy";
pub(crate) const ITALIC_SERIF_DISPLAY_ID: &str = "italic-serif-display";
pub(crate) const OVERSIZED_H1_ID: &str = "oversized-h1";
pub(crate) const TINY_TEXT_ID: &str = "tiny-text";
pub(crate) const UNDERSIZED_UI_TEXT_ID: &str = "undersized-ui-text";

const TINY_TEXT_SKIP_TAGS: &[&str] = &[
    "sub",
    "sup",
    "code",
    "kbd",
    "samp",
    "var",
    "caption",
    "figcaption",
];

const UI_TEXT_SKIP_TAGS: &[&str] = &["sub", "sup", "option"];

const VALID_HIERARCHY_ROLES: &[&str] = &["h1", "h2", "h3", "h4", "h5", "h6", "body"];

// ---------------------------------------------------------------------------
// 1. overused-font
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_overused_font(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        OVERUSED_FONT_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "min_elements": settings.overused_font_min_elements,
            "min_char_share": settings.overused_font_min_char_share,
        }),
    );

    if !matches!(snapshot.surface.as_str(), "browser" | "html" | "server") {
        result.status = Status::NotApplicable;
        result
            .notes
            .push("This surface does not evaluate HTML or browser font stacks.".into());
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

    let Some(summary) = &typography.font_stacks else {
        result.status = Status::Unknown;
        result
            .notes
            .push("Font stack observations are unavailable.".into());
        return result;
    };

    if snapshot.surface == "browser" {
        evaluate_overused_font_browser(
            snapshot,
            settings,
            typography.hostname.as_deref(),
            summary,
            &mut result,
        );
    } else {
        evaluate_overused_font_static(
            snapshot,
            typography.hostname.as_deref(),
            summary,
            &mut result,
        );
    }

    if !result.findings.is_empty() && result.status == Status::Pass {
        result.status = Status::Fail;
    }
    result
}

struct AggregatedFace {
    name: String,
    element_count: u32,
    boxed_char_share: Option<f64>,
    latin_letter_share: Option<f64>,
    face_proven_unloaded: Option<bool>,
    snippet: Option<String>,
}

fn aggregate_font_faces(summary: &super::FontStackSummary) -> (Vec<AggregatedFace>, u32) {
    let mut aggregated: Vec<AggregatedFace> = Vec::new();
    let mut summed_elements: u32 = 0;

    for face in &summary.faces {
        let Some(primary) = primary_font_from_stack(&face.font_family) else {
            continue;
        };
        summed_elements = summed_elements.saturating_add(face.element_count);
        if let Some(existing) = aggregated.iter_mut().find(|entry| entry.name == primary) {
            existing.element_count = existing.element_count.saturating_add(face.element_count);
            if let (Some(current), Some(added)) = (existing.boxed_char_share, face.boxed_char_share)
            {
                existing.boxed_char_share = Some((current + added).min(1.0));
            }
            if let (Some(current), Some(added)) =
                (existing.latin_letter_share, face.latin_letter_share)
            {
                existing.latin_letter_share = Some((current + added).min(1.0));
            }
            if existing.face_proven_unloaded != Some(false) {
                existing.face_proven_unloaded = face.face_proven_unloaded;
            }
        } else {
            aggregated.push(AggregatedFace {
                name: primary,
                element_count: face.element_count,
                boxed_char_share: face.boxed_char_share,
                latin_letter_share: face.latin_letter_share,
                face_proven_unloaded: face.face_proven_unloaded,
                snippet: face.snippet.clone(),
            });
        }
    }
    (aggregated, summed_elements)
}

fn evaluate_overused_font_browser(
    snapshot: &Snapshot,
    settings: &RuleSettings,
    hostname: Option<&str>,
    summary: &super::FontStackSummary,
    result: &mut CheckResult,
) {
    let (mut aggregated, summed_elements) = aggregate_font_faces(summary);
    let total = if summary.total_text_elements > 0 {
        summary.total_text_elements
    } else {
        summed_elements
    };

    if total < settings.overused_font_min_elements || aggregated.is_empty() {
        return;
    }

    aggregated.sort_by_key(|entry| std::cmp::Reverse(entry.element_count));
    if aggregated.len() > 1 && aggregated[0].element_count == aggregated[1].element_count {
        return;
    }

    let top = &aggregated[0];
    if top.element_count > total {
        result.status = Status::Unknown;
        result
            .notes
            .push("Primary face element count exceeds total text elements.".into());
        return;
    }

    if !OVERUSED_FONTS.contains(&top.name.as_str())
        || is_brand_font_on_own_domain(&top.name, hostname)
    {
        return;
    }

    let Some(boxed_share) = top.boxed_char_share else {
        result.status = Status::Unknown;
        result
            .notes
            .push("Boxed character share is missing for browser font evaluation.".into());
        return;
    };
    if boxed_share < settings.overused_font_min_char_share {
        return;
    }

    let Some(page_is_mostly_cjk) = summary.page_is_mostly_cjk else {
        result.status = Status::Unknown;
        result
            .notes
            .push("CJK page letter share is missing for browser font evaluation.".into());
        return;
    };
    if page_is_mostly_cjk {
        let Some(latin_share) = top.latin_letter_share else {
            result.status = Status::Unknown;
            result
                .notes
                .push("Latin letter share is missing on a mostly CJK page.".into());
            return;
        };
        if latin_share < settings.overused_font_min_char_share {
            return;
        }
    }

    let unloaded_by_flag = top.face_proven_unloaded == Some(true)
        && !OVERUSED_SYSTEM_FACES.contains(&top.name.as_str());
    let unloaded_by_lists = face_never_loaded(
        &top.name,
        summary.document_font_faces.as_deref(),
        summary.rendered_faces.as_deref(),
    );
    if unloaded_by_flag || unloaded_by_lists {
        return;
    }

    let share = f64::from(top.element_count) / f64::from(total);
    let pct = format_number(js_round(share * 100.0));
    result.findings.push(Finding {
        check: OVERUSED_FONT_ID.into(),
        severity: Severity::Warning,
        message: format!("Primary font: {} ({pct}% of text)", top.name),
        selector: None,
        target_identity: snapshot.target.clone(),
        file: None,
        line: 0,
        snippet: top.snippet.clone(),
        values: json!({
            "primaryFont": top.name,
            "share": (share * 100.0).round() / 100.0,
            "totalTextElements": total,
        }),
        advisory: false,
    });
}

fn evaluate_overused_font_static(
    snapshot: &Snapshot,
    hostname: Option<&str>,
    summary: &super::FontStackSummary,
    result: &mut CheckResult,
) {
    let mut seen: Vec<String> = Vec::new();
    for face in &summary.faces {
        let Some(primary) = primary_font_from_stack(&face.font_family) else {
            continue;
        };
        if !OVERUSED_FONTS.contains(&primary.as_str())
            || seen.contains(&primary)
            || is_brand_font_on_own_domain(&primary, hostname)
        {
            continue;
        }
        seen.push(primary.clone());
        result.findings.push(Finding {
            check: OVERUSED_FONT_ID.into(),
            severity: Severity::Warning,
            message: format!("Primary font: {primary}"),
            selector: None,
            target_identity: snapshot.target.clone(),
            file: (snapshot.surface == "html").then(|| snapshot.target.clone()),
            line: face.line.unwrap_or(0),
            snippet: face.snippet.clone(),
            values: json!({
                "primaryFont": primary,
            }),
            advisory: false,
        });
    }
}

fn face_never_loaded(
    font: &str,
    document_faces: Option<&[FontFaceStatus]>,
    rendered_faces: Option<&[RenderedFontFace]>,
) -> bool {
    if OVERUSED_SYSTEM_FACES.contains(&font) {
        return false;
    }
    let (Some(faces), Some(rendered)) = (document_faces, rendered_faces) else {
        return false;
    };
    let names_font = |family: &str| {
        let normalized = strip_font_quotes(family).to_ascii_lowercase();
        overused_font_name(&normalized) == Some(font) || normalized == font
    };
    let measured: Vec<bool> = rendered
        .iter()
        .filter(|entry| names_font(&entry.family))
        .map(|entry| entry.drawn)
        .collect();
    if measured.is_empty() || measured.iter().any(|drawn| *drawn) {
        return false;
    }
    !faces
        .iter()
        .any(|entry| names_font(&entry.family) && entry.status != "error")
}

// ---------------------------------------------------------------------------
// 2. flat-type-hierarchy
// ---------------------------------------------------------------------------

fn collect_settled_roles(
    samples: &[super::RoleSizeSample],
    settings: &RuleSettings,
) -> (Vec<(String, f64)>, usize, usize, Vec<f64>) {
    let mut by_role: Vec<(String, Vec<f64>)> = Vec::new();
    for sample in samples {
        let role = sample.role.to_ascii_lowercase();
        if !VALID_HIERARCHY_ROLES.contains(&role.as_str()) {
            continue;
        }
        let size = js_round(sample.font_size_px * 10.0) / 10.0;
        if !size.is_finite()
            || size < settings.type_hierarchy_min_font_px
            || size >= settings.type_hierarchy_max_font_px
        {
            continue;
        }
        match by_role.iter_mut().find(|(name, _)| *name == role) {
            Some((_, sizes)) => sizes.push(size),
            None => by_role.push((role, vec![size])),
        }
    }

    let mut settled_headings = 0usize;
    let mut dropped_headings = 0usize;
    let mut dropped_sizes: Vec<f64> = Vec::new();
    let mut roles: Vec<(String, f64)> = Vec::new();

    for (role, sizes) in by_role {
        let is_heading = role != "body";
        match dominant_type_role_size(&role, &sizes, settings) {
            Some(size) => {
                if is_heading {
                    settled_headings += sizes.len();
                }
                roles.push((role, size));
            }
            None if is_heading => {
                dropped_headings += sizes.len();
                dropped_sizes.extend(sizes);
            }
            None => {}
        }
    }
    (roles, settled_headings, dropped_headings, dropped_sizes)
}

pub(crate) fn evaluate_flat_type_hierarchy(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        FLAT_TYPE_HIERARCHY_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "min_roles": settings.type_hierarchy_min_roles,
            "min_step_ratio": settings.type_hierarchy_min_step_ratio,
            "near_tie": settings.type_role_near_tie,
            "weight_step": settings.type_hierarchy_weight_step,
            "weight_share": settings.type_hierarchy_weight_share,
        }),
    );

    if !check_html_browser_surface(snapshot, FLAT_TYPE_HIERARCHY_ID, &mut result) {
        return result;
    }

    let Some(samples) = snapshot.typography.as_deref().and_then(|typography| {
        extract_or_unknown(
            typography,
            typography.role_sizes.as_deref(),
            "Role size samples are unavailable.",
            &mut result,
        )
    }) else {
        if snapshot.typography.is_none() {
            mark_missing_typography(&mut result);
        }
        return result;
    };

    let (mut roles, settled_headings, dropped_headings, dropped_sizes) =
        collect_settled_roles(samples, settings);

    if roles.len() < settings.type_hierarchy_min_roles as usize {
        return result;
    }

    let size_of = |name: &str| {
        roles
            .iter()
            .find(|(role, _)| role == name)
            .map(|(_, size)| *size)
    };
    if let (Some(h1), Some(body)) = (size_of("h1"), size_of("body")) {
        if h1 < body {
            return result;
        }
    }

    roles.sort_by(|left, right| {
        left.1
            .partial_cmp(&right.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| left.0.cmp(&right.0))
    });

    let ladder: Vec<f64> = roles.iter().map(|(_, size)| *size).collect();
    let largest_step = largest_adjacent_step(&ladder);
    if largest_step >= settings.type_hierarchy_min_step_ratio {
        return result;
    }

    if dropped_headings > settled_headings
        && dropped_sizes.iter().any(|&extra| {
            let mut candidate = ladder.clone();
            candidate.push(extra);
            candidate.sort_by(|left, right| {
                left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal)
            });
            largest_adjacent_step(&candidate) >= settings.type_hierarchy_min_step_ratio
        })
    {
        return result;
    }

    let weight_separated = type_roles_separated_by_weight(samples, settings);
    push_flat_hierarchy_finding(
        snapshot,
        settings,
        &roles,
        largest_step,
        weight_separated,
        &mut result,
    );
    result
}

fn check_html_browser_surface(
    snapshot: &Snapshot,
    rule_id: &str,
    result: &mut CheckResult,
) -> bool {
    if snapshot.surface == "server" {
        result.status = Status::Unknown;
        result.notes.push(format!(
            "Server response lacks resolved CSS cascade for {rule_id} evaluation."
        ));
        return false;
    }
    if !matches!(snapshot.surface.as_str(), "browser" | "html") {
        result.status = Status::NotApplicable;
        result.notes.push(format!(
            "This surface does not evaluate HTML or browser {rule_id}."
        ));
        return false;
    }
    true
}

fn mark_missing_typography(result: &mut CheckResult) {
    result.status = Status::Unknown;
    result
        .notes
        .push("Typography observations are unavailable.".into());
}

fn extract_or_unknown<'a, T>(
    typography: &'a super::TypographyObservation,
    field: Option<&'a [T]>,
    missing_message: &str,
    result: &mut CheckResult,
) -> Option<&'a [T]> {
    if let Some(reason) = &typography.truncated_reason {
        result.status = Status::Unknown;
        result.notes.push(reason.clone());
        return None;
    }
    if field.is_none() {
        result.status = Status::Unknown;
        result.notes.push(missing_message.into());
    }
    field
}

fn push_flat_hierarchy_finding(
    snapshot: &Snapshot,
    settings: &RuleSettings,
    roles: &[(String, f64)],
    largest_step: f64,
    weight_separated: bool,
    result: &mut CheckResult,
) {
    let role_list: Vec<String> = roles
        .iter()
        .map(|(role, size)| format!("{role} {}px", format_number(*size)))
        .collect();
    let roles_map: serde_json::Map<String, serde_json::Value> = roles
        .iter()
        .map(|(role, size)| (role.clone(), json!(size)))
        .collect();
    let weight_note = if weight_separated {
        "; weight separates headings from body text"
    } else {
        ""
    };
    let snippet = format!(
        "Role sizes: {} (largest adjacent step {:.2}:1; target {}:1{weight_note})",
        role_list.join(", "),
        largest_step,
        format_number(settings.type_hierarchy_min_step_ratio),
    );
    let severity = if weight_separated {
        Severity::Advisory
    } else {
        Severity::Warning
    };
    result.status = if weight_separated {
        Status::Advisory
    } else {
        Status::Fail
    };
    result.severity = severity;
    result.findings.push(Finding {
        check: FLAT_TYPE_HIERARCHY_ID.into(),
        severity,
        message: snippet.clone(),
        selector: None,
        target_identity: snapshot.target.clone(),
        file: (snapshot.surface == "html").then(|| snapshot.target.clone()),
        line: 0,
        snippet: Some(snippet),
        values: json!({
            "largestStep": (largest_step * 100.0).round() / 100.0,
            "target": settings.type_hierarchy_min_step_ratio,
            "roles": roles_map,
            "weightSeparated": weight_separated,
        }),
        advisory: weight_separated,
    });
}

fn finalize_mixed_findings(result: &mut CheckResult) {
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
}

fn usize_to_f64_saturating(value: usize) -> f64 {
    f64::from(u32::try_from(value).unwrap_or(u32::MAX))
}

fn dominant_type_role_size(role: &str, samples: &[f64], settings: &RuleSettings) -> Option<f64> {
    let mut counts: Vec<(f64, usize)> = Vec::new();
    for &size in samples {
        match counts
            .iter_mut()
            .find(|(candidate, _)| (*candidate - size).abs() < f64::EPSILON)
        {
            Some((_, count)) => *count += 1,
            None => counts.push((size, 1)),
        }
    }
    counts.sort_by(|left, right| {
        right.1.cmp(&left.1).then_with(|| {
            left.0
                .partial_cmp(&right.0)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });
    if counts.len() > 1 && counts[0].1 == counts[1].1 {
        if role != "h1" {
            return None;
        }
        let top_count = counts[0].1;
        return counts
            .iter()
            .take_while(|(_, count)| *count == top_count)
            .map(|(size, _)| *size)
            .reduce(f64::max);
    }
    if role != "h1"
        && role != "body"
        && counts.len() > 1
        && usize_to_f64_saturating(counts[1].1)
            >= usize_to_f64_saturating(counts[0].1) * (1.0 - settings.type_role_near_tie)
        && counts[1].0 >= counts[0].0 * settings.type_hierarchy_min_step_ratio
    {
        return None;
    }
    counts.first().map(|(size, _)| *size)
}

fn largest_adjacent_step(sorted_sizes: &[f64]) -> f64 {
    let mut step = 1.0_f64;
    for pair in sorted_sizes.windows(2) {
        if pair[0] > 0.0 {
            step = step.max(pair[1] / pair[0]);
        }
    }
    step
}

fn type_roles_separated_by_weight(
    samples: &[super::RoleSizeSample],
    settings: &RuleSettings,
) -> bool {
    let mut body_weights: Vec<(f64, usize)> = Vec::new();
    let mut heading_weights: Vec<f64> = Vec::new();

    for sample in samples {
        let Some(weight) = sample.font_weight else {
            continue;
        };
        if !weight.is_finite() || weight <= 0.0 {
            continue;
        }
        let role = sample.role.to_ascii_lowercase();
        if role == "body" {
            match body_weights
                .iter_mut()
                .find(|(candidate, _)| (*candidate - weight).abs() < f64::EPSILON)
            {
                Some((_, count)) => *count += 1,
                None => body_weights.push((weight, 1)),
            }
        } else if VALID_HIERARCHY_ROLES.contains(&role.as_str()) {
            heading_weights.push(weight);
        }
    }

    if body_weights.is_empty() || heading_weights.is_empty() {
        return false;
    }

    body_weights.sort_by(|left, right| {
        right.1.cmp(&left.1).then_with(|| {
            left.0
                .partial_cmp(&right.0)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });
    let dominant_body_weight = body_weights[0].0;
    let heavy_headings = heading_weights
        .iter()
        .filter(|&&weight| weight >= dominant_body_weight + settings.type_hierarchy_weight_step)
        .count();
    usize_to_f64_saturating(heavy_headings) / usize_to_f64_saturating(heading_weights.len())
        >= settings.type_hierarchy_weight_share
}

// ---------------------------------------------------------------------------
// 3. italic-serif-display
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_italic_serif_display(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        ITALIC_SERIF_DISPLAY_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "min_font_px": settings.italic_serif_min_font_px,
        }),
    );

    if !check_html_browser_surface(snapshot, ITALIC_SERIF_DISPLAY_ID, &mut result) {
        return result;
    }

    let Some(headlines) = snapshot.typography.as_deref().and_then(|typography| {
        extract_or_unknown(
            typography,
            typography.display_headlines.as_deref(),
            "Display headline records are unavailable.",
            &mut result,
        )
    }) else {
        if snapshot.typography.is_none() {
            mark_missing_typography(&mut result);
        }
        return result;
    };

    for record in headlines {
        let tag = record.tag_name.to_ascii_lowercase();
        if tag != "h1" && tag != "h2" {
            continue;
        }
        if !record.font_style.eq_ignore_ascii_case("italic") {
            continue;
        }
        if !record.font_size_px.is_finite()
            || record.font_size_px < settings.italic_serif_min_font_px
        {
            continue;
        }

        let (primary, is_serif) = if let Some(family) = record.font_family.as_deref() {
            resolve_serif(family)
        } else {
            let primary = record
                .primary_family
                .as_deref()
                .map(|name| strip_font_quotes(name).to_ascii_lowercase())
                .filter(|name| !name.is_empty());
            let known = primary
                .as_deref()
                .is_some_and(|name| KNOWN_SERIF_FONTS.contains(&name));
            let serif = known || (primary.is_some() && record.stack_has_generic_serif);
            (primary, serif)
        };

        if !is_serif {
            continue;
        }

        let primary_name = primary.as_deref().unwrap_or("serif");
        let rounded_px = format_number(js_round(record.font_size_px));
        let excerpt = utf16_prefix(
            &collapse_whitespace_trimmed(&record.text),
            settings.heading_text_limit_utf16 as usize,
        );
        let snippet =
            format!("italic serif {tag} ({primary_name}) at {rounded_px}px \"{excerpt}\"");
        let selector = record.selector.clone().unwrap_or_else(|| tag.clone());

        result.findings.push(Finding {
            check: ITALIC_SERIF_DISPLAY_ID.into(),
            severity: Severity::Warning,
            message: format!(
                "The {tag} is italic serif at {rounded_px}px, the generated hero pattern."
            ),
            selector: Some(selector.clone()),
            target_identity: selector,
            file: (snapshot.surface == "html").then(|| snapshot.target.clone()),
            line: record.line.unwrap_or(0),
            snippet: Some(snippet),
            values: json!({
                "tag": tag,
                "fontStyle": "italic",
                "primary": primary_name,
                "fontSizePx": js_round(record.font_size_px),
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
// 4. oversized-h1
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_oversized_h1(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        OVERSIZED_H1_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "min_font_px": settings.oversized_h1_min_font_px,
            "min_chars": settings.oversized_h1_min_chars,
            "min_viewport_height_ratio": settings.oversized_h1_min_viewport_height_ratio,
            "min_viewport_area_ratio": settings.oversized_h1_min_viewport_area_ratio,
        }),
    );

    if !check_html_browser_surface(snapshot, OVERSIZED_H1_ID, &mut result) {
        return result;
    }

    let Some(headlines) = snapshot.typography.as_deref().and_then(|typography| {
        extract_or_unknown(
            typography,
            typography.display_headlines.as_deref(),
            "Display headline records are unavailable.",
            &mut result,
        )
    }) else {
        if snapshot.typography.is_none() {
            mark_missing_typography(&mut result);
        }
        return result;
    };

    for record in headlines {
        if !record.tag_name.eq_ignore_ascii_case("h1") {
            continue;
        }
        if record.below_fold == Some(true) {
            continue;
        }
        if !record.font_size_px.is_finite()
            || record.font_size_px < settings.oversized_h1_min_font_px
        {
            continue;
        }
        let collapsed = collapse_whitespace_trimmed(&record.text);
        let text_len = record
            .text_utf16_len
            .unwrap_or_else(|| u32::try_from(collapsed.encode_utf16().count()).unwrap_or(u32::MAX));
        if text_len < settings.oversized_h1_min_chars {
            continue;
        }

        let mut viewport_detail = String::new();
        if record.viewport_height_ratio.is_some() || record.viewport_area_ratio.is_some() {
            let height_ratio = record.viewport_height_ratio.unwrap_or(0.0);
            let area_ratio = record.viewport_area_ratio.unwrap_or(0.0);
            let dominates = height_ratio >= settings.oversized_h1_min_viewport_height_ratio
                || area_ratio >= settings.oversized_h1_min_viewport_area_ratio;
            if !dominates {
                continue;
            }
            if let Some(ratio) = record.viewport_height_ratio {
                viewport_detail = format!(", {}vh", format_number(js_round(ratio * 100.0)));
            }
        }

        let rounded_px = format_number(js_round(record.font_size_px));
        let excerpt = utf16_prefix(&collapsed, settings.heading_text_limit_utf16 as usize);
        let snippet = format!("{rounded_px}px h1, {text_len} chars{viewport_detail} \"{excerpt}\"");
        let selector = record.selector.clone().unwrap_or_else(|| "h1".into());

        result.findings.push(Finding {
            check: OVERSIZED_H1_ID.into(),
            severity: Severity::Warning,
            message: format!(
                "A {rounded_px}px h1 runs {text_len} characters and dominates the viewport."
            ),
            selector: Some(selector.clone()),
            target_identity: selector,
            file: (snapshot.surface == "html").then(|| snapshot.target.clone()),
            line: record.line.unwrap_or(0),
            snippet: Some(snippet),
            values: json!({
                "fontSizePx": js_round(record.font_size_px),
                "characters": text_len,
                "viewportHeightRatio": record.viewport_height_ratio,
                "viewportAreaRatio": record.viewport_area_ratio,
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
// 5. tiny-text
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_tiny_text(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        TINY_TEXT_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "floor_px": settings.tiny_text_floor_px,
            "min_own_chars": settings.tiny_text_min_own_chars,
            "min_total_chars": settings.tiny_text_min_total_chars,
        }),
    );

    if !check_html_browser_surface(snapshot, TINY_TEXT_ID, &mut result) {
        return result;
    }

    let Some(samples) = snapshot.typography.as_deref().and_then(|typography| {
        extract_or_unknown(
            typography,
            typography.micro_text.as_deref(),
            "Micro-text samples are unavailable.",
            &mut result,
        )
    }) else {
        if snapshot.typography.is_none() {
            mark_missing_typography(&mut result);
        }
        return result;
    };

    let mut missing_svg_scale = false;
    let mut missing_size = false;

    for sample in samples {
        if sample.own_text_utf16_len <= settings.tiny_text_min_own_chars
            || sample.total_text_utf16_len <= settings.tiny_text_min_total_chars
        {
            continue;
        }
        let tag = sample.tag_name.to_ascii_lowercase();
        if TINY_TEXT_SKIP_TAGS.contains(&tag.as_str())
            || sample.is_exempt_context
            || sample.smallprint_tier == FinePrintTier::Exempt
        {
            continue;
        }

        let Some(font_size) = sample.drawn_font_size_px else {
            if sample.is_svg_text || matches!(tag.as_str(), "text" | "tspan" | "textpath") {
                missing_svg_scale = true;
            } else {
                missing_size = true;
            }
            continue;
        };

        if !font_size.is_finite() || font_size <= 0.0 || font_size >= settings.tiny_text_floor_px {
            continue;
        }

        let advisory = sample.smallprint_tier == FinePrintTier::Advisory || sample.is_micro_or_mock;
        let severity = if advisory {
            Severity::Advisory
        } else {
            Severity::Warning
        };
        let size_str = format_number(font_size);
        let floor_str = format_number(settings.tiny_text_floor_px);
        let selector = sample.selector.clone().unwrap_or(tag);

        result.findings.push(Finding {
            check: TINY_TEXT_ID.into(),
            severity,
            message: format!("Body text is {size_str}px, below the {floor_str}px reading floor."),
            selector: Some(selector.clone()),
            target_identity: selector,
            file: (snapshot.surface == "html").then(|| snapshot.target.clone()),
            line: sample.line.unwrap_or(0),
            snippet: Some(format!("{size_str}px body text")),
            values: json!({
                "fontSizePx": font_size,
                "floorPx": settings.tiny_text_floor_px,
            }),
            advisory,
        });
    }

    if !result.findings.is_empty() {
        finalize_mixed_findings(&mut result);
    } else if missing_svg_scale {
        result.status = Status::Unknown;
        result
            .notes
            .push("Static HTML cannot scale SVG text by rendered viewBox ratio.".into());
    } else if missing_size {
        result.status = Status::Unknown;
        result
            .notes
            .push("Drawn font size is unavailable for one or more text samples.".into());
    }
    result
}

// ---------------------------------------------------------------------------
// 6. undersized-ui-text
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_undersized_ui_text(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        UNDERSIZED_UI_TEXT_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "ui_floor_px": settings.ui_text_floor_px,
            "smallprint_floor_px": settings.smallprint_text_floor_px,
            "tolerance_px": settings.ui_text_floor_tolerance_px,
            "min_own_chars": settings.ui_text_min_own_chars,
            "short_own_max_chars": settings.ui_text_short_own_max_chars,
        }),
    );

    if !check_html_browser_surface(snapshot, UNDERSIZED_UI_TEXT_ID, &mut result) {
        return result;
    }

    let Some(samples) = snapshot.typography.as_deref().and_then(|typography| {
        extract_or_unknown(
            typography,
            typography.micro_text.as_deref(),
            "Micro-text samples are unavailable.",
            &mut result,
        )
    }) else {
        if snapshot.typography.is_none() {
            mark_missing_typography(&mut result);
        }
        return result;
    };

    let tolerance_milli = (settings.ui_text_floor_tolerance_px * 1000.0).round();
    let mut missing_size = false;

    for sample in samples {
        if let Some(finding) = evaluate_undersized_ui_sample(
            sample,
            snapshot,
            settings,
            tolerance_milli,
            &mut missing_size,
        ) {
            result.findings.push(finding);
        }
    }

    if !result.findings.is_empty() {
        finalize_mixed_findings(&mut result);
    } else if missing_size {
        result.status = Status::Unknown;
        result
            .notes
            .push("Drawn font size is unavailable for one or more interface text samples.".into());
    }
    result
}

fn evaluate_undersized_ui_sample(
    sample: &super::MicroTextSample,
    snapshot: &Snapshot,
    settings: &RuleSettings,
    tolerance_milli: f64,
    missing_size: &mut bool,
) -> Option<Finding> {
    if sample.own_text_utf16_len < settings.ui_text_min_own_chars {
        return None;
    }
    let tag = sample.tag_name.to_ascii_lowercase();
    if UI_TEXT_SKIP_TAGS.contains(&tag.as_str()) || sample.is_exempt_context {
        return None;
    }

    let in_scope = matches!(
        sample.role_kind,
        UiTextRole::Interactive
            | UiTextRole::Furniture
            | UiTextRole::ButtonBox
            | UiTextRole::ShortOwn
    ) || sample.own_text_utf16_len <= settings.ui_text_short_own_max_chars;
    if !in_scope {
        return None;
    }

    let Some(font_size) = sample.drawn_font_size_px else {
        *missing_size = true;
        return None;
    };
    if !font_size.is_finite() || font_size <= 0.0 || font_size >= settings.ui_text_floor_px {
        return None;
    }

    let is_smallprint = sample.smallprint_tier != FinePrintTier::None;
    let floor = if sample.role_kind != UiTextRole::Interactive && is_smallprint {
        settings.smallprint_text_floor_px
    } else {
        settings.ui_text_floor_px
    };

    let deficit_milli = ((floor - font_size) * 1000.0).round();
    if deficit_milli < tolerance_milli {
        return None;
    }

    let advisory = sample.is_micro_or_mock && sample.role_kind != UiTextRole::Interactive;
    let severity = if advisory {
        Severity::Advisory
    } else {
        Severity::Warning
    };
    let size_str = format_number(font_size);
    let floor_str = format_number(floor);
    let excerpt = sample
        .text
        .as_deref()
        .map_or_default(|text| utf16_prefix(&collapse_whitespace_trimmed(text), 40));
    let message = format!("{size_str}px functional text \"{excerpt}\" (below {floor_str}px floor)");
    let selector = sample.selector.clone().unwrap_or(tag);

    Some(Finding {
        check: UNDERSIZED_UI_TEXT_ID.into(),
        severity,
        message: message.clone(),
        selector: Some(selector.clone()),
        target_identity: selector,
        file: (snapshot.surface == "html").then(|| snapshot.target.clone()),
        line: sample.line.unwrap_or(0),
        snippet: Some(message),
        values: json!({
            "fontSizePx": font_size,
            "floorPx": floor,
        }),
        advisory,
    })
}
