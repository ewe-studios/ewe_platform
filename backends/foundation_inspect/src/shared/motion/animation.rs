//! Animation easing, pulsing dot, blinking cursor, and marquee rules.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::shared::motion::{extract_motion_slice, format_num, MotionSurfacePolicy};
use crate::shared::{CheckResult, Finding, RuleSettings, Severity, Snapshot, Status};

pub(crate) const BOUNCE_EASING_ID: &str = "bounce-easing";
pub(crate) const PULSING_DOT_ID: &str = "pulsing-dot";
pub(crate) const BLINKING_CURSOR_ID: &str = "blinking-cursor";
pub(crate) const MARQUEE_ID: &str = "marquee";

const BOUNCE_WORDS: &[&str] = &["bounce", "elastic", "wobble", "jiggle", "spring"];
const PULSE_WORDS: &[&str] = &["pulse", "blink", "ping"];
const BLINK_WORDS: &[&str] = &["blink", "caret", "cursor"];
const CARET_SKIP_TAGS: &[&str] = &[
    "input", "textarea", "select", "img", "svg", "script", "style",
];

/// Element tags skipped by `bounce-easing`.
pub const SAFE_TAGS: &[&str] = &[
    "blockquote",
    "nav",
    "a",
    "input",
    "textarea",
    "select",
    "pre",
    "code",
    "span",
    "th",
    "td",
    "tr",
    "li",
    "label",
    "button",
    "hr",
    "html",
    "head",
    "body",
    "script",
    "style",
    "link",
    "meta",
    "title",
    "br",
    "img",
    "svg",
    "path",
    "circle",
    "rect",
    "line",
    "polyline",
    "polygon",
    "g",
    "defs",
    "use",
];

/// Motion declaration or computed style sample for one element or selector.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Independent serialized observation flags on one motion sample"
)]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct MotionSample {
    /// Selector or element label reported in findings.
    pub selector: Option<String>,
    /// Lowercase element tag name, when known.
    pub tag_name: Option<String>,
    /// Space-separated class tokens.
    pub class_list: String,
    /// Active or declared animation names.
    pub animation_names: Vec<String>,
    /// Animation and transition timing function values.
    pub timing_functions: Vec<String>,
    /// Declared or computed animation iteration counts.
    pub iteration_counts: Vec<String>,
    /// Resolved element width in pixels (px).
    pub width_px: Option<f64>,
    /// Resolved element height in px.
    pub height_px: Option<f64>,
    /// Resolved border radius raw string (for example `"50%"` or `"999px"`).
    pub border_radius_raw: Option<String>,
    /// Document Y offset in px on browser surfaces.
    pub page_top_px: Option<f64>,
    /// True when the element or selector sits inside a `header` or `nav` landmark.
    pub in_landmark: bool,
    /// True when the element paints a visible box at rest (browser `PaintGate::Box`).
    pub painted_box: bool,
    /// True when a `cubic-bezier()` declaration comes from an unread custom property.
    pub unread_custom_property_bezier: bool,
    /// True when the rule sits inside a `prefers-reduced-motion: reduce` block.
    pub from_reduced_motion: bool,
    /// One-based source line number, when available.
    pub line: u32,
    /// Source file path, when available.
    pub file: Option<String>,
}

impl Default for MotionSample {
    fn default() -> Self {
        Self {
            selector: None,
            tag_name: None,
            class_list: String::new(),
            animation_names: Vec::new(),
            timing_functions: Vec::new(),
            iteration_counts: Vec::new(),
            width_px: None,
            height_px: None,
            border_radius_raw: None,
            page_top_px: None,
            in_landmark: false,
            painted_box: true,
            unread_custom_property_bezier: false,
            from_reduced_motion: false,
            line: 0,
            file: None,
        }
    }
}

