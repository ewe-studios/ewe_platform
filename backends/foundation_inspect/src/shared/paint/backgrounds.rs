//! Evaluate background, mask, inline SVG, and raster layer rules.
//!
//! Covers `radial-halo`, `radial-spotlight-glow`, `repeating-stripes-gradient`,
//! `codex-grid-background`, `shape-assembled-illustration`, `organic-clip-path`,
//! and `buried-raster`.
//!
//! Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
//! <https://github.com/pbakaus/impeccable>

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{
    channel_spread, color_to_hex, composite_color_over, contrast_ratio, extract_paint_slice,
    format_number, js_round, parse_css_color, relative_luminance, split_top_level, RgbaColor,
};
use crate::shared::{CheckResult, Finding, RuleSettings, Severity, Snapshot, Status};

pub(crate) const RADIAL_HALO_ID: &str = "radial-halo";
pub(crate) const RADIAL_SPOTLIGHT_GLOW_ID: &str = "radial-spotlight-glow";
pub(crate) const REPEATING_STRIPES_GRADIENT_ID: &str = "repeating-stripes-gradient";
pub(crate) const CODEX_GRID_BACKGROUND_ID: &str = "codex-grid-background";
pub(crate) const SHAPE_ASSEMBLED_ILLUSTRATION_ID: &str = "shape-assembled-illustration";
pub(crate) const ORGANIC_CLIP_PATH_ID: &str = "organic-clip-path";
pub(crate) const BURIED_RASTER_ID: &str = "buried-raster";

const fn default_true() -> bool {
    true
}

const fn default_one() -> f64 {
    1.0
}

// ---------------------------------------------------------------------------
// Data models for Feature 03
// ---------------------------------------------------------------------------

/// One color stop inside a radial gradient.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct RadialStopSample {
    /// Parsed stop color when not `transparent`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<RgbaColor>,
    /// Whether the stop token is `transparent`.
    pub is_transparent: bool,
    /// Optional pixel stop position in CSS pixels (px).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub px_position: Option<f64>,
}

/// One radial gradient declaration or layer for `radial-halo`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct RadialHaloSample {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional stable target identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_identity: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Optional per-sample dark-page flag (falls back to `PaintObservation::dark_page`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dark_page: Option<bool>,
    /// Whether the gradient is `repeating-radial-gradient`.
    pub is_repeating: bool,
    /// Whether the background declaration also contains a `url()`.
    pub has_url: bool,
    /// Ordered color stops of the radial gradient.
    #[serde(default)]
    pub stops: Vec<RadialStopSample>,
    /// Optional browser-measured surface colors under the halo for vignette exclusion.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub surface_colors: Vec<RgbaColor>,
}

/// One radial spotlight box for `radial-spotlight-glow`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct RadialSpotlightSample {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional stable target identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_identity: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Optional human-readable element label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Element box width in CSS px.
    pub width_px: f64,
    /// Element box height in CSS px.
    pub height_px: f64,
    /// Effective element opacity (`0.0..=1.0`).
    #[serde(default = "default_one")]
    pub opacity: f64,
    /// Share left visible by covering media siblings (`0.0..=1.0`, browser only).
    #[serde(default = "default_one")]
    pub covering_media_share: f64,
    /// Resolved backdrop color behind the glow, when readable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backdrop: Option<RgbaColor>,
    /// Explicit flag indicating backdrop could not be resolved for contrast scoring.
    pub backdrop_unreadable: bool,
    /// Whether rendered copy paints over the glowing box.
    pub behind_text: bool,
    /// Ordered color stops of the radial gradient.
    #[serde(default)]
    pub stops: Vec<RadialStopSample>,
}

impl Default for RadialSpotlightSample {
    fn default() -> Self {
        Self {
            selector: None,
            target_identity: None,
            line: None,
            label: None,
            width_px: 0.0,
            height_px: 0.0,
            opacity: 1.0,
            covering_media_share: 1.0,
            backdrop: None,
            backdrop_unreadable: false,
            behind_text: false,
            stops: Vec::new(),
        }
    }
}

/// One repeating-gradient declaration for `repeating-stripes-gradient`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct RepeatingGradientSample {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional stable target identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_identity: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Raw repeating gradient expression (for example `repeating-linear-gradient(...)`).
    pub gradient: String,
    /// Whether the selector paints on a live browser element that retains `repeating-`.
    #[serde(default = "default_true")]
    pub browser_stands: bool,
}

impl Default for RepeatingGradientSample {
    fn default() -> Self {
        Self {
            selector: None,
            target_identity: None,
            line: None,
            gradient: String::new(),
            browser_stands: true,
        }
    }
}

/// One rule block or inline style candidate for `codex-grid-background`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct GridBackgroundBlock {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional stable target identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_identity: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Count of matching hairline gradient layers in the block.
    pub hairline_count: u32,
    /// Whether `background-size` or shorthand declares a 1-to-3 digit pixel cell.
    pub has_pixel_cell: bool,
    /// Optional pixel cell size reported in finding values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell_px: Option<f64>,
    /// Whether the live browser element still paints a gradient.
    #[serde(default = "default_true")]
    pub browser_stands: bool,
}

impl Default for GridBackgroundBlock {
    fn default() -> Self {
        Self {
            selector: None,
            target_identity: None,
            line: None,
            hairline_count: 0,
            has_pixel_cell: false,
            cell_px: None,
            browser_stands: true,
        }
    }
}

/// One inline Scalable Vector Graphics (SVG) scene for `shape-assembled-illustration`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct InlineSvgScene {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional stable target identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_identity: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Optional source snippet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
    /// Resolved width in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width_px: Option<f64>,
    /// Resolved height in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height_px: Option<f64>,
    /// Count of rendered primitive shapes (`rect`, `circle`, `ellipse`, `polygon`).
    pub primitive_count: u32,
    /// Total drawn shapes including `<use>` references.
    pub drawn_count: u32,
    /// Count of distinct painted fill colors.
    pub distinct_fill_count: u32,
    /// Count of `<text>` and `<tspan>` descendants.
    pub text_node_count: u32,
    /// Whether the SVG contains a `<pattern>` element.
    pub has_pattern: bool,
    /// Whether rects form a variable-length bar-chart series.
    pub is_bar_series: bool,
}

