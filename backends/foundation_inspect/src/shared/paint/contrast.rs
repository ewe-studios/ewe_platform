//! Evaluate palette, text color, and contrast rules.
//!
//! Covers `gray-on-color`, `low-contrast`, `ai-color-palette`, `cream-palette`,
//! and `gradient-text`.
//!
//! Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
//! <https://github.com/pbakaus/impeccable>

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{
    channel_spread, color_to_hex, composite_color_over, contrast_ratio, extract_paint_opt,
    extract_paint_slice, family_names_heavy_face, finalize_warning_or_advisory, format_number,
    hue_degrees, lightness_saturation, parse_css_color, ratio_label, relative_luminance,
    rgb_to_oklch_lc, RgbaColor,
};
use crate::shared::{CheckResult, Finding, RuleSettings, Severity, Snapshot, Status};

pub(crate) const GRAY_ON_COLOR_ID: &str = "gray-on-color";
pub(crate) const LOW_CONTRAST_ID: &str = "low-contrast";
pub(crate) const AI_COLOR_PALETTE_ID: &str = "ai-color-palette";
pub(crate) const CREAM_PALETTE_ID: &str = "cream-palette";
pub(crate) const GRADIENT_TEXT_ID: &str = "gradient-text";

const TAILWIND_GRAY_FAMILIES: &[&str] = &["gray", "slate", "zinc", "neutral", "stone"];
const TAILWIND_COLOR_HUES: &[&str] = &[
    "red", "orange", "amber", "yellow", "lime", "green", "emerald", "teal", "cyan", "sky", "blue",
    "indigo", "violet", "purple", "fuchsia", "pink", "rose",
];
const TAILWIND_CREAM_TOKENS: &[(&str, &str)] = &[
    ("bg-amber-50", "#fffbeb"),
    ("bg-amber-100", "#fef3c7"),
    ("bg-orange-50", "#fff7ed"),
    ("bg-orange-100", "#ffedd5"),
    ("bg-yellow-50", "#fefce8"),
    ("bg-stone-50", "#fafaf9"),
    ("bg-stone-100", "#f5f5f4"),
    ("bg-stone-200", "#e7e5e4"),
];
const PURPLE_ACCENT_HEXES: &[&str] = &[
    "7c3aed", "8b5cf6", "a855f7", "9333ea", "7e22ce", "6d28d9", "6366f1", "764ba2", "667eea",
];
const PURPLE_COLOR_DECL_HEXES: &[&str] =
    &["7c3aed", "8b5cf6", "a855f7", "9333ea", "7e22ce", "6d28d9"];
const PURPLE_GRADIENT_HEXES: &[&str] = &["7c3aed", "8b5cf6", "a855f7", "764ba2", "667eea"];

const fn default_weight() -> f64 {
    400.0
}

const fn default_opacity() -> f64 {
    1.0
}

const fn default_true() -> bool {
    true
}

// ---------------------------------------------------------------------------
// Data models for Feature 01
// ---------------------------------------------------------------------------

/// One text-bearing element's color and contrast inputs.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Serialized observation contract carries independent DOM and contrast flags"
)]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct TextContrastSample {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional stable target identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_identity: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Declared or computed ink color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_color: Option<RgbaColor>,
    /// Optional adapter-resolved visible ink color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visible_text: Option<RgbaColor>,
    /// Resolved opaque background color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_bg: Option<RgbaColor>,
    /// Gradient stops scored when `effective_bg` is absent.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effective_bg_stops: Vec<RgbaColor>,
    /// Optional class attribute string for Tailwind utility checks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class_list: Option<String>,
    /// Font size in CSS pixels (px).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_size_px: Option<f64>,
    /// Numeric font weight (`100..=1000`).
    #[serde(default = "default_weight")]
    pub font_weight: f64,
    /// Optional computed `font-family` string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_family: Option<String>,
    /// Whether the first font family names a heavy or bold face.
    pub heavy_face_name: bool,
    /// Optional background source label printed in low-contrast snippets.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bg_source: Option<String>,
    /// Whether `background-clip: text` paints gradient glyphs over a solid ground.
    pub clips_gradient_to_text: bool,
    /// Gradient stops for gradient-clipped text best-stop scoring.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gradient_text_stops: Vec<RgbaColor>,
    /// Whether the background image contains a `url()` layer.
    pub has_url_layer: bool,
    /// Whether the text is decorative (demotes low-contrast to advisory).
    pub decorative: bool,
    /// Explicit reason when the adapter could not resolve a backdrop.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unresolved_backdrop_reason: Option<String>,
}

impl Default for TextContrastSample {
    fn default() -> Self {
        Self {
            selector: None,
            target_identity: None,
            line: None,
            text_color: None,
            visible_text: None,
            effective_bg: None,
            effective_bg_stops: Vec::new(),
            class_list: None,
            font_size_px: None,
            font_weight: 400.0,
            font_family: None,
            heavy_face_name: false,
            bg_source: None,
            clips_gradient_to_text: false,
            gradient_text_stops: Vec::new(),
            has_url_layer: false,
            decorative: false,
            unresolved_backdrop_reason: None,
        }
    }
}

/// One element observation for `ai-color-palette`.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Serialized observation contract carries independent DOM and paint flags"
)]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct AiPaletteElement {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional stable target identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_identity: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Lowercase element tag name.
    pub tag_name: String,
    /// Font size in CSS px.
    pub font_size_px: f64,
    /// Element own opacity (`0.0..=1.0`).
    #[serde(default = "default_opacity")]
    pub opacity: f64,
    /// Optional border-box width in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width_px: Option<f64>,
    /// Optional border-box height in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height_px: Option<f64>,
    /// Widest ancestor-inclusive `filter` blur radius in CSS px.
    pub max_filter_blur_px: f64,
    /// Whether the element is painted at capture.
    #[serde(default = "default_true")]
    pub painted_at_capture: bool,
    /// Whether the element sits inside an ignored subtree.
    pub ignored: bool,
    /// Whether the element is in the SVG namespace.
    pub is_svg: bool,
    /// Whether the element is a syntax-highlighted code token.
    pub is_code_token: bool,
    /// Trimmed direct text length in UTF-16 code units.
    pub direct_text_utf16_len: u32,
    /// Computed text color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_color: Option<RgbaColor>,
    /// Resolved parent background color for dark-ground neon text checks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_bg: Option<RgbaColor>,
    /// Parsed background gradient stops.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gradient_stops: Vec<RgbaColor>,
    /// Whether sampled border-box pixels are uniform or fade onto the element's own fill.
    pub gradient_uniform_at_rest: bool,
    /// Whether a direct media child covers the gradient box.
    pub covered_by_media: bool,
    /// Optional class attribute string for Tailwind checks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class_list: Option<String>,
}