/// Parsed behavior summary for one `@keyframes` rule.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Independent serialized keyframe behavior flags"
)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct KeyframeBehaviorSummary {
    /// Authored `@keyframes` identifier.
    pub name: String,
    /// True when the stylesheet allowed reading the keyframe rules.
    pub readable: bool,
    /// True when all readable frames only scale in `0..=1` or fade without moving.
    pub only_pulses: bool,
    /// True when the keyframes pulse in place (opacity, box-shadow, or uniform scale).
    pub pulses: bool,
    /// True when frames only toggle `opacity <= 0.15` or `visibility: hidden`.
    pub toggles_visibility: bool,
    /// Maximum horizontal `translateX` travel percentage across frames.
    pub translate_x_travel_pct: f64,
    /// True when a single translate percentage sits beside `scale()` or `opacity:`.
    pub single_pct_with_scale_or_opacity: bool,
}

/// Live browser caret candidate evaluated by `blinking-cursor`.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Independent serialized browser caret geometry and context flags"
)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct CaretCandidate {
    /// Selector label reported in findings.
    pub selector: Option<String>,
    /// Lowercase element tag name.
    pub tag_name: String,
    /// Computed animation names.
    pub animation_names: Vec<String>,
    /// Computed animation iteration counts.
    pub iteration_counts: Vec<String>,
    /// True when the element or an ancestor is editable or a `textbox`.
    pub editable_context: bool,
    /// Trimmed text content of the element.
    pub glyph_text: String,
    /// True when the element has child elements.
    pub has_children: bool,
    /// True when background alpha exceeds `0.2` or left/right/bottom border is at least `1` px.
    pub has_fill_or_border: bool,
    /// Rendered box width in px.
    pub box_width_px: f64,
    /// Rendered box height in px.
    pub box_height_px: f64,
    /// Computed border radius in px.
    pub border_radius_px: f64,
    /// Document Y offset (`rect.top + scrollY`) in px.
    pub page_top_px: f64,
    /// True when inside `header`, `nav`, `[role="banner"]`, or `[role="navigation"]`.
    pub in_hero_region: bool,
    /// One-based source line number, when available.
    pub line: u32,
    /// Source file path, when available.
    pub file: Option<String>,
}

/// Marquee tag or infinite horizontal loop candidate evaluated by `marquee`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct MarqueeLoopCandidate {
    /// Cascading Style Sheets (CSS) selector or literal `"marquee"`.
    pub selector: String,
    /// True when this candidate represents a `<marquee>` HTML element.
    pub is_marquee_tag: bool,
    /// Matched infinite animation name, when not a `<marquee>` element.
    pub animation_name: Option<String>,
    /// Horizontal translation travel percentage across keyframes.
    pub travel_pct: Option<f64>,
    /// Whether the matched browser element carries visible text or media content.
    pub carries_content: Option<bool>,
    /// True when a single translate percentage sits beside `scale()` or `opacity:`.
    pub single_pct_with_scale_or_opacity: bool,
    /// One-based source line number, when available.
    pub line: u32,
    /// Source file path, when available.
    pub file: Option<String>,
}

/// Return true when every bounce-named animation in `names` has readable pulse-only keyframes.
#[must_use]
pub fn bounce_names_only_pulse(names: &[String], keyframes: &[KeyframeBehaviorSummary]) -> bool {
    let mut any_bounce = false;
    for raw in names {
        for part in raw.split(',').map(str::trim) {
            if part.is_empty() || part.eq_ignore_ascii_case("none") {
                continue;
            }
            if !contains_any_ascii_ci(part, BOUNCE_WORDS) {
                continue;
            }
            any_bounce = true;
            let pulse_exempt = keyframes
                .iter()
                .find(|kf| kf.name == part)
                .is_some_and(|kf| kf.readable && kf.only_pulses);
            if !pulse_exempt {
                return false;
            }
        }
    }
    any_bounce
}