/// One CSS `clip-path` declaration for `organic-clip-path`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct ClipContourSample {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional stable target identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_identity: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Raw CSS `clip-path` value (for example `polygon(...)` or `path("...")`).
    pub clip_path: String,
}

/// Which `buried-raster` check form a sample represents.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RasterBuriedForm {
    /// A gradient wash painted before the first `url()` in a background stack.
    #[default]
    Wash,
    /// An `<img>` or raster background painted at near-zero opacity.
    Opacity,
}

/// One raster wash or opacity layer for `buried-raster`.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Serialized observation contract carries independent raster exemption flags"
)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct RasterLayerSample {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional stable target identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_identity: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Optional source snippet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
    /// Optional image alt or label text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Buried-raster check form (`wash` or `opacity`).
    pub form: RasterBuriedForm,
    /// Stop alphas of gradients painted BEFORE the first `url()` in the stack.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pre_url_gradient_stop_alphas: Vec<f64>,
    /// Whether the enclosing rule declares a non-normal blend mode.
    pub blend_mode_waived: bool,
    /// Computed or declared element opacity (`0.0..=1.0`) for `opacity` form.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub element_opacity: Option<f64>,
    /// Whether the element tag is `img`.
    pub is_img: bool,
    /// Whether the element background carries a raster `url()`.
    pub has_raster_bg_url: bool,
    /// Whether the image source or every URL is an SVG.
    pub is_svg_source: bool,
    /// Whether browser state-layer rules exempt the element (icon, blur placeholder, crossfade).
    pub is_state_layer: bool,
}

// ---------------------------------------------------------------------------
// 11. radial-halo
// ---------------------------------------------------------------------------

#[allow(
    clippy::too_many_lines,
    reason = "Evaluates dark-page, ring-stop, alpha, chroma, and vignette gates"
)]
pub(crate) fn evaluate_radial_halo(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        RADIAL_HALO_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "radial_halo_max_ring_px": settings.radial_halo_max_ring_px,
            "radial_halo_max_far_alpha": settings.radial_halo_max_far_alpha,
            "radial_halo_min_near_alpha": settings.radial_halo_min_near_alpha,
            "radial_halo_min_spread": settings.radial_halo_min_spread,
        }),
    );

    let Some(samples) = extract_paint_slice(
        snapshot,
        &["server", "browser", "html", "native"],
        None,
        "Standalone SVG radialGradient elements do not use CSS radial-gradient halos.",
        "Radial halo observations are unavailable.",
        |paint| paint.radial_halos.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let page_dark = snapshot.paint.as_deref().and_then(|paint| paint.dark_page);
    let mut seen_snippets = BTreeSet::new();
    let mut unknown_dark_context = false;

    for (idx, sample) in samples.iter().enumerate() {
        let Some(is_dark) = sample.dark_page.or(page_dark) else {
            unknown_dark_context = true;
            continue;
        };
        if !is_dark || sample.is_repeating || sample.has_url || sample.stops.len() < 2 {
            continue;
        }
        if sample.stops.iter().any(|stop| {
            stop.px_position
                .is_some_and(|px| px.abs() <= settings.radial_halo_max_ring_px)
        }) {
            continue;
        }
        let first = &sample.stops[0];
        let last = &sample.stops[sample.stops.len() - 1];
        let last_alpha = if last.is_transparent {
            0.0
        } else {
            let Some(color) = last.color else {
                continue;
            };
            color.alpha_or_one()
        };
        if last_alpha > settings.radial_halo_max_far_alpha {
            continue;
        }
        if first.is_transparent {
            continue;
        }
        let Some(first_color) = first.color else {
            continue;
        };
        if first_color.alpha_or_one() < settings.radial_halo_min_near_alpha
            || channel_spread(first_color) < settings.radial_halo_min_spread
        {
            continue;
        }
        // Browser vignette exclusion: stop no lighter than every measured surface passes.
        if !sample.surface_colors.is_empty() {
            let halo_lum = relative_luminance(first_color);
            if sample
                .surface_colors
                .iter()
                .all(|&surface| relative_luminance(surface) >= halo_lum)
            {
                continue;
            }
        }

        let first_hex = color_to_hex(first_color);
        let snippet = format!("radial-gradient halo ({first_hex} → transparent) on dark page");
        if !seen_snippets.insert(snippet.clone()) {
            continue;
        }
        let target_id = sample
            .target_identity
            .clone()
            .or_else(|| sample.selector.clone())
            .unwrap_or_else(|| format!("radial-halo-{idx}"));
        result.findings.push(Finding {
            check: RADIAL_HALO_ID.into(),
            severity: Severity::Warning,
            message: "A chromatic radial-gradient halo sits on a dark page.".into(),
            selector: sample.selector.clone(),
            target_identity: target_id,
            file: None,
            line: sample.line.unwrap_or(0),
            snippet: Some(snippet),
            values: json!({
                "firstStop": first_hex,
                "lastStop": "transparent",
            }),
            advisory: false,
        });
    }

    if result.findings.is_empty() {
        if unknown_dark_context {
            result.status = Status::Unknown;
            result
                .notes
                .push("Dark page context is unavailable for radial-halo evaluation.".into());
        }
    } else {
        result.status = Status::Fail;
        result.severity = Severity::Warning;
    }

    result
}

// ---------------------------------------------------------------------------
// 12. radial-spotlight-glow
// ---------------------------------------------------------------------------

