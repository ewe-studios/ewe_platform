//! Shared paint, border, shadow, background, and visible contrast models and helpers.
//!
//! Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
//! <https://github.com/pbakaus/impeccable>

pub(super) mod backgrounds;
pub(super) mod borders;
pub(super) mod contrast;

pub use backgrounds::{
    ClipContourSample, GridBackgroundBlock, InlineSvgScene, RadialHaloSample,
    RadialSpotlightSample, RadialStopSample, RasterBuriedForm, RasterLayerSample,
    RepeatingGradientSample,
};
pub use borders::{
    BorderAccentBox, HairlineHaloCard, HairlineHaloRow, HardOffsetShadowSample,
    ShadowElementSample, ShadowLayerSample, ShadowProperty, StripeDeclaration, StripeForm,
};
pub use contrast::{
    AiPaletteElement, AiPaletteObservation, GradientTextDecl, RootCreamSample, TextContrastSample,
};

use serde::{Deserialize, Serialize};

use crate::shared::{CheckResult, RuleSettings, Severity, Snapshot, Status};

pub(crate) fn evaluate_paint_rule(
    rule: &str,
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> Option<CheckResult> {
    let result = match rule {
        contrast::GRAY_ON_COLOR_ID => contrast::evaluate_gray_on_color(snapshot, settings),
        contrast::LOW_CONTRAST_ID => contrast::evaluate_low_contrast(snapshot, settings),
        contrast::AI_COLOR_PALETTE_ID => contrast::evaluate_ai_color_palette(snapshot, settings),
        contrast::CREAM_PALETTE_ID => contrast::evaluate_cream_palette(snapshot, settings),
        contrast::GRADIENT_TEXT_ID => contrast::evaluate_gradient_text(snapshot, settings),
        borders::SIDE_TAB_ID => borders::evaluate_side_tab(snapshot, settings),
        borders::BORDER_ACCENT_ON_ROUNDED_ID => {
            borders::evaluate_border_accent_on_rounded(snapshot, settings)
        }
        borders::DARK_GLOW_ID => borders::evaluate_dark_glow(snapshot, settings),
        borders::GPT_THIN_BORDER_WIDE_SHADOW_ID => {
            borders::evaluate_gpt_thin_border_wide_shadow(snapshot, settings)
        }
        borders::HARD_OFFSET_SHADOW_ID => borders::evaluate_hard_offset_shadow(snapshot, settings),
        backgrounds::RADIAL_HALO_ID => backgrounds::evaluate_radial_halo(snapshot, settings),
        backgrounds::RADIAL_SPOTLIGHT_GLOW_ID => {
            backgrounds::evaluate_radial_spotlight_glow(snapshot, settings)
        }
        backgrounds::REPEATING_STRIPES_GRADIENT_ID => {
            backgrounds::evaluate_repeating_stripes_gradient(snapshot, settings)
        }
        backgrounds::CODEX_GRID_BACKGROUND_ID => {
            backgrounds::evaluate_codex_grid_background(snapshot, settings)
        }
        backgrounds::SHAPE_ASSEMBLED_ILLUSTRATION_ID => {
            backgrounds::evaluate_shape_assembled_illustration(snapshot, settings)
        }
        backgrounds::ORGANIC_CLIP_PATH_ID => {
            backgrounds::evaluate_organic_clip_path(snapshot, settings)
        }
        backgrounds::BURIED_RASTER_ID => backgrounds::evaluate_buried_raster(snapshot, settings),
        _ => return None,
    };
    Some(result)
}

/// Red, Green, Blue, and Alpha (RGBA) color on a 0 to 255 channel scale with 0 to 1 alpha.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct RgbaColor {
    /// Red channel in `0.0..=255.0`.
    pub r: f64,
    /// Green channel in `0.0..=255.0`.
    pub g: f64,
    /// Blue channel in `0.0..=255.0`.
    pub b: f64,
    /// Alpha channel in `0.0..=1.0`.
    pub a: f64,
}

impl Default for RgbaColor {
    fn default() -> Self {
        Self {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        }
    }
}

impl RgbaColor {
    /// Create an opaque color from red, green, and blue channels.
    #[must_use]
    pub const fn rgb(r: f64, g: f64, b: f64) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    /// Create a color from red, green, blue, and alpha channels.
    #[must_use]
    pub const fn rgba(r: f64, g: f64, b: f64, a: f64) -> Self {
        Self { r, g, b, a }
    }