impl Default for AiPaletteElement {
    fn default() -> Self {
        Self {
            selector: None,
            target_identity: None,
            line: None,
            tag_name: String::new(),
            font_size_px: 0.0,
            opacity: 1.0,
            width_px: None,
            height_px: None,
            max_filter_blur_px: 0.0,
            painted_at_capture: true,
            ignored: false,
            is_svg: false,
            is_code_token: false,
            direct_text_utf16_len: 0,
            text_color: None,
            parent_bg: None,
            gradient_stops: Vec::new(),
            gradient_uniform_at_rest: false,
            covered_by_media: false,
            class_list: None,
        }
    }
}

/// Page-level inputs for `ai-color-palette`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct AiPaletteObservation {
    /// Colors declared in the project design system tokens.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub design_system_colors: Vec<RgbaColor>,
    /// Painted and candidate elements on the page.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub elements: Vec<AiPaletteElement>,
    /// Optional stylesheet text for the file-form accent hex check.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style_text: Option<String>,
}

/// Root page background inputs for `cream-palette`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct RootCreamSample {
    /// Computed or declared `<body>` background color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_bg: Option<RgbaColor>,
    /// Computed or declared `<html>` background color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html_bg: Option<RgbaColor>,
    /// Browser dominant covering ground color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub covering_ground: Option<RgbaColor>,
    /// Whether a cream band still shows over a non-cream browser ground.
    pub cream_band_visible: bool,
    /// `<body>` class attribute string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_class: Option<String>,
    /// `<html>` class attribute string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html_class: Option<String>,
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
}

/// One candidate declaration for `gradient-text`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct GradientTextDecl {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional stable target identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_identity: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Computed or declared `background-clip` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_clip: Option<String>,
    /// Computed or declared `background-image` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_image: Option<String>,
    /// Optional pre-parsed gradient stop colors.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gradient_stops: Vec<RgbaColor>,
    /// Optional class attribute string for Tailwind utility checks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class_list: Option<String>,
}

// ---------------------------------------------------------------------------
// 1. gray-on-color
// ---------------------------------------------------------------------------

fn is_gray_ink(color: RgbaColor, settings: &RuleSettings) -> bool {
    let (lightness, saturation) = lightness_saturation(color);
    saturation < settings.gray_ink_max_saturation
        && lightness > settings.gray_ink_min_lightness
        && lightness < settings.gray_ink_max_lightness
}

fn background_reads_as_colour(bg: RgbaColor, settings: &RuleSettings) -> bool {
    let lum = relative_luminance(bg);
    let scale = if lum >= settings.gray_bg_dark_luminance {
        1.0
    } else {
        (settings.gray_bg_dark_luminance / lum.max(1e-4)).sqrt()
    };
    if channel_spread(bg) < settings.gray_bg_min_spread * scale {
        return false;
    }
    let (lightness, chroma) = rgb_to_oklch_lc(bg);
    lightness < settings.gray_bg_pale_lightness || chroma >= settings.gray_bg_pale_chroma
}

fn is_state_variant_prefix(prefix: &str) -> bool {
    if !prefix.ends_with(':') {
        return false;
    }
    prefix.trim_end_matches(':').split(':').any(|variant| {
        let stripped = variant.trim_start_matches('!');
        matches!(
            stripped,
            "hover"
                | "focus"
                | "focus-visible"
                | "focus-within"
                | "active"
                | "visited"
                | "disabled"
                | "checked"
                | "open"
                | "enabled"
                | "invalid"
                | "placeholder"
        ) || stripped.starts_with("group-")
            || stripped.starts_with("peer-")
            || stripped.starts_with("aria-")
            || stripped.starts_with("data-")
    })
}

fn split_variant_token(token: &str) -> (&str, &str) {
    match token.rfind(':') {
        Some(idx) => (&token[..=idx], &token[idx + 1..]),
        None => ("", token),
    }
}

fn find_resting_gray_text_class(class_list: &str, near_black_shade: u32) -> Option<&str> {
    for token in class_list.split_ascii_whitespace() {
        let (prefix, base) = split_variant_token(token);
        if is_state_variant_prefix(prefix) {
            continue;
        }
        let base = base.trim_start_matches('!');
        let Some(rest) = base.strip_prefix("text-") else {
            continue;
        };
        let Some((family, shade_str)) = rest.rsplit_once('-') else {
            continue;
        };
        if !TAILWIND_GRAY_FAMILIES.contains(&family) {
            continue;
        }
        let Ok(shade) = shade_str.parse::<u32>() else {
            continue;
        };
        if shade < near_black_shade {
            return Some(base);
        }
    }
    None
}

fn find_resting_color_bg_class(class_list: &str) -> Option<&str> {
    for token in class_list.split_ascii_whitespace() {
        let (prefix, base) = split_variant_token(token);
        if is_state_variant_prefix(prefix) {
            continue;
        }
        let base = base.trim_start_matches('!');
        if base.contains('/') {
            continue;
        }
        let Some(rest) = base.strip_prefix("bg-") else {
            continue;
        };
        let Some((hue, shade_str)) = rest.rsplit_once('-') else {
            continue;
        };
        if !TAILWIND_COLOR_HUES.contains(&hue) {
            continue;
        }
        if shade_str == "50" || shade_str == "100" || shade_str.parse::<u32>().is_err() {
            continue;
        }
        return Some(base);
    }
    None
}