#[allow(
    clippy::too_many_lines,
    reason = "Evaluates declaration, size, and prominence gates for spotlight glows"
)]
pub(crate) fn evaluate_radial_spotlight_glow(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        RADIAL_SPOTLIGHT_GLOW_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "radial_spotlight_min_width_px": settings.radial_spotlight_min_width_px,
            "radial_spotlight_min_height_px": settings.radial_spotlight_min_height_px,
            "radial_spotlight_max_center_alpha": settings.radial_spotlight_max_center_alpha,
            "radial_glow_min_effective_alpha": settings.radial_glow_min_effective_alpha,
            "radial_glow_min_contrast": settings.radial_glow_min_contrast,
        }),
    );

    let Some(samples) = extract_paint_slice(
        snapshot,
        &["server", "browser", "html", "native"],
        None,
        "Standalone SVG radialGradient elements do not use CSS radial spotlight backgrounds.",
        "Radial spotlight observations are unavailable.",
        |paint| paint.radial_spotlights.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let mut unreadable_backdrop = false;

    for (idx, sample) in samples.iter().enumerate() {
        if sample.stops.len() < 2 {
            continue;
        }
        // Declaration gate.
        let last = &sample.stops[sample.stops.len() - 1];
        let last_alpha = if last.is_transparent {
            0.0
        } else {
            last.color.map_or(1.0, RgbaColor::alpha_or_one)
        };
        if last_alpha > settings.radial_halo_max_far_alpha {
            continue;
        }
        let colored: Vec<RgbaColor> = sample
            .stops
            .iter()
            .filter(|stop| !stop.is_transparent)
            .filter_map(|stop| stop.color)
            .filter(|color| color.alpha_or_one() > settings.radial_halo_max_far_alpha)
            .collect();
        if colored.is_empty() || colored.len() > 2 {
            continue;
        }
        if colored
            .iter()
            .any(|color| color.alpha_or_one() >= settings.radial_spotlight_max_center_alpha)
        {
            continue;
        }
        let chromatic: Vec<RgbaColor> = colored
            .into_iter()
            .filter(|&color| channel_spread(color) >= settings.radial_spotlight_min_spread)
            .collect();
        if chromatic.is_empty() {
            continue;
        }

        // Size gate.
        if !sample.width_px.is_finite()
            || !sample.height_px.is_finite()
            || sample.width_px < settings.radial_spotlight_min_width_px
            || sample.height_px < settings.radial_spotlight_min_height_px
        {
            continue;
        }

        if sample.backdrop.is_none() && sample.backdrop_unreadable {
            unreadable_backdrop = true;
            continue;
        }

        // Prominence gate.
        let base_opacity = if sample.opacity.is_finite() {
            sample.opacity.clamp(0.0, 1.0)
        } else {
            1.0
        };
        let media_share = if sample.covering_media_share.is_finite() {
            sample.covering_media_share.clamp(0.0, 1.0)
        } else {
            1.0
        };
        let eff_opacity = base_opacity * media_share;

        let mut best: Option<(RgbaColor, f64)> = None;
        for &stop in &chromatic {
            let effective = stop.alpha_or_one() * eff_opacity;
            if effective < settings.radial_glow_min_effective_alpha {
                continue;
            }
            let score = match sample.backdrop {
                Some(backdrop) => {
                    let peak = composite_color_over(
                        RgbaColor::rgba(stop.r, stop.g, stop.b, effective),
                        backdrop,
                    );
                    let ratio = contrast_ratio(peak, backdrop);
                    if ratio < settings.radial_glow_min_contrast {
                        continue;
                    }
                    ratio
                }
                None => effective,
            };
            if best.is_none_or(|(_, best_score)| score > best_score) {
                best = Some((stop, score));
            }
        }

        let Some((strongest, _)) = best else {
            continue;
        };
        if !sample.behind_text {
            continue;
        }

        let label = sample
            .label
            .as_deref()
            .filter(|text| !text.is_empty())
            .unwrap_or("section");
        let hex = color_to_hex(strongest);
        let width_rounded = js_round(sample.width_px);
        let height_rounded = js_round(sample.height_px);
        let target_id = sample
            .target_identity
            .clone()
            .or_else(|| sample.selector.clone())
            .unwrap_or_else(|| format!("radial-spotlight-{idx}"));
        result.findings.push(Finding {
            check: RADIAL_SPOTLIGHT_GLOW_ID.into(),
            severity: Severity::Warning,
            message: "A bright radial spotlight glow floats behind the copy.".into(),
            selector: sample.selector.clone(),
            target_identity: target_id,
            file: None,
            line: sample.line.unwrap_or(0),
            snippet: Some(format!(
                "radial-gradient spotlight glow \"{label}\" ({hex} a{:.2} → transparent) on {}x{} surface",
                strongest.alpha_or_one(),
                format_number(width_rounded),
                format_number(height_rounded),
            )),
            values: json!({
                "label": label,
                "stop": hex,
                "alpha": (strongest.alpha_or_one() * 100.0).round() / 100.0,
                "width": width_rounded,
                "height": height_rounded,
            }),
            advisory: false,
        });
    }

    if result.findings.is_empty() {
        if unreadable_backdrop {
            result.status = Status::Unknown;
            result
                .notes
                .push("Backdrop could not be resolved for radial spotlight contrast.".into());
        }
    } else {
        result.status = Status::Fail;
        result.severity = Severity::Warning;
    }

    result
}

// ---------------------------------------------------------------------------
// 13. repeating-stripes-gradient
// ---------------------------------------------------------------------------

fn gradient_position_fraction(token: &str) -> Option<f64> {
    let mut cleaned: String = token
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect::<String>()
        .to_ascii_lowercase();
    while let Some(inner) = cleaned
        .strip_prefix("calc(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        cleaned = inner.to_string();
    }
    let split = cleaned
        .find(|ch: char| !(ch.is_ascii_digit() || ch == '.' || ch == '-' || ch == '+'))
        .unwrap_or(cleaned.len());
    if split == 0 {
        return None;
    }
    let num: f64 = cleaned[..split].parse().ok()?;
    if !num.is_finite() {
        return None;
    }
    if num == 0.0 {
        return Some(0.0);
    }
    let full = match &cleaned[split..] {
        "%" => 100.0,
        "deg" => 360.0,
        "grad" => 400.0,
        "turn" => 1.0,
        _ => return None,
    };
    Some(num / full)
}

