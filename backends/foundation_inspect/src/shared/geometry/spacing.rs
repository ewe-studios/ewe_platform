//! Evaluate spacing, padding, viewport edge, and opening-column rules.
//!
//! Covers `monotonous-spacing`, `cramped-padding`,
//! `body-text-viewport-edge`, and `first-viewport-column-overflow`.
//!
//! Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
//! <https://github.com/pbakaus/impeccable>

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{
    extract_geometry_slice, finalize_warning_or_advisory, format_number, js_round, BoxRect,
};
use crate::shared::{
    collapse_whitespace_trimmed, utf16_prefix, CheckResult, Finding, RuleSettings, Severity,
    Snapshot, Status,
};

pub(crate) const MONOTONOUS_SPACING_ID: &str = "monotonous-spacing";
pub(crate) const CRAMPED_PADDING_ID: &str = "cramped-padding";
pub(crate) const BODY_TEXT_VIEWPORT_EDGE_ID: &str = "body-text-viewport-edge";
pub(crate) const FIRST_VIEWPORT_COLUMN_OVERFLOW_ID: &str = "first-viewport-column-overflow";

const FLUSH_SKIP_TAGS: &[&str] = &[
    "html", "body", "main", "header", "footer", "nav", "article", "aside", "button", "a", "label",
    "summary", "code", "pre", "input", "textarea", "select", "form", "figure", "table", "tbody",
    "thead", "tr", "td", "th",
];

const fn default_true() -> bool {
    true
}

// ---------------------------------------------------------------------------
// Data models for Feature 02
// ---------------------------------------------------------------------------

/// Four side lengths `[top, right, bottom, left]` in Cascading Style Sheets (CSS) pixels (px).
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct SideValues {
    /// Top side distance in CSS px.
    pub top: f64,
    /// Right side distance in CSS px.
    pub right: f64,
    /// Bottom side distance in CSS px.
    pub bottom: f64,
    /// Left side distance in CSS px.
    pub left: f64,
}

impl SideValues {
    /// Create uniform side values.
    #[must_use]
    pub const fn uniform(value: f64) -> Self {
        Self {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }
}

/// Four boolean side flags `[top, right, bottom, left]`.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Four independent box side flags correspond to top, right, bottom, left"
)]
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(default)]
pub struct SideFlags {
    /// Top side active.
    pub top: bool,
    /// Right side active.
    pub right: bool,
    /// Bottom side active.
    pub bottom: bool,
    /// Left side active.
    pub left: bool,
}

impl SideFlags {
    /// Create uniform side flags.
    #[must_use]
    pub const fn uniform(active: bool) -> Self {
        Self {
            top: active,
            right: active,
            bottom: active,
            left: active,
        }
    }
}

/// Authored spacing sample pool for `monotonous-spacing`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct SpacingSampleSet {
    /// Source document or stylesheet path.
    pub target_path: String,
    /// Collected spacing values in CSS px before or after 4 px grid rounding.
    pub samples_px: Vec<f64>,
    /// Optional snippet shown in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
}

/// Padding evaluation shape for `cramped-padding`.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PaddingProbeKind {
    /// Box with its own direct text and measured glyph insets (browser only).
    #[default]
    Measured,
    /// Wrapper without direct text whose child text lands on a visible boundary.
    Flush,
}