/// Parse all `cubic-bezier(x1, y1, x2, y2)` calls from `input`.
///
/// Returns `(formatted_call, y1, y2)` for each valid four-argument call.
#[must_use]
pub fn parse_cubic_beziers(input: &str) -> Vec<(String, f64, f64)> {
    let mut out = Vec::new();
    let lower = input.to_ascii_lowercase();
    let mut offset = 0usize;
    while let Some(pos) = lower[offset..].find("cubic-bezier(") {
        let start = offset + pos + "cubic-bezier(".len();
        let Some(end_rel) = lower[start..].find(')') else {
            break;
        };
        let args_str = &input[start..start + end_rel];
        offset = start + end_rel + 1;
        if args_str.to_ascii_lowercase().contains("var(") {
            continue;
        }
        let parts: Vec<&str> = args_str.split(',').map(str::trim).collect();
        if parts.len() != 4 {
            continue;
        }
        let Ok(x1) = parts[0].parse::<f64>() else {
            continue;
        };
        let Ok(y1) = parts[1].parse::<f64>() else {
            continue;
        };
        let Ok(x2) = parts[2].parse::<f64>() else {
            continue;
        };
        let Ok(y2) = parts[3].parse::<f64>() else {
            continue;
        };
        if !(x1.is_finite() && y1.is_finite() && x2.is_finite() && y2.is_finite()) {
            continue;
        }
        out.push((
            format!(
                "cubic-bezier({}, {}, {}, {})",
                parts[0], parts[1], parts[2], parts[3]
            ),
            y1,
            y2,
        ));
    }
    out
}

/// Return true when `radius_raw` produces a round dot for a `width` by `height` box.
#[must_use]
pub fn is_round_dot_radius(
    radius_raw: &str,
    width_px: f64,
    height_px: f64,
    settings: &RuleSettings,
) -> bool {
    let trimmed = radius_raw.trim();
    if trimmed.is_empty() {
        return false;
    }
    let first = trimmed.split_whitespace().next().unwrap_or("");
    if let Some(pct_str) = first.strip_suffix('%') {
        return pct_str
            .parse::<f64>()
            .is_ok_and(|pct| pct.is_finite() && pct >= settings.pulsing_dot_min_radius_pct);
    }
    let Some(px) = parse_simple_length_px(first) else {
        return false;
    };
    px >= settings.pulsing_dot_pill_radius_px
        || px >= settings.pulsing_dot_min_radius_ratio * width_px.min(height_px)
}

/// Return true when `text` is a single Unicode Transformation Format (UTF) 16 cursor glyph.
#[must_use]
pub fn is_cursor_glyph(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.encode_utf16().count() != 1 {
        return false;
    }
    let Some(ch) = trimmed.chars().next() else {
        return false;
    };
    matches!(
        ch,
        '_' | '|' | '\u{2580}'..='\u{259f}' | '■' | '▮' | '❙' | '❚' | '｜'
    )
}

pub(crate) fn evaluate_bounce_easing(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        BOUNCE_EASING_ID,
        snapshot,
        Status::Pass,
        Severity::Advisory,
        json!({
            "bezier_y_min": settings.bounce_bezier_y_min,
            "bezier_y_max": settings.bounce_bezier_y_max,
        }),
    );
    let Some(samples) = extract_motion_slice(
        snapshot,
        &MotionSurfacePolicy {
            allowed_surfaces: &["server", "browser", "html", "svg"],
            unknown_surfaces: &[],
            unknown_surface_note: "",
            inapplicable_note: "bounce-easing applies to web and markup surfaces only.",
            missing_note: "Motion samples are unavailable for bounce-easing.",
        },
        |motion| motion.motion_samples.as_deref(),
        &mut result,
    ) else {
        return result;
    };
    let keyframes = snapshot
        .motion
        .as_deref()
        .map_or(&[][..], |motion| motion.keyframes.as_slice());

    for sample in samples {
        evaluate_bounce_sample(snapshot, sample, keyframes, settings, &mut result);
    }

    if !result.findings.is_empty() {
        result.status = Status::Advisory;
        result.severity = Severity::Advisory;
    }
    result
}