fn repeating_gradient_repeats(gradient: &str) -> bool {
    let lower = gradient.to_ascii_lowercase();
    let Some(start) = lower.find("repeating-") else {
        return false;
    };
    let tail = &gradient[start..];
    let lower_tail = &lower[start..];
    let is_radial = lower_tail.starts_with("repeating-radial-gradient");
    if !(lower_tail.starts_with("repeating-linear-gradient")
        || is_radial
        || lower_tail.starts_with("repeating-conic-gradient"))
    {
        return false;
    }
    let Some(open) = tail.find('(') else {
        return false;
    };
    let args = &tail[open + 1..];
    let stops = split_top_level(args, |ch| ch == ',');
    if stops.is_empty() {
        return true;
    }
    let tokenize = |stop: &str| -> Vec<String> {
        split_top_level(stop, char::is_whitespace)
            .into_iter()
            .map(str::to_ascii_lowercase)
            .collect()
    };
    let first_stop_tokens = tokenize(stops[0]);
    let first_index = match first_stop_tokens.first().map(String::as_str) {
        Some(tok)
            if parse_css_color(tok).is_some() || matches!(tok, "transparent" | "currentcolor") =>
        {
            0
        }
        Some(tok) if tok.contains("var(") => return true,
        _ => 1,
    };
    if stops.len() < first_index + 2 {
        return true;
    }
    if is_radial && first_index == 1 {
        let prelude = first_stop_tokens;
        let mut idx = 0usize;
        while idx < prelude.len() {
            match prelude[idx].as_str() {
                "at" => {
                    idx += 1;
                    while idx < prelude.len() && prelude[idx] != "in" {
                        idx += 1;
                    }
                }
                "in" => {
                    idx += 2;
                    if prelude.get(idx + 1).is_some_and(|tok| tok == "hue") {
                        idx += 2;
                    }
                }
                "circle" | "ellipse" | "farthest-corner" => idx += 1,
                _ => return true,
            }
        }
    }
    let first = tokenize(stops[first_index]);
    let last = tokenize(stops[stops.len() - 1]);
    if last.len() == 1 && last[0].contains("var(") {
        return true;
    }
    let starts_at_zero = first
        .get(1)
        .is_none_or(|pos| gradient_position_fraction(pos) == Some(0.0));
    let ends_at_full = last.len() == 1
        || last
            .last()
            .is_some_and(|pos| gradient_position_fraction(pos) == Some(1.0));
    !(starts_at_zero && ends_at_full)
}

pub(crate) fn evaluate_repeating_stripes_gradient(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        REPEATING_STRIPES_GRADIENT_ID,
        snapshot,
        Status::Pass,
        Severity::Advisory,
        json!({
            "pick_max_candidates": settings.pattern_pick_max_candidates,
        }),
    );

    let Some(samples) = extract_paint_slice(
        snapshot,
        &["server", "browser", "html"],
        None,
        "Surface does not use CSS repeating-gradient background declarations.",
        "Repeating gradient observations are unavailable.",
        |paint| paint.repeating_gradients.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let is_browser = snapshot.surface == "browser";
    let mut offered = 0u32;

    for (idx, sample) in samples.iter().enumerate() {
        if !repeating_gradient_repeats(&sample.gradient) {
            continue;
        }
        offered += 1;
        if offered > settings.pattern_pick_max_candidates {
            break;
        }
        if is_browser && !sample.browser_stands {
            continue;
        }
        let target_id = sample
            .target_identity
            .clone()
            .or_else(|| sample.selector.clone())
            .unwrap_or_else(|| format!("repeating-gradient-{idx}"));
        result.status = Status::Advisory;
        result.severity = Severity::Advisory;
        result.findings.push(Finding {
            check: REPEATING_STRIPES_GRADIENT_ID.into(),
            severity: Severity::Advisory,
            message: "A repeating gradient tiles as surface decoration.".into(),
            selector: sample.selector.clone(),
            target_identity: target_id,
            file: None,
            line: sample.line.unwrap_or(0),
            snippet: Some("repeating-gradient decorative stripes".into()),
            values: json!({ "gradient": sample.gradient }),
            advisory: true,
        });
        break;
    }

    result
}

// ---------------------------------------------------------------------------
// 14. codex-grid-background
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_codex_grid_background(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        CODEX_GRID_BACKGROUND_ID,
        snapshot,
        Status::Pass,
        Severity::Advisory,
        json!({
            "codex_grid_min_hairlines": settings.codex_grid_min_hairlines,
            "pick_max_candidates": settings.pattern_pick_max_candidates,
        }),
    );

    let Some(blocks) = extract_paint_slice(
        snapshot,
        &["server", "browser", "html"],
        None,
        "Surface does not use CSS hairline gradient grid declarations.",
        "Grid-line background observations are unavailable.",
        |paint| paint.grid_blocks.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let is_browser = snapshot.surface == "browser";
    let mut offered = 0u32;

    for (idx, block) in blocks.iter().enumerate() {
        if block.hairline_count < settings.codex_grid_min_hairlines || !block.has_pixel_cell {
            continue;
        }
        offered += 1;
        if offered > settings.pattern_pick_max_candidates {
            break;
        }
        if is_browser && !block.browser_stands {
            continue;
        }
        let target_id = block
            .target_identity
            .clone()
            .or_else(|| block.selector.clone())
            .unwrap_or_else(|| format!("grid-block-{idx}"));
        result.status = Status::Advisory;
        result.severity = Severity::Advisory;
        result.findings.push(Finding {
            check: CODEX_GRID_BACKGROUND_ID.into(),
            severity: Severity::Advisory,
            message: "A two-axis hairline grid tiles as background decoration.".into(),
            selector: block.selector.clone(),
            target_identity: target_id,
            file: None,
            line: block.line.unwrap_or(0),
            snippet: Some("two-axis grid-line gradient background".into()),
            values: json!({
                "hairlines": block.hairline_count,
                "cellPx": block.cell_px,
            }),
            advisory: true,
        });
        break;
    }

    result
}