#[allow(
    clippy::too_many_lines,
    reason = "Evaluates both class-based and computed-color gray-on-color forms"
)]
pub(crate) fn evaluate_gray_on_color(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        GRAY_ON_COLOR_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "gray_ink_max_saturation": settings.gray_ink_max_saturation,
            "gray_ink_min_lightness": settings.gray_ink_min_lightness,
            "gray_ink_max_lightness": settings.gray_ink_max_lightness,
            "gray_bg_min_spread": settings.gray_bg_min_spread,
            "gray_bg_pale_lightness": settings.gray_bg_pale_lightness,
            "gray_bg_pale_chroma": settings.gray_bg_pale_chroma,
        }),
    );

    let Some(samples) = extract_paint_slice(
        snapshot,
        &["server", "browser", "html", "svg", "native"],
        None,
        "Surface does not support gray-on-color evaluation.",
        "Text color samples are unavailable.",
        |paint| paint.text_samples.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let mut unresolved_reason: Option<String> = None;

    for (idx, sample) in samples.iter().enumerate() {
        let target_id = sample
            .target_identity
            .clone()
            .or_else(|| sample.selector.clone())
            .unwrap_or_else(|| format!("text-sample-{idx}"));

        // Class form applies to HTML, server, and browser surfaces (not SVG).
        if snapshot.surface != "svg" {
            if let Some(class_list) = sample.class_list.as_deref() {
                if let (Some(gray_cls), Some(bg_cls)) = (
                    find_resting_gray_text_class(class_list, settings.gray_class_near_black_shade),
                    find_resting_color_bg_class(class_list),
                ) {
                    let snippet = format!("{gray_cls} on {bg_cls}");
                    result.findings.push(Finding {
                        check: GRAY_ON_COLOR_ID.into(),
                        severity: Severity::Warning,
                        message: "Gray text sits on a colored background and reads washed out."
                            .into(),
                        selector: sample.selector.clone(),
                        target_identity: target_id.clone(),
                        file: None,
                        line: sample.line.unwrap_or(0),
                        snippet: Some(snippet),
                        values: json!({
                            "inkClass": gray_cls,
                            "bgClass": bg_cls,
                        }),
                        advisory: false,
                    });
                    continue;
                }
            }
        }

        let Some(raw_ink) = sample.text_color else {
            continue;
        };

        let bgs: Vec<RgbaColor> = match sample.effective_bg {
            Some(bg) => vec![bg],
            None => sample.effective_bg_stops.clone(),
        };

        if bgs.is_empty() {
            if unresolved_reason.is_none() {
                unresolved_reason = Some(sample.unresolved_backdrop_reason.clone().unwrap_or_else(
                    || "No opaque or gradient backdrop resolved behind text.".into(),
                ));
            }
            continue;
        }

        let ink = sample.visible_text.unwrap_or(raw_ink);
        if is_gray_ink(ink, settings)
            && bgs
                .iter()
                .all(|&bg| background_reads_as_colour(bg, settings))
        {
            let ink_hex = color_to_hex(ink);
            let bg_label = match sample.effective_bg {
                Some(bg) => color_to_hex(bg),
                None => format!(
                    "gradient({})",
                    bgs.iter()
                        .map(|&bg| color_to_hex(bg))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            };
            result.findings.push(Finding {
                check: GRAY_ON_COLOR_ID.into(),
                severity: Severity::Warning,
                message: "Gray text sits on a colored background and reads washed out.".into(),
                selector: sample.selector.clone(),
                target_identity: target_id,
                file: None,
                line: sample.line.unwrap_or(0),
                snippet: Some(format!("text {ink_hex} on bg {bg_label}")),
                values: json!({
                    "ink": ink_hex,
                    "bg": bg_label,
                }),
                advisory: false,
            });
        }
    }

    if result.findings.is_empty() {
        if let Some(reason) = unresolved_reason {
            result.status = Status::Unknown;
            result.notes.push(reason);
        }
    } else {
        result.status = Status::Fail;
        result.severity = Severity::Warning;
    }

    result
}

// ---------------------------------------------------------------------------
// 2. low-contrast
// ---------------------------------------------------------------------------

fn contrast_threshold(sample: &TextContrastSample, settings: &RuleSettings) -> f64 {
    let font_size = sample.font_size_px.unwrap_or(0.0);
    let heavy = sample.heavy_face_name
        || sample
            .font_family
            .as_deref()
            .is_some_and(family_names_heavy_face);
    let effective_weight = if sample.font_weight < 700.0 && heavy {
        700.0
    } else {
        sample.font_weight
    };
    let is_large = font_size >= settings.wcag_large_text_px
        || (font_size >= settings.wcag_large_bold_text_px && effective_weight >= 700.0);
    if is_large {
        settings.wcag_large_contrast
    } else {
        settings.wcag_normal_contrast
    }
}

fn is_near_bar(ratio: f64, threshold: f64, settings: &RuleSettings) -> bool {
    if !ratio.is_finite() || ratio >= threshold {
        return false;
    }
    let floor = if (threshold - settings.wcag_normal_contrast).abs() < 1e-6 {
        settings.low_contrast_near_bar_normal
    } else if (threshold - settings.wcag_large_contrast).abs() < 1e-6 {
        settings.low_contrast_near_bar_large
    } else {
        return false;
    };
    let printed = ratio_label(ratio, threshold);
    printed.parse::<f64>().is_ok_and(|value| value >= floor)
}

#[allow(
    clippy::too_many_lines,
    reason = "Evaluates both standard and gradient-clipped text contrast paths"
)]
pub(crate) fn evaluate_low_contrast(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        LOW_CONTRAST_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "wcag_normal_contrast": settings.wcag_normal_contrast,
            "wcag_large_contrast": settings.wcag_large_contrast,
            "wcag_large_text_px": settings.wcag_large_text_px,
            "wcag_large_bold_text_px": settings.wcag_large_bold_text_px,
            "near_bar_normal": settings.low_contrast_near_bar_normal,
            "near_bar_large": settings.low_contrast_near_bar_large,
        }),
    );

    let Some(samples) = extract_paint_slice(
        snapshot,
        &["server", "browser", "html", "native"],
        None,
        "Standalone SVG glyphs lack the required HTML or CSS WCAG text-contrast model.",
        "Text contrast samples are unavailable.",
        |paint| paint.text_samples.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let is_browser = snapshot.surface == "browser";
    let mut unresolved_reason: Option<String> = None;

    for (idx, sample) in samples.iter().enumerate() {
        let target_id = sample
            .target_identity
            .clone()
            .or_else(|| sample.selector.clone())
            .unwrap_or_else(|| format!("contrast-sample-{idx}"));
        let threshold = contrast_threshold(sample, settings);

        if sample.clips_gradient_to_text {
            let Some(ground) = sample.effective_bg else {
                if unresolved_reason.is_none() {
                    unresolved_reason = Some(
                        sample
                            .unresolved_backdrop_reason
                            .clone()
                            .unwrap_or_else(|| {
                                "No opaque or gradient backdrop resolved behind text.".into()
                            }),
                    );
                }
                continue;
            };
            if ground.alpha_or_one() < 0.999
                || sample.has_url_layer
                || sample.gradient_text_stops.is_empty()
                || sample
                    .gradient_text_stops
                    .iter()
                    .any(|stop| stop.alpha_or_one() < 0.999)
            {
                continue;
            }
            let mut best: Option<(RgbaColor, f64)> = None;
            for &stop in &sample.gradient_text_stops {
                let ratio = contrast_ratio(stop, ground);
                if best.is_none_or(|(_, best_ratio)| ratio > best_ratio) {
                    best = Some((stop, ratio));
                }
            }
            if let Some((best_stop, ratio)) = best {
                if ratio < threshold {
                    let label = ratio_label(ratio, threshold);
                    let advisory = is_near_bar(ratio, threshold, settings) || sample.decorative;
                    let best_hex = color_to_hex(best_stop);
                    let ground_hex = color_to_hex(ground);
                    result.findings.push(Finding {
                        check: LOW_CONTRAST_ID.into(),
                        severity: if advisory {
                            Severity::Advisory
                        } else {
                            Severity::Warning
                        },
                        message: "Text contrast is under the WCAG AA bar.".into(),
                        selector: sample.selector.clone(),
                        target_identity: target_id,
                        file: None,
                        line: sample.line.unwrap_or(0),
                        snippet: Some(format!(
                            "{label}:1 (need {}:1) — gradient text, best stop {best_hex} on {ground_hex}",
                            format_number(threshold)
                        )),
                        values: json!({
                            "ratio": label.parse::<f64>().unwrap_or(ratio),
                            "threshold": threshold,
                            "ink": best_hex,
                            "background": ground_hex,
                        }),
                        advisory,
                    });
                }
            }
            continue;
        }

        let Some(raw_ink) = sample.text_color else {
            continue;
        };

        let bgs: Vec<RgbaColor> = match sample.effective_bg {
            Some(bg) => vec![bg],
            None => sample.effective_bg_stops.clone(),
        };

        if bgs.is_empty() {
            if unresolved_reason.is_none() {
                unresolved_reason = Some(sample.unresolved_backdrop_reason.clone().unwrap_or_else(
                    || "No opaque or gradient backdrop resolved behind text.".into(),
                ));
            }
            continue;
        }

        let inks: Vec<RgbaColor> = bgs
            .iter()
            .map(|&bg| match sample.visible_text {
                Some(vis) if vis.alpha_or_one() < 1.0 => composite_color_over(vis, bg),
                Some(vis) => vis,
                None => raw_ink,
            })
            .collect();

        let mut worst_idx = 0usize;
        let mut worst_ratio = contrast_ratio(inks[0], bgs[0]);
        for pos in 1..bgs.len() {
            let ratio = contrast_ratio(inks[pos], bgs[pos]);
            if ratio < worst_ratio {
                worst_ratio = ratio;
                worst_idx = pos;
            }
        }

        if worst_ratio < threshold {
            let is_alpha_fallback_fp =
                !is_browser && sample.effective_bg.is_none() && raw_ink.alpha_or_one() < 1.0;
            if is_alpha_fallback_fp {
                continue;
            }
            let label = ratio_label(worst_ratio, threshold);
            let advisory = is_near_bar(worst_ratio, threshold, settings) || sample.decorative;
            let ink_hex = color_to_hex(inks[worst_idx]);
            let bg_hex = color_to_hex(bgs[worst_idx]);
            let source_suffix = sample
                .bg_source
                .as_deref()
                .map_or_default(|src| format!(" ({src})"));
            result.findings.push(Finding {
                check: LOW_CONTRAST_ID.into(),
                severity: if advisory {
                    Severity::Advisory
                } else {
                    Severity::Warning
                },
                message: "Text contrast is under the WCAG AA bar.".into(),
                selector: sample.selector.clone(),
                target_identity: target_id,
                file: None,
                line: sample.line.unwrap_or(0),
                snippet: Some(format!(
                    "{label}:1 (need {}:1) — text {ink_hex} on {bg_hex}{source_suffix}",
                    format_number(threshold)
                )),
                values: json!({
                    "ratio": label.parse::<f64>().unwrap_or(worst_ratio),
                    "threshold": threshold,
                    "ink": ink_hex,
                    "background": bg_hex,
                }),
                advisory,
            });
        }
    }

    if result.findings.is_empty() {
        if let Some(reason) = unresolved_reason {
            result.status = Status::Unknown;
            result.notes.push(reason);
        }
    } else {
        finalize_warning_or_advisory(&mut result);
    }

    result
}