/// Container or wrapper probe for `cramped-padding`.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Serialized observation contract carries independent boundary and box flags"
)]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct PaddingProbe {
    /// Measured inset box or flush wrapper shape.
    pub shape_kind: PaddingProbeKind,
    /// Lowercase element tag name.
    pub tag_name: String,
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional source snippet for findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Font size in CSS px (`Some` required for `Measured` shape).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_size_px: Option<f64>,
    /// Box width in CSS px.
    pub box_width_px: f64,
    /// Box height in CSS px.
    pub box_height_px: f64,
    /// Direct text length in Unicode Transformation Format, 16-bit (UTF-16) units.
    pub own_text_utf16_len: u32,
    /// Longest child text length in UTF-16 units for flush wrappers.
    pub child_text_utf16_len: u32,
    /// Declared padding per side in CSS px.
    pub declared_padding_px: SideValues,
    /// Measured glyph inset per side in CSS px (`None` on static HTML).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub measured_inset_px: Option<SideValues>,
    /// Sides with a visible border.
    pub visible_borders: SideFlags,
    /// Sides with a visible outline.
    pub visible_outlines: SideFlags,
    /// Sides bounded by a visible background fill.
    pub visible_background_sides: SideFlags,
    /// Sides insulated by child gap (`>= 4` px) or child padding/margin.
    pub insulated_sides: SideFlags,
    /// Sides where a child overflows past the box by more than `1` px.
    pub overflowing_sides: SideFlags,
    /// Browser-only measured text flush flags per side (`None` on static HTML).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_flush_sides: Option<SideFlags>,
    /// True when display is `inline`.
    pub is_inline: bool,
    /// True when element is `<code>` outside `<pre>`.
    pub is_code_outside_pre: bool,
    /// True when element is positioned `fixed` or `absolute`.
    pub is_positioned: bool,
    /// True when wrapper has child elements.
    #[serde(default = "default_true")]
    pub has_children: bool,
    /// True when element is painted at capture time.
    #[serde(default = "default_true")]
    pub painted_at_capture: bool,
    /// True when element sits inside a drawn product mockup.
    pub in_drawn_mockup: bool,
}

impl Default for PaddingProbe {
    fn default() -> Self {
        Self {
            shape_kind: PaddingProbeKind::Measured,
            tag_name: "div".into(),
            selector: None,
            snippet: None,
            line: None,
            font_size_px: None,
            box_width_px: 0.0,
            box_height_px: 0.0,
            own_text_utf16_len: 0,
            child_text_utf16_len: 0,
            declared_padding_px: SideValues::default(),
            measured_inset_px: None,
            visible_borders: SideFlags::default(),
            visible_outlines: SideFlags::default(),
            visible_background_sides: SideFlags::default(),
            insulated_sides: SideFlags::default(),
            overflowing_sides: SideFlags::default(),
            text_flush_sides: None,
            is_inline: false,
            is_code_outside_pre: false,
            is_positioned: false,
            has_children: true,
            painted_at_capture: true,
            in_drawn_mockup: false,
        }
    }
}

/// Prose block edge span for `body-text-viewport-edge`.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Serialized observation contract carries independent viewport edge flags"
)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct ProseEdgeSpan {
    /// Element tag name (`p`, `li`, or prose block tag).
    pub tag_name: String,
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Text excerpt for finding messages and snippets.
    pub text: String,
    /// Trimmed text length in UTF-16 units (falls back to `text` length when `None`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_utf16_len: Option<u32>,
    /// Rendered element box width in CSS px.
    pub box_width_px: f64,
    /// Effective left text edge in CSS px.
    pub span_left_px: f64,
    /// Effective right text edge in CSS px.
    pub span_right_px: f64,
    /// Optional own clip horizontal bounds `[left, right]` when `truncates_own_line` is true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub own_clip_bounds_px: Option<[f64; 2]>,
    /// True when the box truncates its own line (`text-overflow` or line clamp).
    pub truncates_own_line: bool,
    /// True when nav, header, fill, position, scroller, track, or animation exempts this block.
    pub exempted: bool,
}

/// Optional page-wide horizontal overflow observation for `body-text-viewport-edge`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct PageViewportOverflow {
    /// Selector or name of the widest overflowing element.
    pub element_name: String,
    /// Pixels reaching past the viewport edge.
    pub overflow_px: f64,
    /// True when the viewport clips horizontal overflow rather than scrolling.
    pub is_cut_off: bool,
}

/// One column child in an opening multi-column container for `first-viewport-column-overflow`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct OpeningColumn {
    /// Optional selector for this column.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Computed `display` value (`none` skips).
    pub display: String,
    /// Column bounding rectangle in CSS px (`None` signals missing layout measurement).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rect_px: Option<BoxRect>,
    /// Visible content height from column top to lowest visible clipped descendant in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visible_content_height_px: Option<f64>,
    /// True when column is sticky, positioned, `nav`, tablist, link-list rail, or wrapped rail.
    pub excluded_rail: bool,
}