    /// Return true when all four channels are finite and inside valid ranges.
    #[must_use]
    pub fn is_valid(self) -> bool {
        self.r.is_finite()
            && self.g.is_finite()
            && self.b.is_finite()
            && self.a.is_finite()
            && (0.0..=255.0).contains(&self.r)
            && (0.0..=255.0).contains(&self.g)
            && (0.0..=255.0).contains(&self.b)
            && (0.0..=1.0).contains(&self.a)
    }

    /// Return alpha clamped to `0.0..=1.0`, defaulting to `1.0` when non-finite.
    #[must_use]
    pub fn alpha_or_one(self) -> f64 {
        if self.a.is_finite() {
            self.a.clamp(0.0, 1.0)
        } else {
            1.0
        }
    }
}

/// Paint, border, shadow, background, and contrast observations for one snapshot.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct PaintObservation {
    /// Text color and contrast samples for `gray-on-color` and `low-contrast`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_samples: Option<Vec<TextContrastSample>>,
    /// Palette hue and gradient observations for `ai-color-palette`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_palette: Option<AiPaletteObservation>,
    /// Root page background sample for `cream-palette`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_cream: Option<RootCreamSample>,
    /// Gradient-clipped text declarations for `gradient-text`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gradient_texts: Option<Vec<GradientTextDecl>>,
    /// Bordered boxes for `side-tab` and `border-accent-on-rounded`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_boxes: Option<Vec<BorderAccentBox>>,
    /// Pseudo-element, inset-shadow, stripe-child, and row stripes for `side-tab`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stripe_declarations: Vec<StripeDeclaration>,
    /// Shadow-casting elements for `dark-glow`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow_samples: Option<Vec<ShadowElementSample>>,
    /// Comparable card rows for `gpt-thin-border-wide-shadow`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hairline_halo_rows: Option<Vec<HairlineHaloRow>>,
    /// Raw box-shadow samples for `hard-offset-shadow`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hard_offset_shadows: Option<Vec<HardOffsetShadowSample>>,
    /// Page-level dark background state for `radial-halo`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dark_page: Option<bool>,
    /// Radial gradient halo samples for `radial-halo`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radial_halos: Option<Vec<RadialHaloSample>>,
    /// Radial spotlight glow samples for `radial-spotlight-glow`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radial_spotlights: Option<Vec<RadialSpotlightSample>>,
    /// Repeating gradient declarations for `repeating-stripes-gradient`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeating_gradients: Option<Vec<RepeatingGradientSample>>,
    /// Hairline grid-line blocks for `codex-grid-background`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grid_blocks: Option<Vec<GridBackgroundBlock>>,
    /// Inline Scalable Vector Graphics (SVG) scenes for `shape-assembled-illustration`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub svg_scenes: Option<Vec<InlineSvgScene>>,
    /// Cascading Style Sheets (CSS) `clip-path` samples for `organic-clip-path`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clip_paths: Option<Vec<ClipContourSample>>,
    /// Raster wash and opacity layers for `buried-raster`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raster_layers: Option<Vec<RasterLayerSample>>,
    /// Reason why paint capture stopped early or lacked required context.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncated_reason: Option<String>,
}

/// Round using JavaScript `Math.round` semantics (half toward positive infinity).
#[must_use]
pub(super) fn js_round(value: f64) -> f64 {
    if !value.is_finite() {
        return value;
    }
    (value + 0.5).floor()
}

/// Format a number cleanly without trailing `.00`.
#[must_use]
pub(super) fn format_number(value: f64) -> String {
    if !value.is_finite() {
        return "0".into();
    }
    let rounded = value.round();
    if (value - rounded).abs() < 1e-9 {
        let integer = if rounded == 0.0 { 0.0 } else { rounded };
        format!("{integer:.0}")
    } else {
        let mut text = format!("{value:.2}");
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
        text
    }
}