// ---------------------------------------------------------------------------
// 3. ai-color-palette
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TellHue {
    Purple,
    Cyan,
}

impl TellHue {
    fn of(color: RgbaColor, settings: &RuleSettings) -> Option<Self> {
        let hue = hue_degrees(color);
        if (settings.ai_palette_purple_hue_min..=settings.ai_palette_purple_hue_max).contains(&hue)
        {
            Some(Self::Purple)
        } else if (settings.ai_palette_cyan_hue_min..=settings.ai_palette_cyan_hue_max)
            .contains(&hue)
            && lightness_saturation(color).1 >= settings.ai_palette_cyan_min_saturation
        {
            Some(Self::Cyan)
        } else {
            None
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Purple => "Purple/violet",
            Self::Cyan => "Cyan",
        }
    }
}

fn is_declared_purple(color: RgbaColor, settings: &RuleSettings) -> bool {
    if channel_spread(color) < settings.ai_palette_declared_purple_min_spread {
        return false;
    }
    let hue = hue_degrees(color);
    (settings.ai_palette_declared_purple_hue_min..=settings.ai_palette_declared_purple_hue_max)
        .contains(&hue)
}

fn is_declared_design_color(design_colors: &[RgbaColor], color: RgbaColor, tolerance: f64) -> bool {
    design_colors.iter().any(|declared| {
        (declared.r - color.r).abs() <= tolerance
            && (declared.g - color.g).abs() <= tolerance
            && (declared.b - color.b).abs() <= tolerance
    })
}