/// One multi-column opening section for `first-viewport-column-overflow`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct OpeningSection {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Section computed `display` (`grid`, `inline-grid`, `flex`, or `inline-flex`).
    pub display: String,
    /// Section bounding rectangle in CSS px (`None` signals missing layout measurement).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rect_px: Option<BoxRect>,
    /// Direct in-flow child columns inside this section.
    pub columns: Vec<OpeningColumn>,
}

// ---------------------------------------------------------------------------
// 6. monotonous-spacing
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_monotonous_spacing(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        MONOTONOUS_SPACING_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "min_samples": settings.monotonous_spacing_min_samples,
            "round_grid_px": settings.monotonous_spacing_round_grid_px,
            "max_dominant_share": settings.monotonous_spacing_max_dominant_share,
            "max_distinct_positive": settings.monotonous_spacing_max_distinct_positive,
        }),
    );

    let Some(sample_set) = extract_spacing_samples(snapshot, &mut result) else {
        return result;
    };

    let grid = settings.monotonous_spacing_round_grid_px;
    let rounded: Vec<i64> = sample_set
        .samples_px
        .iter()
        .copied()
        .filter(|value| value.is_finite() && *value >= 0.0)
        .map(|value| {
            let snapped = js_round(value / grid) * grid;
            #[allow(
                clippy::cast_possible_truncation,
                reason = "Rounded spacing pixel steps fit safely in i64"
            )]
            let key = js_round(snapped) as i64;
            key
        })
        .collect();

    if rounded.len() < settings.monotonous_spacing_min_samples as usize {
        return result;
    }

    let mut counts: BTreeMap<i64, usize> = BTreeMap::new();
    for &value in &rounded {
        *counts.entry(value).or_insert(0) += 1;
    }

    let Some((&dominant_px, &max_count)) = counts.iter().max_by_key(|&(&val, &count)| (count, val))
    else {
        return result;
    };

    let total = rounded.len();
    #[allow(
        clippy::cast_precision_loss,
        reason = "Sample counts in stylesheets fit within exact f64 precision"
    )]
    let dominant_share = max_count as f64 / total as f64;
    let distinct_positive = counts.keys().filter(|&&val| val > 0).count();

    if dominant_share <= settings.monotonous_spacing_max_dominant_share
        || distinct_positive > settings.monotonous_spacing_max_distinct_positive as usize
        || dominant_px == 0
    {
        return result;
    }

    let percent = js_round(dominant_share * 100.0);
    let target_file = if sample_set.target_path.is_empty() {
        snapshot.target.clone()
    } else {
        sample_set.target_path.clone()
    };

    result.findings.push(Finding {
        check: MONOTONOUS_SPACING_ID.into(),
        severity: Severity::Warning,
        message: format!(
            "~{dominant_px}px used {max_count}/{total} times ({}%)",
            format_number(percent)
        ),
        selector: None,
        target_identity: target_file.clone(),
        file: Some(target_file),
        line: 0,
        snippet: sample_set.snippet.clone(),
        values: json!({
            "dominantPx": dominant_px,
            "count": max_count,
            "total": total,
            "percent": percent,
        }),
        advisory: false,
    });
    result.status = Status::Fail;
    result
}

fn extract_spacing_samples<'a>(
    snapshot: &'a Snapshot,
    result: &mut CheckResult,
) -> Option<&'a SpacingSampleSet> {
    if !matches!(snapshot.surface.as_str(), "html" | "server") {
        result.status = Status::NotApplicable;
        result.notes.push(
            "Monotonous spacing inspects authored static HTML or server stylesheet tokens.".into(),
        );
        return None;
    }
    let Some(geometry) = snapshot.geometry.as_deref() else {
        result.status = Status::Unknown;
        result
            .notes
            .push("Geometry observations are unavailable.".into());
        return None;
    };
    if let Some(reason) = &geometry.truncated_reason {
        result.status = Status::Unknown;
        result.notes.push(reason.clone());
        return None;
    }
    let Some(sample_set) = geometry.spacing_samples.as_ref() else {
        result.status = Status::Unknown;
        result
            .notes
            .push("Authored spacing samples are unavailable.".into());
        return None;
    };
    Some(sample_set)
}