// ---------------------------------------------------------------------------
// 15. shape-assembled-illustration
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_shape_assembled_illustration(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        SHAPE_ASSEMBLED_ILLUSTRATION_ID,
        snapshot,
        Status::Pass,
        Severity::Advisory,
        json!({
            "svg_min_primitives": settings.svg_min_primitives,
            "svg_primitive_share_min": settings.svg_primitive_share_min,
            "svg_min_dim_px": settings.svg_min_dim_px,
            "svg_min_fill_colors": settings.svg_min_fill_colors,
            "svg_max_text_nodes": settings.svg_max_text_nodes,
        }),
    );

    let Some(scenes) = extract_paint_slice(
        snapshot,
        &["server", "html", "svg", "native"],
        None,
        "Live browser computed styles lack inline SVG source for shape-assembled-illustration.",
        "Inline SVG scene observations are unavailable.",
        |paint| paint.svg_scenes.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    for (idx, scene) in scenes.iter().enumerate() {
        if scene.text_node_count > settings.svg_max_text_nodes
            || scene.has_pattern
            || scene.is_bar_series
        {
            continue;
        }
        if scene.primitive_count < settings.svg_min_primitives
            || scene.drawn_count < scene.primitive_count
        {
            continue;
        }
        if f64::from(scene.primitive_count)
            < f64::from(scene.drawn_count) * settings.svg_primitive_share_min
        {
            continue;
        }
        let (Some(width), Some(height)) = (scene.width_px, scene.height_px) else {
            continue;
        };
        if !width.is_finite()
            || !height.is_finite()
            || width < settings.svg_min_dim_px
            || height < settings.svg_min_dim_px
        {
            continue;
        }
        if scene.distinct_fill_count < settings.svg_min_fill_colors {
            continue;
        }

        let target_id = scene
            .target_identity
            .clone()
            .or_else(|| scene.selector.clone())
            .unwrap_or_else(|| format!("svg-scene-{idx}"));
        let w_round = js_round(width);
        let h_round = js_round(height);
        let snippet = scene.snippet.clone().unwrap_or_else(|| {
            format!(
                "inline <svg> scene: {} primitive shapes, ~{}x{}px, {} fill colors",
                scene.primitive_count,
                format_number(w_round),
                format_number(h_round),
                scene.distinct_fill_count
            )
        });
        result.findings.push(Finding {
            check: SHAPE_ASSEMBLED_ILLUSTRATION_ID.into(),
            severity: Severity::Advisory,
            message: format!(
                "An inline SVG builds a scene from {} primitive shapes.",
                scene.primitive_count
            ),
            selector: scene.selector.clone(),
            target_identity: target_id,
            file: None,
            line: scene.line.unwrap_or(0),
            snippet: Some(snippet),
            values: json!({
                "primitives": scene.primitive_count,
                "widthPx": w_round,
                "heightPx": h_round,
                "fillColors": scene.distinct_fill_count,
            }),
            advisory: true,
        });
    }

    if !result.findings.is_empty() {
        result.status = Status::Advisory;
        result.severity = Severity::Advisory;
    }

    result
}

// ---------------------------------------------------------------------------
// 16. organic-clip-path
// ---------------------------------------------------------------------------

fn polygon_coordinate_key(token: &str) -> String {
    let key: String = token
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect::<String>()
        .to_ascii_lowercase();
    let unit_start = key
        .find(|ch: char| !(ch.is_ascii_digit() || ch == '.' || ch == '-' || ch == '+'))
        .unwrap_or(key.len());
    let number = &key[..unit_start];
    if !number.is_empty() && number.parse::<f64>().is_ok_and(|value| value == 0.0) {
        return "0".into();
    }
    key
}

fn polygon_is_rectilinear(body: &str) -> bool {
    let mut vertices = Vec::new();
    for (idx, point) in split_top_level(body, |ch| ch == ',')
        .into_iter()
        .enumerate()
    {
        let coords = split_top_level(point, char::is_whitespace);
        if idx == 0
            && coords.len() == 1
            && matches!(
                coords[0].to_ascii_lowercase().as_str(),
                "nonzero" | "evenodd"
            )
        {
            continue;
        }
        let [x, y] = coords.as_slice() else {
            return false;
        };
        vertices.push((polygon_coordinate_key(x), polygon_coordinate_key(y)));
    }
    if vertices.len() < 3 {
        return false;
    }
    (0..vertices.len()).all(|idx| {
        let a = &vertices[idx];
        let b = &vertices[(idx + 1) % vertices.len()];
        a.0 == b.0 || a.1 == b.1
    })
}

fn polygon_coordinate_number(token: &str) -> Option<(f64, String)> {
    let trimmed = token.trim().to_ascii_lowercase();
    let unit_start = trimmed
        .find(|ch: char| !(ch.is_ascii_digit() || ch == '.' || ch == '-' || ch == '+'))
        .unwrap_or(trimmed.len());
    let value: f64 = trimmed[..unit_start].parse().ok()?;
    let unit = &trimmed[unit_start..];
    if !unit.chars().all(|ch| ch.is_ascii_alphabetic() || ch == '%') {
        return None;
    }
    Some((
        value,
        if value == 0.0 {
            String::new()
        } else {
            unit.to_string()
        },
    ))
}

fn teeth_alternate(along: &[f64], step: f64, across: &[f64]) -> bool {
    let n = along.len();
    let mut swings = 0usize;
    let mut last: Option<f64> = None;
    for i in 0..n {
        let j = (i + 1) % n;
        if ((along[j] - along[i]).abs() - step).abs() > 0.5 {
            last = None;
            continue;
        }
        let swing = across[j] - across[i];
        if swing.abs() < 0.01 {
            continue;
        }
        if let Some(prev) = last {
            if prev.signum() == swing.signum() || (prev.abs() - swing.abs()).abs() > 0.5 {
                return false;
            }
        }
        last = Some(swing);
        swings += 1;
    }
    swings >= 3
}

fn polygon_is_zigzag(body: &str) -> bool {
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for (idx, point) in split_top_level(body, |ch| ch == ',')
        .into_iter()
        .enumerate()
    {
        let coords = split_top_level(point, char::is_whitespace);
        if idx == 0
            && coords.len() == 1
            && matches!(
                coords[0].to_ascii_lowercase().as_str(),
                "nonzero" | "evenodd"
            )
        {
            continue;
        }
        let [x, y] = coords.as_slice() else {
            return false;
        };
        let (Some(x_val), Some(y_val)) =
            (polygon_coordinate_number(x), polygon_coordinate_number(y))
        else {
            return false;
        };
        xs.push(x_val);
        ys.push(y_val);
    }
    let one_unit = |values: &[(f64, String)]| {
        let mut units = values
            .iter()
            .map(|(_, unit)| unit.as_str())
            .filter(|unit| !unit.is_empty());
        let first = units.next();
        units.all(|unit| Some(unit) == first)
    };
    if xs.len() < 3 || !one_unit(&xs) || !one_unit(&ys) {
        return false;
    }
    let distinct = |values: &[(f64, String)]| {
        let mut out: Vec<f64> = Vec::new();
        for (num, _) in values {
            if !out.iter().any(|existing| (existing - num).abs() < 0.01) {
                out.push(*num);
            }
        }
        out.sort_by(f64::total_cmp);
        out
    };
    let even_steps = |sorted: &[f64]| {
        sorted.len() >= 3 && {
            let step = sorted[1] - sorted[0];
            step > 0.0
                && sorted
                    .windows(2)
                    .all(|pair| ((pair[1] - pair[0]) - step).abs() <= 0.5)
        }
    };
    let dx = distinct(&xs);
    let dy = distinct(&ys);
    let xv: Vec<f64> = xs.iter().map(|(n, _)| *n).collect();
    let yv: Vec<f64> = ys.iter().map(|(n, _)| *n).collect();
    ((2..=4).contains(&dx.len()) && even_steps(&dy) && teeth_alternate(&yv, dy[1] - dy[0], &xv))
        || ((2..=4).contains(&dy.len())
            && even_steps(&dx)
            && teeth_alternate(&xv, dx[1] - dx[0], &yv))
}