fn is_heading_123(tag: &str) -> bool {
    matches!(tag.to_ascii_lowercase().as_str(), "h1" | "h2" | "h3")
}

fn gradient_stops_all_one_color(stops: &[RgbaColor]) -> bool {
    if stops.len() < 2 {
        return true;
    }
    let first = stops[0];
    let same_rgb = stops.iter().all(|stop| {
        (stop.r - first.r).abs() < 0.5
            && (stop.g - first.g).abs() < 0.5
            && (stop.b - first.b).abs() < 0.5
    });
    if !same_rgb {
        return false;
    }
    stops.iter().all(|stop| stop.alpha_or_one() >= 0.75)
}

fn find_tailwind_purple_text(class_list: &str) -> Option<&str> {
    for token in class_list.split_ascii_whitespace() {
        let base = split_variant_token(token).1.trim_start_matches('!');
        let Some(rest) = base.strip_prefix("text-") else {
            continue;
        };
        let Some((hue, shade)) = rest.rsplit_once('-') else {
            continue;
        };
        if matches!(hue, "purple" | "violet" | "indigo") && shade.parse::<u32>().is_ok() {
            return Some(base);
        }
    }
    None
}

fn has_tailwind_text_xl(class_list: &str) -> bool {
    class_list.split_ascii_whitespace().any(|token| {
        let base = split_variant_token(token).1.trim_start_matches('!');
        matches!(
            base,
            "text-2xl"
                | "text-3xl"
                | "text-4xl"
                | "text-5xl"
                | "text-6xl"
                | "text-7xl"
                | "text-8xl"
                | "text-9xl"
        )
    })
}

fn has_tailwind_purple_gradient(class_list: &str) -> bool {
    let mut has_from = false;
    let mut has_to = false;
    for token in class_list.split_ascii_whitespace() {
        let base = split_variant_token(token).1.trim_start_matches('!');
        if let Some(rest) = base.strip_prefix("from-") {
            if let Some((hue, shade)) = rest.rsplit_once('-') {
                if matches!(hue, "purple" | "violet" | "indigo") && shade.parse::<u32>().is_ok() {
                    has_from = true;
                }
            }
        }
        if let Some(rest) = base.strip_prefix("to-") {
            if let Some((hue, shade)) = rest.rsplit_once('-') {
                if matches!(
                    hue,
                    "purple" | "violet" | "indigo" | "blue" | "cyan" | "pink" | "fuchsia"
                ) && shade.parse::<u32>().is_ok()
                {
                    has_to = true;
                }
            }
        }
    }
    has_from && has_to
}

fn style_text_has_purple_accent(style_text: &str) -> bool {
    let lower = style_text.to_ascii_lowercase();
    let has_any_hex = PURPLE_ACCENT_HEXES
        .iter()
        .any(|hex| lower.contains(&format!("#{hex}")));
    if !has_any_hex {
        return false;
    }
    let has_color_decl = lower.split(';').any(|segment| {
        let trimmed = segment.trim();
        let Some(rest) = trimmed.strip_prefix("color") else {
            return false;
        };
        let rest = rest.trim_start();
        let Some(value) = rest.strip_prefix(':') else {
            return false;
        };
        PURPLE_COLOR_DECL_HEXES
            .iter()
            .any(|hex| value.contains(&format!("#{hex}")))
    });
    if has_color_decl {
        return true;
    }
    if let Some(pos) = lower.find("gradient") {
        let tail = &lower[pos..];
        if PURPLE_GRADIENT_HEXES
            .iter()
            .any(|hex| tail.contains(&format!("#{hex}")))
        {
            return true;
        }
    }
    false
}