// ---------------------------------------------------------------------------
// 7. cramped-padding
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_cramped_padding(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        CRAMPED_PADDING_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "v_min_px": settings.cramped_padding_v_min_px,
            "v_font_ratio": settings.cramped_padding_v_font_ratio,
            "h_min_px": settings.cramped_padding_h_min_px,
            "h_font_ratio": settings.cramped_padding_h_font_ratio,
            "flush_pad_threshold_px": settings.cramped_padding_flush_pad_threshold_px,
        }),
    );

    let Some(probes) = extract_geometry_slice(
        snapshot,
        &["browser", "html"],
        None,
        "Rendered padding insets and flush boundaries are unavailable on this surface.",
        "Padding boundary probes are unavailable.",
        |geometry| geometry.padding_probes.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let is_browser = snapshot.surface == "browser";
    let viewport_width = snapshot
        .geometry
        .as_deref()
        .and_then(|geometry| geometry.viewport_width_px);
    let mut missing_measurement = false;

    for probe in probes {
        if !probe.painted_at_capture {
            continue;
        }
        match probe.shape_kind {
            PaddingProbeKind::Measured => {
                if is_browser {
                    if let Some(finding) = evaluate_measured_padding_probe(
                        probe,
                        viewport_width,
                        settings,
                        &mut missing_measurement,
                    ) {
                        result.findings.push(finding);
                    }
                }
            }
            PaddingProbeKind::Flush => {
                if let Some(finding) = evaluate_flush_padding_probe(
                    probe,
                    is_browser,
                    settings,
                    &mut missing_measurement,
                ) {
                    result.findings.push(finding);
                }
            }
        }
    }

    if result.findings.is_empty() && missing_measurement {
        result.status = Status::Unknown;
        result.notes.push(
            "Measured glyph insets or text flush flags are missing for browser cramped-padding."
                .into(),
        );
        return result;
    }

    finalize_warning_or_advisory(&mut result);
    result
}

fn evaluate_measured_padding_probe(
    probe: &PaddingProbe,
    viewport_width: Option<f64>,
    settings: &RuleSettings,
    missing_measurement: &mut bool,
) -> Option<Finding> {
    if probe.is_inline
        || probe.is_code_outside_pre
        || probe.own_text_utf16_len <= settings.cramped_padding_measured_min_text_chars
        || probe.box_width_px <= 100.0
        || probe.box_height_px <= 30.0
    {
        return None;
    }

    let visible_border_count = usize::from(probe.visible_borders.top)
        + usize::from(probe.visible_borders.right)
        + usize::from(probe.visible_borders.bottom)
        + usize::from(probe.visible_borders.left);
    let has_bg = probe.visible_background_sides.top
        || probe.visible_background_sides.right
        || probe.visible_background_sides.bottom
        || probe.visible_background_sides.left;
    if visible_border_count < 2 && !has_bg {
        return None;
    }

    let (Some(font_size), Some(insets)) = (probe.font_size_px, probe.measured_inset_px) else {
        *missing_measurement = true;
        return None;
    };
    if !font_size.is_finite() || font_size <= 0.0 {
        *missing_measurement = true;
        return None;
    }

    let full_bleed_x = viewport_width.is_some_and(|vw| has_bg && probe.box_width_px >= vw - 4.0);

    let v_sides = [
        (
            probe.visible_background_sides.top || probe.visible_borders.top,
            probe.declared_padding_px.top,
            insets.top.max(0.0),
        ),
        (
            probe.visible_background_sides.bottom || probe.visible_borders.bottom,
            probe.declared_padding_px.bottom,
            insets.bottom.max(0.0),
        ),
    ];
    let h_sides = [
        (
            (!full_bleed_x && probe.visible_background_sides.left) || probe.visible_borders.left,
            probe.declared_padding_px.left,
            insets.left.max(0.0),
        ),
        (
            (!full_bleed_x && probe.visible_background_sides.right) || probe.visible_borders.right,
            probe.declared_padding_px.right,
            insets.right.max(0.0),
        ),
    ];

    let v_floor = settings
        .cramped_padding_v_min_px
        .max(font_size * settings.cramped_padding_v_font_ratio);
    let h_floor = settings
        .cramped_padding_h_min_px
        .max(font_size * settings.cramped_padding_h_font_ratio);

    let cramped = check_measured_axis(&v_sides, v_floor, "vertical")
        .or_else(|| check_measured_axis(&h_sides, h_floor, "horizontal"))?;

    let advisory = probe.in_drawn_mockup;
    let severity = if advisory {
        Severity::Advisory
    } else {
        Severity::Warning
    };
    let selector = probe
        .selector
        .clone()
        .unwrap_or_else(|| probe.tag_name.to_ascii_lowercase());
    let inset_round = (cramped.min_inset * 10.0).round() / 10.0;
    let floor_round = (cramped.floor * 10.0).round() / 10.0;
    let font_round = js_round(font_size);
    let preposition = if cramped.axis == "vertical" {
        "above/below"
    } else {
        "beside"
    };

    Some(Finding {
        check: CRAMPED_PADDING_ID.into(),
        severity,
        message: format!(
            "{}px of space {preposition} the text (need >={}px for {}px text)",
            format_number(inset_round),
            format_number(floor_round),
            format_number(font_round),
        ),
        selector: Some(selector.clone()),
        target_identity: selector,
        file: None,
        line: probe.line.unwrap_or(0),
        snippet: probe.snippet.clone(),
        values: json!({
            "shape": "measured",
            "insetPx": inset_round,
            "thresholdPx": floor_round,
            "advisory": advisory,
        }),
        advisory,
    })
}