fn evaluate_bounce_sample(
    snapshot: &Snapshot,
    sample: &MotionSample,
    keyframes: &[KeyframeBehaviorSummary],
    settings: &RuleSettings,
    result: &mut CheckResult,
) {
    if let Some(tag) = sample.tag_name.as_deref() {
        if SAFE_TAGS.contains(&tag.to_ascii_lowercase().as_str()) {
            return;
        }
    }
    if snapshot.surface == "browser" && !sample.painted_box {
        return;
    }
    let identity = sample
        .selector
        .clone()
        .or_else(|| sample.tag_name.clone())
        .unwrap_or_else(|| snapshot.target.clone());

    let bounce_name = first_bounce_name(&sample.animation_names);
    if let Some(name) = bounce_name {
        if !bounce_names_only_pulse(&sample.animation_names, keyframes) {
            result.findings.push(Finding {
                check: BOUNCE_EASING_ID.into(),
                severity: Severity::Advisory,
                message: "A bounce or elastic easing animates the element.".into(),
                selector: sample.selector.clone(),
                target_identity: identity.clone(),
                file: sample.file.clone(),
                line: sample.line,
                snippet: Some(format!("animation: {name}")),
                values: json!({ "kind": "animation-name", "value": name }),
                advisory: true,
            });
        }
    }

    if has_class_token(&sample.class_list, "animate-bounce") {
        result.findings.push(Finding {
            check: BOUNCE_EASING_ID.into(),
            severity: Severity::Advisory,
            message: "A bounce or elastic easing animates the element.".into(),
            selector: sample.selector.clone(),
            target_identity: identity.clone(),
            file: sample.file.clone(),
            line: sample.line,
            snippet: Some("animate-bounce (Tailwind)".into()),
            values: json!({ "kind": "tailwind-class", "value": "animate-bounce" }),
            advisory: true,
        });
    }

    if !sample.unread_custom_property_bezier {
        for tf in &sample.timing_functions {
            if let Some((call, y1, y2)) = parse_cubic_beziers(tf).into_iter().find(|(_, y1, y2)| {
                *y1 < settings.bounce_bezier_y_min
                    || *y1 > settings.bounce_bezier_y_max
                    || *y2 < settings.bounce_bezier_y_min
                    || *y2 > settings.bounce_bezier_y_max
            }) {
                result.findings.push(Finding {
                    check: BOUNCE_EASING_ID.into(),
                    severity: Severity::Advisory,
                    message: "A bounce or elastic easing animates the element.".into(),
                    selector: sample.selector.clone(),
                    target_identity: identity.clone(),
                    file: sample.file.clone(),
                    line: sample.line,
                    snippet: Some(call.clone()),
                    values: json!({
                        "kind": "cubic-bezier",
                        "value": call,
                        "y1": y1,
                        "y2": y2,
                    }),
                    advisory: true,
                });
                break;
            }
        }
    }
}

pub(crate) fn evaluate_pulsing_dot(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        PULSING_DOT_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "min_px": settings.pulsing_dot_min_px,
            "max_px": settings.pulsing_dot_max_px,
            "max_aspect": settings.pulsing_dot_max_aspect,
            "hero_top_px": settings.pulsing_dot_hero_top_px,
        }),
    );
    let Some(samples) = extract_motion_slice(
        snapshot,
        &MotionSurfacePolicy {
            allowed_surfaces: &["server", "browser", "html", "svg"],
            unknown_surfaces: &[],
            unknown_surface_note: "",
            inapplicable_note: "pulsing-dot applies to web and markup surfaces only.",
            missing_note: "Motion samples are unavailable for pulsing-dot.",
        },
        |motion| motion.motion_samples.as_deref(),
        &mut result,
    ) else {
        return result;
    };
    let keyframes = snapshot
        .motion
        .as_deref()
        .map_or(&[][..], |motion| motion.keyframes.as_slice());

    let mut seen: BTreeSet<String> = BTreeSet::new();
    for sample in samples {
        if sample.from_reduced_motion {
            continue;
        }
        evaluate_pulsing_dot_sample(
            snapshot,
            sample,
            keyframes,
            settings,
            &mut seen,
            &mut result,
        );
    }

    if !result.findings.is_empty() {
        result.status = Status::Fail;
        result.severity = if result
            .findings
            .iter()
            .any(|finding| finding.severity == Severity::Error)
        {
            Severity::Error
        } else {
            Severity::Warning
        };
    }
    result
}