#[allow(
    clippy::too_many_lines,
    reason = "Evaluates all four AI palette forms and page-level two-hue neon ink holding"
)]
pub(crate) fn evaluate_ai_color_palette(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        AI_COLOR_PALETTE_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "design_color_tolerance": settings.ai_palette_design_color_tolerance,
            "purple_hues": [settings.ai_palette_purple_hue_min, settings.ai_palette_purple_hue_max],
            "cyan_hues": [settings.ai_palette_cyan_hue_min, settings.ai_palette_cyan_hue_max],
        }),
    );

    let Some(obs) = extract_paint_opt(
        snapshot,
        &["server", "browser", "html", "svg", "native"],
        None,
        "Surface does not support ai-color-palette evaluation.",
        "AI color palette observations are unavailable.",
        |paint| paint.ai_palette.as_ref(),
        &mut result,
    ) else {
        return result;
    };

    let design_purple_waived = obs
        .design_system_colors
        .iter()
        .any(|&color| is_declared_purple(color, settings));

    let mut has_purple_tell = false;
    let mut has_cyan_tell = false;
    let mut held_neon: Vec<Finding> = Vec::new();

    for (idx, element) in obs.elements.iter().enumerate() {
        if !element.painted_at_capture || element.ignored {
            continue;
        }
        let target_id = element
            .target_identity
            .clone()
            .or_else(|| element.selector.clone())
            .unwrap_or_else(|| format!("palette-el-{idx}"));

        // 1. Purple text form.
        if !design_purple_waived {
            if let Some(tc) = element.text_color {
                if !is_declared_design_color(
                    &obs.design_system_colors,
                    tc,
                    settings.ai_palette_design_color_tolerance,
                ) && channel_spread(tc) >= settings.ai_palette_min_chroma
                {
                    let hue = hue_degrees(tc);
                    let large_and_saturated = element.font_size_px
                        >= settings.ai_palette_large_text_min_px
                        && lightness_saturation(tc).1 >= settings.ai_palette_large_text_min_sat;
                    if (settings.ai_palette_purple_hue_min..=settings.ai_palette_purple_hue_max)
                        .contains(&hue)
                        && (is_heading_123(&element.tag_name) || large_and_saturated)
                    {
                        has_purple_tell = true;
                        let hex = color_to_hex(tc);
                        result.findings.push(Finding {
                            check: AI_COLOR_PALETTE_ID.into(),
                            severity: Severity::Warning,
                            message: "Purple or violet text reads as an AI palette tell.".into(),
                            selector: element.selector.clone(),
                            target_identity: target_id.clone(),
                            file: None,
                            line: element.line.unwrap_or(0),
                            snippet: Some(format!("Purple/violet text ({hex}) on heading")),
                            values: json!({
                                "hueBand": "purple",
                                "hueDeg": hue.round(),
                                "color": hex,
                            }),
                            advisory: false,
                        });
                    }
                }
            }
        }

        // 2. Gradient form.
        let size_ok = match (element.width_px, element.height_px) {
            (Some(w), Some(h)) => {
                w >= settings.ai_palette_gradient_min_side_px
                    && h >= settings.ai_palette_gradient_min_side_px
                    && w * h >= settings.ai_palette_gradient_min_area_px2
            }
            _ => true,
        };
        if element.gradient_stops.len() >= 2
            && !gradient_stops_all_one_color(&element.gradient_stops)
            && !element.covered_by_media
            && !element.gradient_uniform_at_rest
            && size_ok
            && element.max_filter_blur_px < settings.ai_palette_gradient_max_blur_px
        {
            let opacity = element.opacity.clamp(0.0, 1.0);
            let mut painted_count = 0usize;
            let mut in_band_count = 0usize;
            let mut first_band: Option<TellHue> = None;
            let mut first_hue: f64 = 0.0;
            let mut out_of_band_all_bridge = true;

            for &stop in &element.gradient_stops {
                if is_declared_design_color(
                    &obs.design_system_colors,
                    stop,
                    settings.ai_palette_design_color_tolerance,
                ) {
                    continue;
                }
                if stop.alpha_or_one() * opacity < settings.ai_palette_min_stop_alpha {
                    continue;
                }
                if channel_spread(stop) < settings.ai_palette_min_chroma {
                    continue;
                }
                painted_count += 1;
                if let Some(band) = TellHue::of(stop, settings) {
                    in_band_count += 1;
                    if first_band.is_none() {
                        first_band = Some(band);
                        first_hue = hue_degrees(stop);
                    }
                } else {
                    let hue = hue_degrees(stop);
                    let is_bridge = hue >= settings.ai_palette_cyan_hue_max
                        && hue < settings.ai_palette_purple_hue_min;
                    if !is_bridge {
                        out_of_band_all_bridge = false;
                    }
                }
            }

            if let Some(band) = first_band {
                let qualifies = painted_count > 0
                    && in_band_count * 2 >= painted_count
                    && (band != TellHue::Cyan
                        || in_band_count * 2 > painted_count
                        || out_of_band_all_bridge);
                if qualifies && !(band == TellHue::Purple && design_purple_waived) {
                    match band {
                        TellHue::Purple => has_purple_tell = true,
                        TellHue::Cyan => has_cyan_tell = true,
                    }
                    result.findings.push(Finding {
                        check: AI_COLOR_PALETTE_ID.into(),
                        severity: Severity::Warning,
                        message: "A purple or cyan gradient reads as an AI palette tell.".into(),
                        selector: element.selector.clone(),
                        target_identity: target_id.clone(),
                        file: None,
                        line: element.line.unwrap_or(0),
                        snippet: Some(format!("{} gradient background", band.label())),
                        values: json!({
                            "hueBand": match band {
                                TellHue::Purple => "purple",
                                TellHue::Cyan => "cyan",
                            },
                            "hueDeg": first_hue.round(),
                        }),
                        advisory: false,
                    });
                }
            }
        }

        // 3. Dark-ground neon ink form (held until both purple and cyan tells appear).
        if !element.is_svg
            && !element.is_code_token
            && element.direct_text_utf16_len >= settings.ai_palette_neon_min_text_chars
        {
            if let (Some(tc), Some(parent_bg)) = (element.text_color, element.parent_bg) {
                let opacity = element.opacity.clamp(0.0, 1.0);
                if !is_declared_design_color(
                    &obs.design_system_colors,
                    tc,
                    settings.ai_palette_design_color_tolerance,
                ) && tc.alpha_or_one() * opacity >= settings.ai_palette_min_stop_alpha
                    && channel_spread(tc) >= settings.ai_palette_neon_min_chroma
                    && relative_luminance(parent_bg) < settings.dark_ground_max_luminance
                {
                    if let Some(band) = TellHue::of(tc, settings) {
                        if !(band == TellHue::Purple && design_purple_waived) {
                            match band {
                                TellHue::Purple => has_purple_tell = true,
                                TellHue::Cyan => has_cyan_tell = true,
                            }
                            held_neon.push(Finding {
                                check: AI_COLOR_PALETTE_ID.into(),
                                severity: Severity::Warning,
                                message:
                                    "Neon ink on a dark ground pairs with a second AI tell hue."
                                        .into(),
                                selector: element.selector.clone(),
                                target_identity: target_id.clone(),
                                file: None,
                                line: element.line.unwrap_or(0),
                                snippet: Some(format!(
                                    "{} neon text on dark background",
                                    band.label()
                                )),
                                values: json!({
                                    "hueBand": match band {
                                        TellHue::Purple => "purple",
                                        TellHue::Cyan => "cyan",
                                    },
                                    "color": color_to_hex(tc),
                                }),
                                advisory: false,
                            });
                        }
                    }
                }
            }
        }

        // 4. Tailwind class form.
        if !design_purple_waived {
            if let Some(class_list) = element.class_list.as_deref() {
                if let Some(tok) = find_tailwind_purple_text(class_list) {
                    if is_heading_123(&element.tag_name) || has_tailwind_text_xl(class_list) {
                        has_purple_tell = true;
                        result.findings.push(Finding {
                            check: AI_COLOR_PALETTE_ID.into(),
                            severity: Severity::Warning,
                            message: "Purple or violet text class reads as an AI palette tell."
                                .into(),
                            selector: element.selector.clone(),
                            target_identity: target_id.clone(),
                            file: None,
                            line: element.line.unwrap_or(0),
                            snippet: Some(format!("{tok} on heading")),
                            values: json!({ "hueBand": "purple", "class": tok }),
                            advisory: false,
                        });
                    }
                }
                if has_tailwind_purple_gradient(class_list) {
                    has_purple_tell = true;
                    result.findings.push(Finding {
                        check: AI_COLOR_PALETTE_ID.into(),
                        severity: Severity::Warning,
                        message: "Purple or violet Tailwind gradient reads as an AI palette tell."
                            .into(),
                        selector: element.selector.clone(),
                        target_identity: target_id,
                        file: None,
                        line: element.line.unwrap_or(0),
                        snippet: Some("Purple/violet gradient (Tailwind)".into()),
                        values: json!({ "hueBand": "purple" }),
                        advisory: false,
                    });
                }
            }
        }
    }

    // 5. File stylesheet form.
    if !design_purple_waived {
        if let Some(style_text) = obs.style_text.as_deref() {
            if style_text_has_purple_accent(style_text) {
                has_purple_tell = true;
                result.findings.push(Finding {
                    check: AI_COLOR_PALETTE_ID.into(),
                    severity: Severity::Warning,
                    message: "Stylesheet declares stock purple or violet accent colors.".into(),
                    selector: None,
                    target_identity: "stylesheet".into(),
                    file: None,
                    line: 0,
                    snippet: Some("Purple/violet accent colors detected".into()),
                    values: json!({ "hueBand": "purple" }),
                    advisory: false,
                });
            }
        }
    }

    // Release held dark-ground neon ink only when both purple and cyan tells appeared.
    if has_purple_tell && has_cyan_tell {
        result.findings.extend(held_neon);
    }

    if !result.findings.is_empty() {
        result.status = Status::Fail;
        result.severity = Severity::Warning;
    }

    result
}