fn count_off_grid_numbers(body: &str, grid_step: f64, grid_tolerance: f64) -> usize {
    let mut off_grid = 0usize;
    let bytes = body.as_bytes();
    let mut idx = 0usize;
    while idx < bytes.len() {
        let b = bytes[idx];
        if b == b'-' || b == b'.' || b.is_ascii_digit() {
            let start = idx;
            if b == b'-' {
                idx += 1;
            }
            let mut has_digit = false;
            while idx < bytes.len() && (bytes[idx].is_ascii_digit() || bytes[idx] == b'.') {
                if bytes[idx].is_ascii_digit() {
                    has_digit = true;
                }
                idx += 1;
            }
            if has_digit {
                if let Ok(value) = body[start..idx].parse::<f64>() {
                    if (value - (value / grid_step).round() * grid_step).abs() > grid_tolerance {
                        off_grid += 1;
                    }
                }
            }
        } else {
            idx += 1;
        }
    }
    off_grid
}

fn organic_polygon_vertices(body: &str, settings: &RuleSettings) -> Option<usize> {
    let points = split_top_level(body, |ch| ch == ',');
    if points.len() < settings.organic_polygon_min_vertices as usize {
        return None;
    }
    let off_grid = count_off_grid_numbers(
        body,
        settings.organic_polygon_grid_step,
        settings.organic_polygon_grid_tolerance,
    );
    if off_grid < points.len() || polygon_is_rectilinear(body) || polygon_is_zigzag(body) {
        return None;
    }
    Some(points.len())
}