fn evaluate_pulsing_dot_sample(
    snapshot: &Snapshot,
    sample: &MotionSample,
    keyframes: &[KeyframeBehaviorSummary],
    settings: &RuleSettings,
    seen: &mut BTreeSet<String>,
    result: &mut CheckResult,
) {
    let in_hero = sample.in_landmark
        || (snapshot.surface == "browser"
            && sample
                .page_top_px
                .is_some_and(|top| top.is_finite() && top <= settings.pulsing_dot_hero_top_px));
    let severity = if in_hero {
        Severity::Error
    } else {
        Severity::Warning
    };

    if let Some((w, h, pulse_name)) = match_css_pulsing_dot(sample, keyframes, settings) {
        let sel = sample
            .selector
            .clone()
            .unwrap_or_else(|| snapshot.target.clone());
        if seen.insert(sel.clone()) {
            let suffix = if in_hero { " in header/nav" } else { "" };
            result.findings.push(Finding {
                check: PULSING_DOT_ID.into(),
                severity,
                message: if in_hero {
                    "A tiny round dot pulses forever inside a header or first viewport.".into()
                } else {
                    "A tiny round dot pulses forever.".into()
                },
                selector: sample.selector.clone(),
                target_identity: sel.clone(),
                file: sample.file.clone(),
                line: sample.line,
                snippet: Some(format!(
                    "{sel} — {}x{}px dot with infinite \"{pulse_name}\" animation{suffix}",
                    format_num(w),
                    format_num(h),
                )),
                values: json!({
                    "widthPx": w,
                    "heightPx": h,
                    "animation": pulse_name,
                    "inLandmark": sample.in_landmark,
                    "inHero": in_hero,
                }),
                advisory: false,
            });
        }
        return;
    }

    if let Some(anim) = match_tailwind_pulsing_dot(&sample.class_list, settings) {
        let key = format!("tw:{}", sample.class_list);
        if seen.insert(key) {
            let suffix = if in_hero { " in header/nav" } else { "" };
            result.findings.push(Finding {
                check: PULSING_DOT_ID.into(),
                severity,
                message: if in_hero {
                    "A tiny round dot pulses forever inside a header or first viewport.".into()
                } else {
                    "A tiny round dot pulses forever.".into()
                },
                selector: sample.selector.clone(),
                target_identity: sample
                    .selector
                    .clone()
                    .unwrap_or_else(|| snapshot.target.clone()),
                file: sample.file.clone(),
                line: sample.line,
                snippet: Some(format!(
                    "animate-{anim} on tiny rounded-full element{suffix}"
                )),
                values: json!({
                    "tailwindAnimation": anim,
                    "classList": sample.class_list,
                    "inLandmark": sample.in_landmark,
                    "inHero": in_hero,
                }),
                advisory: false,
            });
        }
    }
}

fn match_css_pulsing_dot(
    sample: &MotionSample,
    keyframes: &[KeyframeBehaviorSummary],
    settings: &RuleSettings,
) -> Option<(f64, f64, String)> {
    if !has_infinite_iteration(&sample.iteration_counts) {
        return None;
    }
    let pulse_name = sample
        .animation_names
        .iter()
        .flat_map(|raw| raw.split(','))
        .map(str::trim)
        .find(|name| {
            if name.is_empty() || name.eq_ignore_ascii_case("none") {
                return false;
            }
            if let Some(kf) = keyframes.iter().find(|kf| kf.name == *name) {
                kf.pulses
            } else {
                contains_any_ascii_ci(name, PULSE_WORDS)
            }
        })?
        .to_string();

    let w = sample.width_px?;
    let h = sample.height_px?;
    if !(w.is_finite()
        && h.is_finite()
        && w >= settings.pulsing_dot_min_px
        && h >= settings.pulsing_dot_min_px
        && w <= settings.pulsing_dot_max_px
        && h <= settings.pulsing_dot_max_px)
    {
        return None;
    }
    if w.max(h) > settings.pulsing_dot_max_aspect * w.min(h) {
        return None;
    }
    let radius = sample.border_radius_raw.as_deref().unwrap_or("");
    if !is_round_dot_radius(radius, w, h, settings) {
        return None;
    }
    Some((w, h, pulse_name))
}