// ---------------------------------------------------------------------------
// 4. cream-palette
// ---------------------------------------------------------------------------

fn is_cream_color(color: RgbaColor, settings: &RuleSettings) -> bool {
    let min_channel = color.r.min(color.g).min(color.b);
    if min_channel < settings.cream_min_channel {
        return false;
    }
    if !(color.r >= color.g && color.g >= color.b) {
        return false;
    }
    let warmth = color.r - color.b;
    warmth >= settings.cream_min_warmth && warmth <= settings.cream_max_warmth
}

fn is_near_cream_color(color: RgbaColor, settings: &RuleSettings) -> bool {
    let min_channel = color.r.min(color.g).min(color.b);
    min_channel >= settings.cream_min_channel
        && color.r >= color.g
        && color.g >= color.b
        && (color.r - color.b) >= settings.cream_near_min_warmth
}

fn cream_from_class_list(class_list: &str, settings: &RuleSettings) -> Option<String> {
    for token in class_list.split_ascii_whitespace() {
        if let Some(rest) = token.strip_prefix("bg-[") {
            if let Some(inner) = rest.strip_suffix(']') {
                let spaced = inner.replace('_', " ");
                if let Some(color) = parse_css_color(&spaced) {
                    if is_cream_color(color, settings) {
                        return Some(token.to_string());
                    }
                }
            }
        }
        for &(known, hex) in TAILWIND_CREAM_TOKENS {
            if token == known {
                if let Some(color) = parse_css_color(hex) {
                    if is_cream_color(color, settings) {
                        return Some(known.to_string());
                    }
                }
            }
        }
    }
    None
}