struct CrampedAxisHit {
    axis: &'static str,
    min_inset: f64,
    floor: f64,
}

fn check_measured_axis(
    sides: &[(bool, f64, f64)],
    floor: f64,
    axis: &'static str,
) -> Option<CrampedAxisHit> {
    let active: Vec<(f64, f64)> = sides
        .iter()
        .filter(|(active, _, _)| *active)
        .map(|(_, pad, inset)| (*pad, *inset))
        .collect();
    if active.is_empty() {
        return None;
    }
    let min_pad = active
        .iter()
        .map(|(pad, _)| *pad)
        .fold(f64::INFINITY, f64::min);
    let min_inset = active
        .iter()
        .map(|(_, inset)| *inset)
        .fold(f64::INFINITY, f64::min);
    (min_pad < floor && min_inset < floor).then_some(CrampedAxisHit {
        axis,
        min_inset,
        floor,
    })
}

fn evaluate_flush_padding_probe(
    probe: &PaddingProbe,
    is_browser: bool,
    settings: &RuleSettings,
    missing_measurement: &mut bool,
) -> Option<Finding> {
    let tag = probe.tag_name.to_ascii_lowercase();
    if FLUSH_SKIP_TAGS.contains(&tag.as_str())
        || probe.own_text_utf16_len > 0
        || probe.is_positioned
        || probe.is_inline
        || !probe.has_children
        || probe.child_text_utf16_len <= settings.cramped_padding_flush_min_child_text_chars
    {
        return None;
    }
    if is_browser && (probe.box_width_px <= 0.0 || probe.box_height_px <= 0.0) {
        return None;
    }

    let text_flush = if is_browser {
        let Some(flags) = probe.text_flush_sides else {
            *missing_measurement = true;
            return None;
        };
        flags
    } else {
        SideFlags::uniform(true)
    };

    let (flush_sides, has_border, has_outline, has_bg) =
        collect_flush_sides(probe, text_flush, settings);

    if flush_sides.is_empty() {
        return None;
    }

    let mut boundary_parts = Vec::new();
    if has_border {
        boundary_parts.push("border");
    }
    if has_outline {
        boundary_parts.push("outline");
    }
    if has_bg {
        boundary_parts.push("bg");
    }
    let boundary = boundary_parts.join("+");
    let sides_label = if flush_sides.len() == 4 {
        "all sides".into()
    } else {
        flush_sides.join(", ")
    };

    let advisory = probe.in_drawn_mockup;
    let severity = if advisory {
        Severity::Advisory
    } else {
        Severity::Warning
    };
    let selector = probe.selector.clone().unwrap_or(tag);

    Some(Finding {
        check: CRAMPED_PADDING_ID.into(),
        severity,
        message: format!("children flush against {boundary} on {sides_label} (no inset)"),
        selector: Some(selector.clone()),
        target_identity: selector,
        file: None,
        line: probe.line.unwrap_or(0),
        snippet: probe.snippet.clone(),
        values: json!({
            "shape": "flush",
            "boundary": boundary,
            "sides": flush_sides,
            "advisory": advisory,
        }),
        advisory,
    })
}