fn match_tailwind_pulsing_dot(class_list: &str, settings: &RuleSettings) -> Option<&'static str> {
    let anim = if has_class_token(class_list, "animate-ping") {
        "ping"
    } else if has_class_token(class_list, "animate-pulse") {
        "pulse"
    } else {
        return None;
    };
    if !has_class_token(class_list, "rounded-full") {
        return None;
    }
    let mut has_tiny = false;
    let mut w_px = None;
    let mut h_px = None;
    for token in class_list.split_whitespace() {
        if let Some(px) = parse_tw_size_token(token, "w-") {
            w_px = Some(px);
            if px >= settings.pulsing_dot_min_px && px <= settings.pulsing_dot_max_px {
                has_tiny = true;
            }
        } else if let Some(px) = parse_tw_size_token(token, "h-") {
            h_px = Some(px);
            if px >= settings.pulsing_dot_min_px && px <= settings.pulsing_dot_max_px {
                has_tiny = true;
            }
        } else if let Some(px) = parse_tw_size_token(token, "size-") {
            if px >= settings.pulsing_dot_min_px && px <= settings.pulsing_dot_max_px {
                has_tiny = true;
            }
        }
    }
    if !has_tiny {
        return None;
    }
    if let (Some(w), Some(h)) = (w_px, h_px) {
        if w < settings.pulsing_dot_min_px
            || h < settings.pulsing_dot_min_px
            || w > settings.pulsing_dot_max_px
            || h > settings.pulsing_dot_max_px
            || w.max(h) > settings.pulsing_dot_max_aspect * w.min(h)
        {
            return None;
        }
    }
    Some(anim)
}

fn parse_tw_size_token(token: &str, prefix: &str) -> Option<f64> {
    let rest = token.strip_prefix(prefix)?;
    match rest {
        "1" => Some(4.0),
        "1.5" => Some(6.0),
        "2" => Some(8.0),
        "2.5" => Some(10.0),
        "3" => Some(12.0),
        "3.5" => Some(14.0),
        "4" => Some(16.0),
        _ => rest.parse::<f64>().ok().map(|steps| steps * 4.0),
    }
}

pub(crate) fn evaluate_blinking_cursor(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        BLINKING_CURSOR_ID,
        snapshot,
        Status::Pass,
        Severity::Advisory,
        json!({
            "first_viewport_px": settings.cursor_first_viewport_px,
            "hero_top_px": settings.cursor_hero_top_px,
        }),
    );
    let Some(candidates) = extract_motion_slice(
        snapshot,
        &MotionSurfacePolicy {
            allowed_surfaces: &["browser"],
            unknown_surfaces: &["server", "html", "svg"],
            unknown_surface_note:
                "blinking-cursor requires live browser layout and computed animations.",
            inapplicable_note: "Native controls supply platform carets.",
            missing_note: "Caret candidates are unavailable for blinking-cursor.",
        },
        |motion| motion.caret_candidates.as_deref(),
        &mut result,
    ) else {
        return result;
    };
    let keyframes = snapshot
        .motion
        .as_deref()
        .map_or(&[][..], |motion| motion.keyframes.as_slice());

    for candidate in candidates {
        evaluate_caret_candidate(snapshot, candidate, keyframes, settings, &mut result);
    }

    if !result.findings.is_empty() {
        let has_warning = result.findings.iter().any(|finding| !finding.advisory);
        if has_warning {
            result.status = Status::Fail;
            result.severity = Severity::Warning;
        } else {
            result.status = Status::Advisory;
            result.severity = Severity::Advisory;
        }
    }
    result
}