/// Compute Web Content Accessibility Guidelines (WCAG) 2.x relative luminance.
#[must_use]
pub fn relative_luminance(color: RgbaColor) -> f64 {
    let linearize = |channel: f64| {
        let scaled = channel / 255.0;
        if scaled <= 0.03928 {
            scaled / 12.92
        } else {
            ((scaled + 0.055) / 1.055).powf(2.4)
        }
    };
    let r = linearize(color.r);
    let g = linearize(color.g);
    let b = linearize(color.b);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Compute WCAG contrast ratio between two colors.
#[must_use]
pub fn contrast_ratio(first: RgbaColor, second: RgbaColor) -> f64 {
    let l1 = relative_luminance(first);
    let l2 = relative_luminance(second);
    (l1.max(l2) + 0.05) / (l1.min(l2) + 0.05)
}

/// Composite a translucent top color over an opaque base color.
#[must_use]
pub fn composite_color_over(top: RgbaColor, base: RgbaColor) -> RgbaColor {
    let alpha = top.alpha_or_one();
    RgbaColor::rgb(
        js_round(top.r * alpha + base.r * (1.0 - alpha)),
        js_round(top.g * alpha + base.g * (1.0 - alpha)),
        js_round(top.b * alpha + base.b * (1.0 - alpha)),
    )
}

/// Return the maximum minus minimum Red, Green, and Blue (RGB) channel spread.
#[must_use]
pub fn channel_spread(color: RgbaColor) -> f64 {
    color.r.max(color.g).max(color.b) - color.r.min(color.g).min(color.b)
}

/// Compute Hue, Saturation, and Lightness (HSL) lightness and saturation.
#[must_use]
pub fn lightness_saturation(color: RgbaColor) -> (f64, f64) {
    let max = color.r.max(color.g).max(color.b) / 255.0;
    let min = color.r.min(color.g).min(color.b) / 255.0;
    let lightness = f64::midpoint(max, min);
    let delta = max - min;
    let saturation = if delta <= 0.0 || lightness <= 0.0 || lightness >= 1.0 {
        0.0
    } else {
        delta / (1.0 - (2.0 * lightness - 1.0).abs())
    };
    (lightness, saturation)
}

/// Compute HSL hue angle in degrees (`0.0..360.0`).
#[must_use]
pub fn hue_degrees(color: RgbaColor) -> f64 {
    let r = color.r / 255.0;
    let g = color.g / 255.0;
    let b = color.b / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    if delta <= 0.0 {
        return 0.0;
    }
    let raw = if (max - r).abs() <= f64::EPSILON {
        ((g - b) / delta) + if g < b { 6.0 } else { 0.0 }
    } else if (max - g).abs() <= f64::EPSILON {
        ((b - r) / delta) + 2.0
    } else {
        ((r - g) / delta) + 4.0
    };
    (raw * 60.0).rem_euclid(360.0)
}

/// Decode one standard RGB (sRGB) channel for Oklab conversion.
fn decode_srgb_channel(channel: f64) -> f64 {
    let value = if channel.is_finite() { channel } else { 0.0 };
    let sign = if value < 0.0 { -1.0 } else { 1.0 };
    let abs = value.abs();
    let linear = if abs <= 0.04045 {
        abs / 12.92
    } else {
        ((abs + 0.055) / 1.055).powf(2.4)
    };
    sign * linear
}

/// Convert RGB to Oklab Lightness-Chroma-Hue (OKLCH) lightness and chroma.
#[must_use]
pub fn rgb_to_oklch_lc(color: RgbaColor) -> (f64, f64) {
    let red = decode_srgb_channel(color.r / 255.0);
    let green = decode_srgb_channel(color.g / 255.0);
    let blue = decode_srgb_channel(color.b / 255.0);
    let l_cone = (0.412_221_470_8 * red + 0.536_332_536_3 * green + 0.051_445_992_9 * blue).cbrt();
    let m_cone = (0.211_903_498_2 * red + 0.680_699_545_1 * green + 0.107_396_956_6 * blue).cbrt();
    let s_cone = (0.088_302_461_9 * red + 0.281_718_837_6 * green + 0.629_978_700_5 * blue).cbrt();
    let lightness = 0.210_454_255_3 * l_cone + 0.793_617_785_0 * m_cone - 0.004_072_046_8 * s_cone;
    let axis_a = 1.977_998_495_1 * l_cone - 2.428_592_205_0 * m_cone + 0.450_593_709_9 * s_cone;
    let axis_b = 0.025_904_037_1 * l_cone + 0.782_771_766_2 * m_cone - 0.808_675_766_0 * s_cone;
    (lightness, axis_a.hypot(axis_b))
}

/// Format an RGBA color as lowercase `#rrggbb`.
#[must_use]
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Values are clamped to 0..=255 before integer conversion"
)]
pub fn color_to_hex(color: RgbaColor) -> String {
    let to_byte = |value: f64| js_round(value).clamp(0.0, 255.0) as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        to_byte(color.r),
        to_byte(color.g),
        to_byte(color.b)
    )
}