fn lerp_point(a: (f64, f64), b: (f64, f64), t: f64) -> (f64, f64) {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

fn sample_cubic(p0: (f64, f64), p1: (f64, f64), p2: (f64, f64), p3: (f64, f64)) -> Vec<(f64, f64)> {
    let mut out = Vec::with_capacity(16);
    for step in 1..=16 {
        let t = f64::from(step) / 17.0;
        let mt = 1.0 - t;
        let x = mt * mt * mt * p0.0
            + 3.0 * mt * mt * t * p1.0
            + 3.0 * mt * t * t * p2.0
            + t * t * t * p3.0;
        let y = mt * mt * mt * p0.1
            + 3.0 * mt * mt * t * p1.1
            + 3.0 * mt * t * t * p2.1
            + t * t * t * p3.1;
        out.push((x, y));
    }
    out
}

fn tokenize_svg_path(data: &str) -> Vec<&str> {
    let mut tokens = Vec::new();
    let bytes = data.as_bytes();
    let mut idx = 0usize;
    while idx < bytes.len() {
        let b = bytes[idx];
        if b.is_ascii_alphabetic() {
            tokens.push(&data[idx..=idx]);
            idx += 1;
        } else if b == b'+' || b == b'-' || b == b'.' || b.is_ascii_digit() {
            let start = idx;
            if b == b'+' || b == b'-' {
                idx += 1;
            }
            while idx < bytes.len() && bytes[idx].is_ascii_digit() {
                idx += 1;
            }
            if idx < bytes.len() && bytes[idx] == b'.' {
                idx += 1;
                while idx < bytes.len() && bytes[idx].is_ascii_digit() {
                    idx += 1;
                }
            }
            if idx < bytes.len() && (bytes[idx] == b'e' || bytes[idx] == b'E') {
                let exp_start = idx;
                idx += 1;
                if idx < bytes.len() && (bytes[idx] == b'+' || bytes[idx] == b'-') {
                    idx += 1;
                }
                let digits_start = idx;
                while idx < bytes.len() && bytes[idx].is_ascii_digit() {
                    idx += 1;
                }
                if idx == digits_start {
                    idx = exp_start;
                }
            }
            if idx > start {
                tokens.push(&data[start..idx]);
            }
        } else {
            idx += 1;
        }
    }
    tokens
}

#[allow(
    clippy::too_many_lines,
    reason = "SVG path command walker mirrors the rounded-rectangle exclusion spec"
)]
fn path_is_rounded_rectangle(body: &str) -> bool {
    let raw = body.split(')').next().unwrap_or("").replace("&quot;", "\"");
    let stripped = match raw.find(',') {
        Some(idx)
            if matches!(
                raw[..idx].trim().to_ascii_lowercase().as_str(),
                "nonzero" | "evenodd"
            ) =>
        {
            &raw[idx + 1..]
        }
        _ => raw.as_str(),
    };
    let data = stripped.trim_matches(|ch: char| ch == '"' || ch == '\'' || ch.is_whitespace());
    let tokens = tokenize_svg_path(data);
    let mut points = Vec::new();
    let mut segments = Vec::new();
    let (mut cur, mut start) = ((0.0_f64, 0.0_f64), (0.0_f64, 0.0_f64));
    let mut last_cubic: Option<(f64, f64)> = None;
    let mut last_quad: Option<(f64, f64)> = None;
    let mut idx = 0usize;
    let mut cmd: Option<char> = None;

    while idx < tokens.len() {
        let tok = tokens[idx];
        let first = tok.chars().next().unwrap_or(' ');
        if first.is_ascii_alphabetic() {
            cmd = Some(first);
            idx += 1;
            if first == 'Z' || first == 'z' {
                last_cubic = None;
                last_quad = None;
                if cur != start {
                    segments.push((cur, start, true));
                }
                cur = start;
                points.push(cur);
                cmd = None;
            }
            continue;
        }
        let Some(command) = cmd else {
            return false;
        };
        let arity = match command.to_ascii_uppercase() {
            'M' | 'L' | 'T' => 2,
            'H' | 'V' => 1,
            'C' => 6,
            'S' | 'Q' => 4,
            'A' => 7,
            _ => return false,
        };
        if idx + arity > tokens.len() {
            return false;
        }
        let mut args = Vec::with_capacity(arity);
        for token in &tokens[idx..idx + arity] {
            match token.parse::<f64>() {
                Ok(value) if value.is_finite() => args.push(value),
                _ => return false,
            }
        }
        idx += arity;
        let rel = command.is_ascii_lowercase();
        let base = if rel { cur } else { (0.0, 0.0) };
        let end = match command.to_ascii_uppercase() {
            'H' => (if rel { cur.0 + args[0] } else { args[0] }, cur.1),
            'V' => (cur.0, if rel { cur.1 + args[0] } else { args[0] }),
            _ => (base.0 + args[arity - 2], base.1 + args[arity - 1]),
        };
        let at = |offset: usize| (base.0 + args[offset], base.1 + args[offset + 1]);
        let reflect = |ctrl: Option<(f64, f64)>| {
            ctrl.map_or(cur, |point| (2.0 * cur.0 - point.0, 2.0 * cur.1 - point.1))
        };
        let (mut next_cubic, mut next_quad) = (None, None);
        match command.to_ascii_uppercase() {
            'C' => {
                let (c1, c2) = (at(0), at(2));
                points.extend(sample_cubic(cur, c1, c2, end));
                next_cubic = Some(c2);
            }
            'S' => {
                let (c1, c2) = (reflect(last_cubic), at(0));
                points.extend(sample_cubic(cur, c1, c2, end));
                next_cubic = Some(c2);
            }
            'Q' => {
                let ctrl = at(0);
                points.extend(sample_cubic(
                    cur,
                    lerp_point(cur, ctrl, 2.0 / 3.0),
                    lerp_point(end, ctrl, 2.0 / 3.0),
                    end,
                ));
                next_quad = Some(ctrl);
            }
            'T' => {
                let ctrl = reflect(last_quad);
                points.extend(sample_cubic(
                    cur,
                    lerp_point(cur, ctrl, 2.0 / 3.0),
                    lerp_point(end, ctrl, 2.0 / 3.0),
                    end,
                ));
                next_quad = Some(ctrl);
            }
            'A' => {
                // Sample linear midpoint for arc endpoints; bounding box covers endpoints.
                points.push(lerp_point(cur, end, 0.5));
            }
            _ => {}
        }
        last_cubic = next_cubic;
        last_quad = next_quad;
        match command.to_ascii_uppercase() {
            'M' => {
                start = end;
                cmd = Some(if rel { 'l' } else { 'L' });
            }
            'L' | 'H' | 'V' => segments.push((cur, end, true)),
            _ => segments.push((cur, end, false)),
        }
        cur = end;
        points.push(cur);
    }

    let lines: Vec<_> = segments
        .iter()
        .filter(|seg| seg.2)
        .map(|seg| (seg.0, seg.1))
        .collect();
    if lines.len() < 4 || points.is_empty() {
        return false;
    }
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for (x, y) in &points {
        min_x = min_x.min(*x);
        max_x = max_x.max(*x);
        min_y = min_y.min(*y);
        max_y = max_y.max(*y);
    }
    let tol = 0.01 * (max_x - min_x).max(max_y - min_y).max(1.0);
    let near = |a: f64, b: f64| (a - b).abs() <= tol;
    let mut edges = [false; 4];
    for (a, b) in &lines {
        let side = if near(a.1, min_y) && near(b.1, min_y) {
            0
        } else if near(a.0, max_x) && near(b.0, max_x) {
            1
        } else if near(a.1, max_y) && near(b.1, max_y) {
            2
        } else if near(a.0, min_x) && near(b.0, min_x) {
            3
        } else {
            return false;
        };
        edges[side] = true;
    }
    if !edges.iter().all(|&hit| hit) {
        return false;
    }
    let on_edges = |point: (f64, f64)| -> Vec<usize> {
        let mut out = Vec::new();
        if near(point.1, min_y) {
            out.push(0);
        }
        if near(point.0, max_x) {
            out.push(1);
        }
        if near(point.1, max_y) {
            out.push(2);
        }
        if near(point.0, min_x) {
            out.push(3);
        }
        out
    };
    let Some(first_line) = segments.iter().position(|seg| seg.2) else {
        return false;
    };
    let total = segments.len();
    let mut run: Option<((f64, f64), (f64, f64))> = None;
    for offset in 1..=total {
        let seg = segments[(first_line + offset) % total];
        if seg.2 {
            if let Some((a, b)) = run.take() {
                let ea = on_edges(a);
                let eb = on_edges(b);
                if !ea.iter().any(|x| eb.iter().any(|y| x % 2 != y % 2)) {
                    return false;
                }
            }
        } else {
            run = Some(match run {
                Some((a, _)) => (a, seg.1),
                None => (seg.0, seg.1),
            });
        }
    }
    true
}

fn parse_clip_fn(clip_path: &str) -> Option<(&'static str, &str)> {
    let trimmed = clip_path.trim();
    let lower = trimmed.to_ascii_lowercase();
    let (kind, prefix_len) = if lower.starts_with("polygon(") {
        ("polygon", "polygon(".len())
    } else if lower.starts_with("path(") {
        ("path", "path(".len())
    } else {
        return None;
    };
    let rest = &trimmed[prefix_len..];
    let body = rest.strip_suffix(')').unwrap_or(rest);
    Some((kind, body))
}