fn evaluate_caret_candidate(
    snapshot: &Snapshot,
    candidate: &CaretCandidate,
    keyframes: &[KeyframeBehaviorSummary],
    settings: &RuleSettings,
    result: &mut CheckResult,
) {
    if CARET_SKIP_TAGS.contains(&candidate.tag_name.to_ascii_lowercase().as_str()) {
        return;
    }
    if candidate.editable_context || !has_infinite_iteration(&candidate.iteration_counts) {
        return;
    }
    let Some(blink_name) = find_blink_animation(&candidate.animation_names, keyframes) else {
        return;
    };
    let w = candidate.box_width_px;
    let h = candidate.box_height_px;
    if !(w.is_finite()
        && h.is_finite()
        && w > 0.0
        && h > 0.0
        && candidate.page_top_px.is_finite()
        && candidate.page_top_px <= settings.cursor_first_viewport_px)
    {
        return;
    }

    let glyph = is_cursor_glyph(&candidate.glyph_text);
    let block = !glyph && is_block_caret(candidate, settings);
    if !glyph && !block {
        return;
    }

    let in_hero = candidate.in_hero_region || candidate.page_top_px <= settings.cursor_hero_top_px;
    let severity = if in_hero {
        Severity::Warning
    } else {
        Severity::Advisory
    };
    let label = candidate
        .selector
        .clone()
        .unwrap_or_else(|| candidate.tag_name.clone());
    result.findings.push(Finding {
        check: BLINKING_CURSOR_ID.into(),
        severity,
        message: if in_hero {
            "A decorative caret blinks in the hero region.".into()
        } else {
            "A decorative caret blinks in the first viewport.".into()
        },
        selector: candidate.selector.clone(),
        target_identity: if label.is_empty() {
            snapshot.target.clone()
        } else {
            label.clone()
        },
        file: candidate.file.clone(),
        line: candidate.line,
        snippet: Some(format!(
            "{label} — {}x{}px blinking cursor (animation \"{blink_name}\") in the first viewport",
            format_num(w.round()),
            format_num(h.round()),
        )),
        values: json!({
            "widthPx": w,
            "heightPx": h,
            "animation": blink_name,
            "inHeroRegion": in_hero,
            "kind": if glyph { "glyph" } else { "block" },
        }),
        advisory: !in_hero,
    });
}

fn find_blink_animation(names: &[String], keyframes: &[KeyframeBehaviorSummary]) -> Option<String> {
    let valid: Vec<&str> = names
        .iter()
        .flat_map(|raw| raw.split(','))
        .map(str::trim)
        .filter(|name| !name.is_empty() && !name.eq_ignore_ascii_case("none"))
        .collect();
    if let Some(name) = valid
        .iter()
        .find(|name| contains_any_ascii_ci(name, BLINK_WORDS))
    {
        return Some((*name).to_string());
    }
    valid
        .iter()
        .find(|name| {
            keyframes
                .iter()
                .any(|kf| kf.name == **name && kf.readable && kf.toggles_visibility)
        })
        .map(|name| (*name).to_string())
}

fn is_block_caret(candidate: &CaretCandidate, settings: &RuleSettings) -> bool {
    if !candidate.glyph_text.trim().is_empty()
        || candidate.has_children
        || !candidate.has_fill_or_border
    {
        return false;
    }
    let w = candidate.box_width_px;
    let h = candidate.box_height_px;
    let vertical = (1.0..=24.0).contains(&w) && (6.0..=48.0).contains(&h) && h >= w;
    let underscore = (1.0..=6.0).contains(&h) && (4.0..=24.0).contains(&w);
    if !vertical && !underscore {
        return false;
    }
    let radius = candidate.border_radius_px;
    radius.is_finite() && radius < settings.pulsing_dot_min_radius_ratio * w.min(h)
}