/// Format a contrast ratio without rounding a failing ratio up to the passing bar.
#[must_use]
pub fn ratio_label(ratio: f64, threshold: f64) -> String {
    let one = format!("{ratio:.1}");
    if !ratio.is_finite()
        || ratio < 0.0
        || ratio >= threshold
        || one.parse::<f64>().is_ok_and(|value| value < threshold)
    {
        return one;
    }
    let two = format!("{ratio:.2}");
    if two.parse::<f64>().is_ok_and(|value| value < threshold) {
        return two;
    }
    let exact = format!("{ratio:.30}");
    match exact.split_once('.') {
        Some((int_part, frac)) => format!("{int_part}.{}", &frac[..2]),
        None => two,
    }
}

/// Return true when the first font family names a bold or heavy face.
#[must_use]
pub fn family_names_heavy_face(font_family: &str) -> bool {
    const HEAVY_FACE_WORDS: &[&str] = &[
        "bold",
        "semibold",
        "demibold",
        "extrabold",
        "ultrabold",
        "heavy",
        "black",
    ];
    let first = font_family
        .split(',')
        .next()
        .unwrap_or("")
        .trim()
        .trim_matches(|ch| ch == '"' || ch == '\'');
    let mut words = Vec::new();
    let mut word = String::new();
    let mut prev_lower = false;
    for ch in first.chars() {
        if !ch.is_alphanumeric() {
            if !word.is_empty() {
                words.push(std::mem::take(&mut word));
            }
            prev_lower = false;
            continue;
        }
        if ch.is_uppercase() && prev_lower && !word.is_empty() {
            words.push(std::mem::take(&mut word));
        }
        prev_lower = ch.is_lowercase();
        word.extend(ch.to_lowercase());
    }
    if !word.is_empty() {
        words.push(word);
    }
    words
        .iter()
        .any(|token| HEAVY_FACE_WORDS.contains(&token.as_str()))
}

/// Parse common CSS color literals (`#hex`, `rgb()`, `rgba()`, `hsl()`, `hsla()`, `transparent`, named).
#[must_use]
pub fn parse_css_color(input: &str) -> Option<RgbaColor> {
    let trimmed = input.trim().to_ascii_lowercase();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed == "transparent" {
        return Some(RgbaColor::rgba(0.0, 0.0, 0.0, 0.0));
    }
    if let Some(hex) = trimmed.strip_prefix('#') {
        return parse_hex_color(hex);
    }
    if let Some(inner) = trimmed
        .strip_prefix("rgba(")
        .or_else(|| trimmed.strip_prefix("rgb("))
        .and_then(|rest| rest.strip_suffix(')'))
    {
        return parse_rgb_fn(inner);
    }
    if let Some(inner) = trimmed
        .strip_prefix("hsla(")
        .or_else(|| trimmed.strip_prefix("hsl("))
        .and_then(|rest| rest.strip_suffix(')'))
    {
        return parse_hsl_fn(inner);
    }
    parse_named_color(&trimmed)
}

fn parse_hex_color(hex: &str) -> Option<RgbaColor> {
    match hex.len() {
        3 | 4 => {
            let bytes = hex.as_bytes();
            let nibble = |b: u8| -> Option<f64> {
                let digit = (b as char).to_digit(16)?;
                Some(f64::from(digit * 17))
            };
            let r = nibble(bytes[0])?;
            let g = nibble(bytes[1])?;
            let b = nibble(bytes[2])?;
            let a = if hex.len() == 4 {
                nibble(bytes[3])? / 255.0
            } else {
                1.0
            };
            Some(RgbaColor::rgba(r, g, b, a))
        }
        6 | 8 => {
            let r = f64::from(u8::from_str_radix(&hex[0..2], 16).ok()?);
            let g = f64::from(u8::from_str_radix(&hex[2..4], 16).ok()?);
            let b = f64::from(u8::from_str_radix(&hex[4..6], 16).ok()?);
            let a = if hex.len() == 8 {
                f64::from(u8::from_str_radix(&hex[6..8], 16).ok()?) / 255.0
            } else {
                1.0
            };
            Some(RgbaColor::rgba(r, g, b, a))
        }
        _ => None,
    }
}

fn parse_alpha_token(token: &str) -> Option<f64> {
    let trimmed = token.trim();
    if let Some(pct) = trimmed.strip_suffix('%') {
        let value = pct.parse::<f64>().ok()?;
        value.is_finite().then_some((value / 100.0).clamp(0.0, 1.0))
    } else {
        let value = trimmed.parse::<f64>().ok()?;
        value.is_finite().then_some(value.clamp(0.0, 1.0))
    }
}