fn collect_flush_sides(
    probe: &PaddingProbe,
    text_flush: SideFlags,
    settings: &RuleSettings,
) -> (Vec<&'static str>, bool, bool, bool) {
    let side_defs = [
        (
            "top",
            probe.visible_borders.top,
            probe.visible_outlines.top,
            probe.visible_background_sides.top,
            probe.declared_padding_px.top,
            probe.insulated_sides.top,
            probe.overflowing_sides.top,
            text_flush.top,
        ),
        (
            "right",
            probe.visible_borders.right,
            probe.visible_outlines.right,
            probe.visible_background_sides.right,
            probe.declared_padding_px.right,
            probe.insulated_sides.right,
            probe.overflowing_sides.right,
            text_flush.right,
        ),
        (
            "bottom",
            probe.visible_borders.bottom,
            probe.visible_outlines.bottom,
            probe.visible_background_sides.bottom,
            probe.declared_padding_px.bottom,
            probe.insulated_sides.bottom,
            probe.overflowing_sides.bottom,
            text_flush.bottom,
        ),
        (
            "left",
            probe.visible_borders.left,
            probe.visible_outlines.left,
            probe.visible_background_sides.left,
            probe.declared_padding_px.left,
            probe.insulated_sides.left,
            probe.overflowing_sides.left,
            text_flush.left,
        ),
    ];

    let mut flush_sides = Vec::new();
    let mut has_border = false;
    let mut has_outline = false;
    let mut has_bg = false;

    for (name, border, outline, bg, pad, insulated, overflowing, flush_text) in side_defs {
        if !(border || outline || bg) {
            continue;
        }
        if pad <= settings.cramped_padding_flush_pad_threshold_px
            && !insulated
            && !overflowing
            && flush_text
        {
            flush_sides.push(name);
            has_border |= border;
            has_outline |= outline;
            has_bg |= bg;
        }
    }

    (flush_sides, has_border, has_outline, has_bg)
}

// ---------------------------------------------------------------------------
// 8. body-text-viewport-edge
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_body_text_viewport_edge(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        BODY_TEXT_VIEWPORT_EDGE_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "phone_viewport_max_px": settings.body_text_phone_viewport_max_px,
            "gutter_phone_px": settings.body_text_gutter_phone_px,
            "gutter_px": settings.body_text_gutter_px,
            "min_text_chars": settings.body_text_min_chars,
        }),
    );

    let Some(spans) = extract_geometry_slice(
        snapshot,
        &["browser"],
        None,
        "Static HTML and non-browser surfaces lack rendered text spans and viewport layout.",
        "Prose viewport edge observations are unavailable.",
        |geometry| geometry.prose_edges.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let Some(viewport_width) = snapshot
        .geometry
        .as_deref()
        .and_then(|geometry| geometry.viewport_width_px)
        .filter(|width| width.is_finite() && *width > 0.0)
    else {
        result.status = Status::Unknown;
        result.notes.push(
            "Measured viewport width is missing for body-text-viewport-edge evaluation.".into(),
        );
        return result;
    };

    let floor = if viewport_width <= settings.body_text_phone_viewport_max_px {
        settings.body_text_gutter_phone_px
    } else {
        settings.body_text_gutter_px
    };

    for span in spans {
        if let Some(finding) = evaluate_prose_edge_span(span, viewport_width, floor, settings) {
            result.findings.push(finding);
        }
    }

    if let Some(finding) = snapshot
        .geometry
        .as_deref()
        .and_then(|geometry| geometry.page_overflow.as_ref())
        .and_then(evaluate_page_viewport_overflow)
    {
        result.findings.push(finding);
    }

    if !result.findings.is_empty() {
        result.status = Status::Fail;
    }
    result
}