pub(crate) fn evaluate_marquee(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        MARQUEE_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({ "min_travel_pct": settings.marquee_min_travel_pct }),
    );
    let Some(candidates) = extract_motion_slice(
        snapshot,
        &MotionSurfacePolicy {
            allowed_surfaces: &["server", "browser", "html", "svg"],
            unknown_surfaces: &[],
            unknown_surface_note: "",
            inapplicable_note: "marquee applies to web and markup surfaces only.",
            missing_note: "Marquee candidates are unavailable for marquee evaluation.",
        },
        |motion| motion.marquee_candidates.as_deref(),
        &mut result,
    ) else {
        return result;
    };
    let keyframes = snapshot
        .motion
        .as_deref()
        .map_or(&[][..], |motion| motion.keyframes.as_slice());

    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    for candidate in candidates {
        if candidate.is_marquee_tag {
            let selector = if candidate.selector.is_empty() {
                "marquee".to_string()
            } else {
                candidate.selector.clone()
            };
            if seen.insert((selector.clone(), String::new())) {
                result.findings.push(Finding {
                    check: MARQUEE_ID.into(),
                    severity: Severity::Warning,
                    message: "Content crawls sideways forever.".into(),
                    selector: Some(selector.clone()),
                    target_identity: selector,
                    file: candidate.file.clone(),
                    line: candidate.line,
                    snippet: Some("<marquee> element".into()),
                    values: json!({ "kind": "marquee-tag" }),
                    advisory: false,
                });
            }
            continue;
        }
        let Some(anim_name) = candidate.animation_name.as_deref() else {
            continue;
        };
        let kf = keyframes.iter().find(|entry| entry.name == anim_name);
        if candidate.single_pct_with_scale_or_opacity
            || kf.is_some_and(|entry| entry.single_pct_with_scale_or_opacity)
        {
            continue;
        }
        let travel_pct = candidate
            .travel_pct
            .or_else(|| kf.map(|entry| entry.translate_x_travel_pct))
            .unwrap_or(0.0);
        if !travel_pct.is_finite() || travel_pct < settings.marquee_min_travel_pct {
            continue;
        }
        if snapshot.surface == "browser" && candidate.carries_content == Some(false) {
            continue;
        }
        if !seen.insert((candidate.selector.clone(), anim_name.to_string())) {
            continue;
        }
        result.findings.push(Finding {
            check: MARQUEE_ID.into(),
            severity: Severity::Warning,
            message: "Content crawls sideways forever.".into(),
            selector: Some(candidate.selector.clone()),
            target_identity: candidate.selector.clone(),
            file: candidate.file.clone(),
            line: candidate.line,
            snippet: Some(format!(
                "{} — infinite horizontal loop animation \"{anim_name}\"",
                candidate.selector,
            )),
            values: json!({
                "animation": anim_name,
                "travelPct": travel_pct,
                "carriesContent": candidate.carries_content,
            }),
            advisory: false,
        });
    }

    if !result.findings.is_empty() {
        result.status = Status::Fail;
        result.severity = Severity::Warning;
    }
    result
}

fn contains_any_ascii_ci(haystack: &str, needles: &[&str]) -> bool {
    let lower = haystack.to_ascii_lowercase();
    needles.iter().any(|needle| lower.contains(needle))
}

fn first_bounce_name(names: &[String]) -> Option<String> {
    for raw in names {
        for part in raw.split(',').map(str::trim) {
            if !part.is_empty()
                && !part.eq_ignore_ascii_case("none")
                && contains_any_ascii_ci(part, BOUNCE_WORDS)
            {
                return Some(part.to_string());
            }
        }
    }
    None
}

fn has_class_token(class_list: &str, token: &str) -> bool {
    class_list.split_whitespace().any(|entry| entry == token)
}

fn has_infinite_iteration(counts: &[String]) -> bool {
    counts.iter().any(|entry| {
        entry
            .split(',')
            .any(|part| part.trim().eq_ignore_ascii_case("infinite"))
    })
}

fn parse_simple_length_px(token: &str) -> Option<f64> {
    let lower = token.trim().to_ascii_lowercase();
    if let Some(num) = lower.strip_suffix("px") {
        let value = num.parse::<f64>().ok()?;
        return value.is_finite().then_some(value);
    }
    if let Some(num) = lower.strip_suffix("rem") {
        let value = num.parse::<f64>().ok()?;
        return value.is_finite().then_some(value * 16.0);
    }
    if let Some(num) = lower.strip_suffix("em") {
        let value = num.parse::<f64>().ok()?;
        return value.is_finite().then_some(value * 16.0);
    }
    let value = lower.parse::<f64>().ok()?;
    value.is_finite().then_some(value)
}