fn parse_rgb_fn(inner: &str) -> Option<RgbaColor> {
    let (body, slash_alpha) = match inner.split_once('/') {
        Some((left, right)) => (left, Some(right.trim())),
        None => (inner, None),
    };
    let parts: Vec<&str> = body
        .split([',', ' ', '\t', '\n', '\r'])
        .filter(|part| !part.is_empty())
        .collect();
    if parts.len() < 3 || parts.len() > 4 {
        return None;
    }
    let parse_chan = |tok: &str| -> Option<f64> {
        if let Some(pct) = tok.strip_suffix('%') {
            let value = pct.parse::<f64>().ok()?;
            value
                .is_finite()
                .then_some((value * 2.55).clamp(0.0, 255.0))
        } else {
            let value = tok.parse::<f64>().ok()?;
            value.is_finite().then_some(value.clamp(0.0, 255.0))
        }
    };
    let r = parse_chan(parts[0])?;
    let g = parse_chan(parts[1])?;
    let b = parse_chan(parts[2])?;
    let a = if let Some(alpha) = slash_alpha {
        parse_alpha_token(alpha)?
    } else if parts.len() == 4 {
        parse_alpha_token(parts[3])?
    } else {
        1.0
    };
    Some(RgbaColor::rgba(r, g, b, a))
}

fn parse_hsl_fn(inner: &str) -> Option<RgbaColor> {
    let (body, slash_alpha) = match inner.split_once('/') {
        Some((left, right)) => (left, Some(right.trim())),
        None => (inner, None),
    };
    let parts: Vec<&str> = body
        .split([',', ' ', '\t', '\n', '\r'])
        .filter(|part| !part.is_empty())
        .collect();
    if parts.len() < 3 || parts.len() > 4 {
        return None;
    }
    let hue_raw = parts[0]
        .strip_suffix("deg")
        .unwrap_or(parts[0])
        .parse::<f64>()
        .ok()?;
    let sat = parts[1].strip_suffix('%')?.parse::<f64>().ok()? / 100.0;
    let light = parts[2].strip_suffix('%')?.parse::<f64>().ok()? / 100.0;
    if !hue_raw.is_finite() || !sat.is_finite() || !light.is_finite() {
        return None;
    }
    let hue = hue_raw.rem_euclid(360.0) / 360.0;
    let saturation = sat.clamp(0.0, 1.0);
    let lightness = light.clamp(0.0, 1.0);
    let upper = if lightness < 0.5 {
        lightness * (1.0 + saturation)
    } else {
        lightness + saturation - lightness * saturation
    };
    let lower = 2.0 * lightness - upper;
    let hue_to_rgb = |mut t: f64| -> f64 {
        t = t.rem_euclid(1.0);
        if t < 1.0 / 6.0 {
            lower + (upper - lower) * 6.0 * t
        } else if t < 0.5 {
            upper
        } else if t < 2.0 / 3.0 {
            lower + (upper - lower) * (2.0 / 3.0 - t) * 6.0
        } else {
            lower
        }
    };
    let alpha = if let Some(alpha_tok) = slash_alpha {
        parse_alpha_token(alpha_tok)?
    } else if parts.len() == 4 {
        parse_alpha_token(parts[3])?
    } else {
        1.0
    };
    Some(RgbaColor::rgba(
        js_round(hue_to_rgb(hue + 1.0 / 3.0) * 255.0),
        js_round(hue_to_rgb(hue) * 255.0),
        js_round(hue_to_rgb(hue - 1.0 / 3.0) * 255.0),
        alpha,
    ))
}