fn evaluate_prose_edge_span(
    span: &ProseEdgeSpan,
    viewport_width: f64,
    floor: f64,
    settings: &RuleSettings,
) -> Option<Finding> {
    if span.exempted {
        return None;
    }
    let collapsed = collapse_whitespace_trimmed(&span.text);
    let text_len = span
        .text_utf16_len
        .unwrap_or_else(|| u32::try_from(collapsed.encode_utf16().count()).unwrap_or(u32::MAX));
    if text_len <= settings.body_text_min_chars
        || !span.box_width_px.is_finite()
        || span.box_width_px <= viewport_width * 0.5
    {
        return None;
    }

    let (mut left, mut right) = (span.span_left_px, span.span_right_px);
    if span.truncates_own_line {
        if let Some([clip_left, clip_right]) = span.own_clip_bounds_px {
            left = left.max(clip_left);
            right = right.min(clip_right);
        }
    }
    if !left.is_finite() || !right.is_finite() || right <= 0.0 || left >= viewport_width {
        return None;
    }

    let l = js_round(left);
    let r = js_round(viewport_width - right);
    let left_close = l >= 0.0 && left < floor;
    let right_close = r >= 0.0 && right > viewport_width - floor;
    if !left_close && !right_close {
        return None;
    }

    let which = if left_close && right_close {
        format!("left {}px / right {}px", format_number(l), format_number(r))
    } else if left_close {
        format!("left {}px", format_number(l))
    } else {
        format!("right {}px", format_number(r))
    };
    let tag = span.tag_name.to_ascii_lowercase();
    let selector = span.selector.clone().unwrap_or_else(|| tag.clone());
    let snippet = utf16_prefix(&collapsed, 80);
    Some(Finding {
        check: BODY_TEXT_VIEWPORT_EDGE_ID.into(),
        severity: Severity::Warning,
        message: format!("<{tag}> with {text_len}-char body bleeds to viewport edge ({which})"),
        selector: Some(selector.clone()),
        target_identity: selector,
        file: None,
        line: 0,
        snippet: (!snippet.is_empty()).then_some(snippet),
        values: json!({
            "leftPx": l,
            "rightPx": r,
            "floorPx": floor,
        }),
        advisory: false,
    })
}

fn evaluate_page_viewport_overflow(overflow: &PageViewportOverflow) -> Option<Finding> {
    if !overflow.overflow_px.is_finite() || js_round(overflow.overflow_px) <= 0.0 {
        return None;
    }
    let reach = js_round(overflow.overflow_px);
    let mode = if overflow.is_cut_off {
        "is cut off past"
    } else {
        "scrolls past"
    };
    Some(Finding {
        check: BODY_TEXT_VIEWPORT_EDGE_ID.into(),
        severity: Severity::Warning,
        message: format!(
            "{} {mode} the viewport edge by {}px",
            overflow.element_name,
            format_number(reach)
        ),
        selector: Some(overflow.element_name.clone()),
        target_identity: overflow.element_name.clone(),
        file: None,
        line: 0,
        snippet: None,
        values: json!({
            "overflowPx": reach,
            "cutOff": overflow.is_cut_off,
        }),
        advisory: false,
    })
}

// ---------------------------------------------------------------------------
// 9. first-viewport-column-overflow
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_first_viewport_column_overflow(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        FIRST_VIEWPORT_COLUMN_OVERFLOW_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "tall_vh_ratio": settings.opening_column_tall_vh_ratio,
            "short_vh_ratio": settings.opening_column_short_vh_ratio,
            "min_width_share": settings.opening_column_min_width_share,
            "max_width_share": settings.opening_column_max_width_share,
            "min_rect_height_px": settings.opening_column_min_rect_height_px,
        }),
    );

    let Some(sections) = extract_geometry_slice(
        snapshot,
        &["browser"],
        None,
        "Static HTML and non-browser surfaces lack rendered column layout and fold height.",
        "Opening section column layout measurements are unavailable.",
        |geometry| geometry.opening_sections.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let geometry = snapshot.geometry.as_deref();
    let vw = match geometry.and_then(|g| g.viewport_width_px) {
        Some(value) if value.is_finite() && value > 0.0 => value,
        Some(_) => {
            result.status = Status::Unknown;
            result
                .notes
                .push("Measured viewport width is invalid for column overflow evaluation.".into());
            return result;
        }
        None => settings.opening_column_default_viewport_width_px,
    };
    let vh = match geometry.and_then(|g| g.viewport_height_px) {
        Some(value) if value.is_finite() && value > 0.0 => value,
        Some(_) => {
            result.status = Status::Unknown;
            result
                .notes
                .push("Measured viewport height is invalid for column overflow evaluation.".into());
            return result;
        }
        None => settings.opening_column_default_viewport_height_px,
    };
    let scroll_y = geometry.and_then(|g| g.scroll_y_px).unwrap_or(0.0);

    let mut missing_rects = false;

    for section in sections {
        if let Some(finding) =
            evaluate_opening_section(section, vw, vh, scroll_y, settings, &mut missing_rects)
        {
            result.findings.push(finding);
        }
    }

    if result.findings.is_empty() && missing_rects {
        result.status = Status::Unknown;
        result
            .notes
            .push("Section or column bounding rectangles are missing for column overflow.".into());
        return result;
    }

    if !result.findings.is_empty() {
        result.status = Status::Fail;
    }
    result
}