pub(crate) fn evaluate_cream_palette(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        CREAM_PALETTE_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "cream_min_channel": settings.cream_min_channel,
            "cream_min_warmth": settings.cream_min_warmth,
            "cream_max_warmth": settings.cream_max_warmth,
            "cream_near_min_warmth": settings.cream_near_min_warmth,
        }),
    );

    let Some(sample) = extract_paint_opt(
        snapshot,
        &["server", "browser", "html", "native"],
        None,
        "Standalone SVG lacks an HTML document body for cream-palette evaluation.",
        "Root page background sample is unavailable.",
        |paint| paint.root_cream.as_ref(),
        &mut result,
    ) else {
        return result;
    };

    let effective_bg = match sample.body_bg {
        Some(bg) if bg.alpha_or_one() > 0.0 => Some(bg),
        _ => sample.html_bg,
    };

    if let Some(bg) = effective_bg {
        if is_cream_color(bg, settings) {
            if snapshot.surface == "browser"
                && sample.covering_ground.is_some_and(|ground| {
                    !is_cream_color(ground, settings) && !is_near_cream_color(ground, settings)
                })
                && !sample.cream_band_visible
            {
                return result;
            }
            let warmth = bg.r - bg.b;
            result.status = Status::Fail;
            result.severity = Severity::Warning;
            result.findings.push(Finding {
                check: CREAM_PALETTE_ID.into(),
                severity: Severity::Warning,
                message: "The page background is a warm cream off-white.".into(),
                selector: sample.selector.clone().or_else(|| Some("body".into())),
                target_identity: "body".into(),
                file: None,
                line: sample.line.unwrap_or(0),
                snippet: Some(format!(
                    "cream/beige page background rgb({}, {}, {})",
                    format_number(bg.r),
                    format_number(bg.g),
                    format_number(bg.b)
                )),
                values: json!({
                    "r": bg.r,
                    "g": bg.g,
                    "b": bg.b,
                    "warmth": warmth,
                }),
                advisory: false,
            });
            return result;
        }
    }

    for class_list in [sample.body_class.as_deref(), sample.html_class.as_deref()]
        .into_iter()
        .flatten()
    {
        if let Some(token) = cream_from_class_list(class_list, settings) {
            result.status = Status::Fail;
            result.severity = Severity::Warning;
            result.findings.push(Finding {
                check: CREAM_PALETTE_ID.into(),
                severity: Severity::Warning,
                message: "The page background uses a warm cream utility class.".into(),
                selector: sample.selector.clone().or_else(|| Some("body".into())),
                target_identity: "body".into(),
                file: None,
                line: sample.line.unwrap_or(0),
                snippet: Some(format!("cream/beige page background (Tailwind {token})")),
                values: json!({ "class": token }),
                advisory: false,
            });
            break;
        }
    }

    result
}

// ---------------------------------------------------------------------------
// 5. gradient-text
// ---------------------------------------------------------------------------

fn background_clips_to_text(value: &str) -> bool {
    let mut layers = value.split(',').map(str::trim).peekable();
    layers.peek().is_some() && layers.all(|layer| layer.eq_ignore_ascii_case("text"))
}

fn extract_gradient_colors_from_css(bg_image: &str) -> Vec<RgbaColor> {
    let mut colors = Vec::new();
    let lower = bg_image.to_ascii_lowercase();
    let Some(grad_idx) = lower.find("gradient(") else {
        return colors;
    };
    let after_open = &bg_image[grad_idx + "gradient(".len()..];
    for part in super::split_top_level(after_open, |ch| ch == ',') {
        for token in super::split_top_level(part, char::is_whitespace) {
            if let Some(color) = parse_css_color(token) {
                colors.push(color);
                break;
            }
        }
    }
    colors
}

fn stops_are_single_color(stops: &[RgbaColor]) -> bool {
    if stops.len() < 2 {
        return false;
    }
    let first = stops[0];
    stops.iter().all(|stop| {
        (stop.r - first.r).abs() < 0.5
            && (stop.g - first.g).abs() < 0.5
            && (stop.b - first.b).abs() < 0.5
            && (stop.alpha_or_one() - first.alpha_or_one()).abs() < 0.01
    })
}

fn has_tailwind_gradient_text(class_list: &str) -> bool {
    let mut has_clip = false;
    let mut has_gradient = false;
    for token in class_list.split_ascii_whitespace() {
        let base = split_variant_token(token).1.trim_start_matches('!');
        if base == "bg-clip-text" {
            has_clip = true;
        }
        if base.starts_with("bg-gradient-to-") {
            has_gradient = true;
        }
    }
    has_clip && has_gradient
}

pub(crate) fn evaluate_gradient_text(snapshot: &Snapshot, _settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        GRADIENT_TEXT_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({}),
    );

    let Some(decls) = extract_paint_slice(
        snapshot,
        &["server", "browser", "html", "native"],
        None,
        "Standalone SVG glyphs lack CSS background-clip: text semantics.",
        "Gradient-text declarations are unavailable.",
        |paint| paint.gradient_texts.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    for (idx, decl) in decls.iter().enumerate() {
        let target_id = decl
            .target_identity
            .clone()
            .or_else(|| decl.selector.clone())
            .unwrap_or_else(|| format!("gradient-text-{idx}"));

        let clip_ok = decl
            .background_clip
            .as_deref()
            .is_some_and(background_clips_to_text);
        let bg_image = decl.background_image.as_deref().unwrap_or("");
        let has_gradient =
            bg_image.to_ascii_lowercase().contains("gradient") || decl.gradient_stops.len() >= 2;

        if clip_ok && has_gradient {
            let stops = if decl.gradient_stops.is_empty() {
                extract_gradient_colors_from_css(bg_image)
            } else {
                decl.gradient_stops.clone()
            };
            if !stops_are_single_color(&stops) {
                result.findings.push(Finding {
                    check: GRADIENT_TEXT_ID.into(),
                    severity: Severity::Warning,
                    message: "Text is clipped to a multi-color gradient.".into(),
                    selector: decl.selector.clone(),
                    target_identity: target_id.clone(),
                    file: None,
                    line: decl.line.unwrap_or(0),
                    snippet: Some("background-clip: text + gradient".into()),
                    values: json!({
                        "backgroundClip": decl.background_clip,
                        "backgroundImage": decl.background_image,
                    }),
                    advisory: false,
                });
            }
        }

        if let Some(class_list) = decl.class_list.as_deref() {
            if has_tailwind_gradient_text(class_list) {
                result.findings.push(Finding {
                    check: GRADIENT_TEXT_ID.into(),
                    severity: Severity::Warning,
                    message: "Text uses Tailwind gradient clipping utility classes.".into(),
                    selector: decl.selector.clone(),
                    target_identity: target_id,
                    file: None,
                    line: decl.line.unwrap_or(0),
                    snippet: Some("bg-clip-text + bg-gradient (Tailwind)".into()),
                    values: json!({ "classList": class_list }),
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