#[allow(
    clippy::too_many_lines,
    reason = "Evaluates both polygon and path organic clip-path branches with deduplication"
)]
pub(crate) fn evaluate_organic_clip_path(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        ORGANIC_CLIP_PATH_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "organic_polygon_min_vertices": settings.organic_polygon_min_vertices,
            "organic_path_min_curves": settings.organic_path_min_curves,
        }),
    );

    let Some(samples) = extract_paint_slice(
        snapshot,
        &["server", "browser", "html", "native"],
        None,
        "Standalone SVG clipPath elements do not use CSS clip-path declarations.",
        "Clip-path observations are unavailable.",
        |paint| paint.clip_paths.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let mut seen = BTreeSet::new();

    for (idx, sample) in samples.iter().enumerate() {
        let Some((kind, body)) = parse_clip_fn(&sample.clip_path) else {
            continue;
        };
        let target_id = sample
            .target_identity
            .clone()
            .or_else(|| sample.selector.clone())
            .unwrap_or_else(|| format!("clip-path-{idx}"));

        if kind == "polygon" {
            let Some(vertices) = organic_polygon_vertices(body, settings) else {
                continue;
            };
            let snippet = format!(
                "clip-path: polygon() with {vertices} vertices approximating an organic contour"
            );
            let dedup_key = (sample.selector.clone(), snippet.clone());
            if !seen.insert(dedup_key) {
                continue;
            }
            result.findings.push(Finding {
                check: ORGANIC_CLIP_PATH_ID.into(),
                severity: Severity::Warning,
                message: format!(
                    "A clip-path polygon with {vertices} vertices approximates an organic contour."
                ),
                selector: sample.selector.clone(),
                target_identity: target_id,
                file: None,
                line: sample.line.unwrap_or(0),
                snippet: Some(snippet),
                values: json!({
                    "kind": "polygon",
                    "vertices": vertices,
                }),
                advisory: false,
            });
        } else {
            let curves = body
                .chars()
                .filter(|ch| {
                    matches!(
                        ch,
                        'C' | 'S' | 'Q' | 'T' | 'A' | 'c' | 's' | 'q' | 't' | 'a'
                    )
                })
                .count();
            if curves < settings.organic_path_min_curves as usize || path_is_rounded_rectangle(body)
            {
                continue;
            }
            let snippet = format!("clip-path: path() with {curves} curve segments");
            let dedup_key = (sample.selector.clone(), snippet.clone());
            if !seen.insert(dedup_key) {
                continue;
            }
            result.findings.push(Finding {
                check: ORGANIC_CLIP_PATH_ID.into(),
                severity: Severity::Warning,
                message: format!(
                    "A clip-path path with {curves} curve segments approximates an organic contour."
                ),
                selector: sample.selector.clone(),
                target_identity: target_id,
                file: None,
                line: sample.line.unwrap_or(0),
                snippet: Some(snippet),
                values: json!({
                    "kind": "path",
                    "curveSegments": curves,
                }),
                advisory: false,
            });
        }
    }

    if !result.findings.is_empty() {
        result.status = Status::Fail;
        result.severity = Severity::Warning;
    }

    result
}

// ---------------------------------------------------------------------------
// 17. buried-raster
// ---------------------------------------------------------------------------

#[allow(
    clippy::too_many_lines,
    reason = "Evaluates both gradient-wash and near-zero-opacity buried raster forms"
)]
pub(crate) fn evaluate_buried_raster(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        BURIED_RASTER_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "buried_raster_wash_min_alpha": settings.buried_raster_wash_min_alpha,
            "buried_raster_max_opacity": settings.buried_raster_max_opacity,
        }),
    );

    let Some(samples) = extract_paint_slice(
        snapshot,
        &["server", "browser", "html", "native"],
        None,
        "Standalone SVG files contain vector art rather than buried raster layers.",
        "Raster layer observations are unavailable.",
        |paint| paint.raster_layers.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let is_browser = snapshot.surface == "browser";
    let is_server = snapshot.surface == "server";

    for (idx, sample) in samples.iter().enumerate() {
        let target_id = sample
            .target_identity
            .clone()
            .or_else(|| sample.selector.clone())
            .unwrap_or_else(|| format!("raster-{idx}"));

        match sample.form {
            RasterBuriedForm::Wash => {
                if sample.blend_mode_waived || sample.pre_url_gradient_stop_alphas.is_empty() {
                    continue;
                }
                let opaque_wash = sample.pre_url_gradient_stop_alphas.iter().all(|&alpha| {
                    !alpha.is_finite() || alpha >= settings.buried_raster_wash_min_alpha
                });
                if !opaque_wash {
                    continue;
                }
                let snippet = sample
                    .snippet
                    .clone()
                    .unwrap_or_else(|| "raster under a near-opaque gradient wash".into());
                result.findings.push(Finding {
                    check: BURIED_RASTER_ID.into(),
                    severity: Severity::Warning,
                    message: "A raster image sits behind a near-opaque gradient wash.".into(),
                    selector: sample.selector.clone(),
                    target_identity: target_id,
                    file: None,
                    line: sample.line.unwrap_or(0),
                    snippet: Some(snippet),
                    values: json!({ "form": "wash" }),
                    advisory: false,
                });
            }
            RasterBuriedForm::Opacity => {
                if is_server {
                    continue;
                }
                let Some(opacity) = sample.element_opacity else {
                    continue;
                };
                if !opacity.is_finite()
                    || opacity < 0.0
                    || opacity >= settings.buried_raster_max_opacity
                {
                    continue;
                }
                if !(sample.is_img || sample.has_raster_bg_url) || sample.is_svg_source {
                    continue;
                }
                if is_browser && sample.is_state_layer {
                    continue;
                }
                let target_kind = if sample.is_img {
                    "<img>"
                } else {
                    "raster background"
                };
                let label_suffix = sample
                    .label
                    .as_deref()
                    .filter(|text| !text.is_empty())
                    .map_or_default(|text| format!(" \"{text}\""));
                let snippet = sample.snippet.clone().unwrap_or_else(|| {
                    format!(
                        "{target_kind} at opacity {}{label_suffix}",
                        format_number(opacity)
                    )
                });
                result.findings.push(Finding {
                    check: BURIED_RASTER_ID.into(),
                    severity: Severity::Warning,
                    message: format!(
                        "A raster image sits at opacity {} and never reaches the screen.",
                        format_number(opacity)
                    ),
                    selector: sample.selector.clone(),
                    target_identity: target_id,
                    file: None,
                    line: sample.line.unwrap_or(0),
                    snippet: Some(snippet),
                    values: json!({
                        "form": "opacity",
                        "opacity": opacity,
                        "target": target_kind,
                    }),
                    advisory: false,
                });
            }
        }
    }

    if !result.findings.is_empty() {
        result.status = Status::Fail;
        result.severity = Severity::Warning;
    }

    result
}