fn evaluate_opening_section(
    section: &OpeningSection,
    vw: f64,
    vh: f64,
    scroll_y: f64,
    settings: &RuleSettings,
    missing_rects: &mut bool,
) -> Option<Finding> {
    let display = section.display.to_ascii_lowercase();
    if !matches!(
        display.as_str(),
        "grid" | "inline-grid" | "flex" | "inline-flex"
    ) {
        return None;
    }
    let Some(section_rect) = section.rect_px else {
        *missing_rects = true;
        return None;
    };
    if !section_rect.is_valid()
        || section_rect.width < vw * settings.opening_column_min_section_width_ratio
    {
        return None;
    }
    let page_top = section_rect.top() + scroll_y;
    let page_bottom = page_top + section_rect.height;
    if page_top >= vh * settings.opening_column_max_section_top_vh || page_bottom <= vh {
        return None;
    }

    let mut cols = Vec::new();
    for column in &section.columns {
        if column.excluded_rail || column.display.eq_ignore_ascii_case("none") {
            continue;
        }
        let (Some(col_rect), Some(content_h)) = (column.rect_px, column.visible_content_height_px)
        else {
            *missing_rects = true;
            continue;
        };
        if !col_rect.is_valid() || !content_h.is_finite() {
            *missing_rects = true;
            continue;
        }
        let share = col_rect.width / section_rect.width;
        if share < settings.opening_column_min_width_share
            || share > settings.opening_column_max_width_share
            || col_rect.height < settings.opening_column_min_rect_height_px
            || content_h < 1.0
        {
            continue;
        }
        cols.push((col_rect, content_h));
    }

    if cols.len() < 2 {
        return None;
    }
    cols.sort_by(|a, b| b.1.total_cmp(&a.1));
    let (tall_rect, tall_h) = cols[0];
    let (_, short_h) = cols[1..]
        .iter()
        .filter(|(rect, _)| {
            !(tall_rect.left() < rect.right() - 1.0 && rect.left() < tall_rect.right() - 1.0)
        })
        .filter(|(rect, _)| {
            (tall_rect.top() - rect.top()).abs() <= vh * settings.opening_column_max_top_delta_vh
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .copied()?;

    if tall_h <= vh * settings.opening_column_tall_vh_ratio
        || short_h > vh * settings.opening_column_short_vh_ratio
    {
        return None;
    }

    let tall_pct = js_round((tall_h / vh) * 100.0);
    let short_pct = js_round((short_h / vh) * 100.0);
    let selector = section.selector.clone().unwrap_or_else(|| "section".into());
    Some(Finding {
        check: FIRST_VIEWPORT_COLUMN_OVERFLOW_ID.into(),
        severity: Severity::Warning,
        message: format!(
            "{selector} opens the page with one column running {}% of the viewport tall while a sibling fits in {}%",
            format_number(tall_pct),
            format_number(short_pct)
        ),
        selector: Some(selector.clone()),
        target_identity: selector,
        file: None,
        line: 0,
        snippet: None,
        values: json!({
            "tallPercent": tall_pct,
            "shortPercent": short_pct,
        }),
        advisory: false,
    })
}