fn parse_named_color(name: &str) -> Option<RgbaColor> {
    let rgb = match name {
        "black" => (0.0, 0.0, 0.0),
        "white" => (255.0, 255.0, 255.0),
        "gray" | "grey" => (128.0, 128.0, 128.0),
        "silver" => (192.0, 192.0, 192.0),
        "ivory" => (255.0, 255.0, 240.0),
        "beige" => (245.0, 245.0, 220.0),
        "linen" => (250.0, 240.0, 230.0),
        "snow" => (255.0, 250.0, 250.0),
        "red" => (255.0, 0.0, 0.0),
        "orange" => (255.0, 165.0, 0.0),
        "yellow" => (255.0, 255.0, 0.0),
        "green" => (0.0, 128.0, 0.0),
        "teal" => (0.0, 128.0, 128.0),
        "cyan" | "aqua" => (0.0, 255.0, 255.0),
        "blue" => (0.0, 0.0, 255.0),
        "navy" => (0.0, 0.0, 128.0),
        "indigo" => (75.0, 0.0, 130.0),
        "purple" => (128.0, 0.0, 128.0),
        "violet" => (238.0, 130.0, 238.0),
        "magenta" | "fuchsia" => (255.0, 0.0, 255.0),
        "pink" => (255.0, 192.0, 203.0),
        "coral" => (255.0, 127.0, 80.0),
        "crimson" => (220.0, 20.0, 60.0),
        _ => return None,
    };
    Some(RgbaColor::rgb(rgb.0, rgb.1, rgb.2))
}

/// Split `input` on `is_sep` outside parentheses, stopping if a closing parenthesis underflows.
pub(super) fn split_top_level(input: &str, is_sep: impl Fn(char) -> bool) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut start = 0usize;
    for (idx, ch) in input.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth < 0 {
                    parts.push(&input[start..idx]);
                    return parts
                        .into_iter()
                        .map(str::trim)
                        .filter(|part| !part.is_empty())
                        .collect();
                }
            }
            _ if depth == 0 && is_sep(ch) => {
                parts.push(&input[start..idx]);
                start = idx + ch.len_utf8();
            }
            _ => {}
        }
    }
    parts.push(&input[start..]);
    parts
        .into_iter()
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect()
}

pub(super) fn extract_paint_opt<'a, T>(
    snapshot: &'a Snapshot,
    allowed_surfaces: &[&str],
    server_unknown_note: Option<&str>,
    inapplicable_note: &str,
    missing_note: &str,
    getter: impl FnOnce(&'a PaintObservation) -> Option<&'a T>,
    result: &mut CheckResult,
) -> Option<&'a T> {
    if snapshot.surface == "server" {
        if let Some(note) = server_unknown_note {
            result.status = Status::Unknown;
            result.notes.push(note.into());
            return None;
        }
    }
    if !allowed_surfaces.contains(&snapshot.surface.as_str()) {
        result.status = Status::NotApplicable;
        result.notes.push(inapplicable_note.into());
        return None;
    }
    let Some(paint) = snapshot.paint.as_deref() else {
        result.status = Status::Unknown;
        result
            .notes
            .push("Paint observations are unavailable.".into());
        return None;
    };
    if let Some(reason) = &paint.truncated_reason {
        result.status = Status::Unknown;
        result.notes.push(reason.clone());
        return None;
    }
    let Some(value) = getter(paint) else {
        result.status = Status::Unknown;
        result.notes.push(missing_note.into());
        return None;
    };
    Some(value)
}

pub(super) fn extract_paint_slice<'a, T>(
    snapshot: &'a Snapshot,
    allowed_surfaces: &[&str],
    server_unknown_note: Option<&str>,
    inapplicable_note: &str,
    missing_note: &str,
    getter: impl FnOnce(&'a PaintObservation) -> Option<&'a [T]>,
    result: &mut CheckResult,
) -> Option<&'a [T]> {
    if snapshot.surface == "server" {
        if let Some(note) = server_unknown_note {
            result.status = Status::Unknown;
            result.notes.push(note.into());
            return None;
        }
    }
    if !allowed_surfaces.contains(&snapshot.surface.as_str()) {
        result.status = Status::NotApplicable;
        result.notes.push(inapplicable_note.into());
        return None;
    }
    let Some(paint) = snapshot.paint.as_deref() else {
        result.status = Status::Unknown;
        result
            .notes
            .push("Paint observations are unavailable.".into());
        return None;
    };
    if let Some(reason) = &paint.truncated_reason {
        result.status = Status::Unknown;
        result.notes.push(reason.clone());
        return None;
    }
    let Some(samples) = getter(paint) else {
        result.status = Status::Unknown;
        result.notes.push(missing_note.into());
        return None;
    };
    Some(samples)
}

pub(super) fn finalize_warning_or_advisory(result: &mut CheckResult) {
    if result.findings.is_empty() {
        return;
    }
    let all_advisory = result.findings.iter().all(|finding| finding.advisory);
    if all_advisory {
        result.status = Status::Advisory;
        result.severity = Severity::Advisory;
    } else {
        result.status = Status::Fail;
        result.severity = Severity::Warning;
    }
}
