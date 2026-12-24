//! Shared geometry, spacing, overflow, and hit-occlusion models and helpers.
//!
//! Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
//! <https://github.com/pbakaus/impeccable>

pub(super) mod composition;
pub(super) mod overflow;
pub(super) mod spacing;

pub use composition::{
    HeroEyebrowCandidate, IconTileCandidate, KickerCandidate, NestedCardCandidate,
    NumberedLabelCandidate,
};
pub use overflow::{
    ClippedAxes, HitOcclusionProbe, OccluderKind, OcclusionShape, PopoverClipTrap, PopoverPosition,
    ScrollerCard, ScrollerTrack, TextSpillPath, TextSpillSample,
};
pub use spacing::{
    OpeningColumn, OpeningSection, PaddingProbe, PaddingProbeKind, PageViewportOverflow,
    ProseEdgeSpan, SideFlags, SideValues, SpacingSampleSet,
};

use serde::{Deserialize, Serialize};

use crate::shared::{CheckResult, RuleSettings, Severity, Snapshot, Status};

pub(crate) fn evaluate_geometry_rule(
    rule: &str,
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> Option<CheckResult> {
    let result = match rule {
        composition::NESTED_CARDS_ID => composition::evaluate_nested_cards(snapshot, settings),
        composition::ICON_TILE_STACK_ID => {
            composition::evaluate_icon_tile_stack(snapshot, settings)
        }
        composition::HERO_EYEBROW_CHIP_ID => {
            composition::evaluate_hero_eyebrow_chip(snapshot, settings)
        }
        composition::KICKER_ABOVE_HEADING_ID => {
            composition::evaluate_kicker_above_heading(snapshot, settings)
        }
        composition::NUMBERED_SECTION_LABELS_ID => {
            composition::evaluate_numbered_section_labels(snapshot, settings)
        }
        spacing::MONOTONOUS_SPACING_ID => spacing::evaluate_monotonous_spacing(snapshot, settings),
        spacing::CRAMPED_PADDING_ID => spacing::evaluate_cramped_padding(snapshot, settings),
        spacing::BODY_TEXT_VIEWPORT_EDGE_ID => {
            spacing::evaluate_body_text_viewport_edge(snapshot, settings)
        }
        spacing::FIRST_VIEWPORT_COLUMN_OVERFLOW_ID => {
            spacing::evaluate_first_viewport_column_overflow(snapshot, settings)
        }
        overflow::EDGE_FLUSH_CARDS_ID => overflow::evaluate_edge_flush_cards(snapshot, settings),
        overflow::TEXT_OCCLUSION_ID => overflow::evaluate_text_occlusion(snapshot, settings),
        overflow::TEXT_OVERFLOW_ID => overflow::evaluate_text_overflow(snapshot, settings),
        overflow::CLIPPED_OVERFLOW_CONTAINER_ID => {
            overflow::evaluate_clipped_overflow_container(snapshot, settings)
        }
        _ => return None,
    };
    Some(result)
}

/// Axis-aligned rectangle in Cascading Style Sheets (CSS) pixels (px).
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct BoxRect {
    /// Left coordinate in CSS px.
    pub x: f64,
    /// Top coordinate in CSS px.
    pub y: f64,
    /// Box width in CSS px.
    pub width: f64,
    /// Box height in CSS px.
    pub height: f64,
}

impl BoxRect {
    /// Return the left edge in CSS px.
    #[must_use]
    pub const fn left(self) -> f64 {
        self.x
    }

    /// Return the top edge in CSS px.
    #[must_use]
    pub const fn top(self) -> f64 {
        self.y
    }

    /// Return the right edge in CSS px.
    #[must_use]
    pub fn right(self) -> f64 {
        self.x + self.width
    }

    /// Return the bottom edge in CSS px.
    #[must_use]
    pub fn bottom(self) -> f64 {
        self.y + self.height
    }

    /// Return true when all coordinates are finite and dimensions are non-negative.
    #[must_use]
    pub fn is_valid(self) -> bool {
        self.x.is_finite()
            && self.y.is_finite()
            && self.width.is_finite()
            && self.height.is_finite()
            && self.width >= 0.0
            && self.height >= 0.0
    }

    /// Return true when the box has positive width and height.
    #[must_use]
    pub fn has_area(self) -> bool {
        self.is_valid() && self.width > 0.0 && self.height > 0.0
    }
}

/// Geometry, spacing, overflow, and hit-occlusion observations for one snapshot.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct GeometryObservation {
    /// Measured viewport width in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewport_width_px: Option<f64>,
    /// Measured viewport height in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewport_height_px: Option<f64>,
    /// Vertical page scroll offset in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scroll_y_px: Option<f64>,
    /// Candidate boxes for `nested-cards`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nested_cards: Option<Vec<NestedCardCandidate>>,
    /// Candidate icon tiles and headings for `icon-tile-stack`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_tiles: Option<Vec<IconTileCandidate>>,
    /// Candidate hero eyebrow chips for `hero-eyebrow-chip`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hero_eyebrows: Option<Vec<HeroEyebrowCandidate>>,
    /// Candidate kickers and headings for `kicker-above-heading`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kickers: Option<Vec<KickerCandidate>>,
    /// Candidate numbered section labels for `numbered-section-labels`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub numbered_labels: Option<Vec<NumberedLabelCandidate>>,
    /// Authored spacing tokens for `monotonous-spacing`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spacing_samples: Option<SpacingSampleSet>,
    /// Padding inset probes for `cramped-padding`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding_probes: Option<Vec<PaddingProbe>>,
    /// Prose edge spans for `body-text-viewport-edge`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prose_edges: Option<Vec<ProseEdgeSpan>>,
    /// Optional page-level horizontal overflow summary for `body-text-viewport-edge`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_overflow: Option<PageViewportOverflow>,
    /// Opening multi-column sections for `first-viewport-column-overflow`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opening_sections: Option<Vec<OpeningSection>>,
    /// Horizontal scroller tracks for `edge-flush-cards`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scrollers: Option<Vec<ScrollerTrack>>,
    /// Hit-test occlusion probes for `text-occlusion`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occlusion_probes: Option<Vec<HitOcclusionProbe>>,
    /// Horizontal text spill records for `text-overflow`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_spills: Option<Vec<TextSpillSample>>,
    /// Clipped popover container traps for `clipped-overflow-container`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub popover_clips: Option<Vec<PopoverClipTrap>>,
    /// Reason why geometry capture stopped early or lacked required context.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncated_reason: Option<String>,
}

const VIEWPORT_WORDS: &[&str] = &[
    "carousel",
    "comparison",
    "compare",
    "fisheye",
    "flickity",
    "marquee",
    "owl",
    "preview",
    "reel",
    "rolling",
    "scroller",
    "slick",
    "slider",
    "slideshow",
    "splide",
    "split",
    "swiper",
    "tempwrap",
    "ticker",
    "viewport",
];

const VIEWPORT_PAIRS: &[(&str, &str)] =
    &[("demo", "area"), ("demo", "stage"), ("demo", "viewport")];

const DECORATIVE_WORDS: &[&str] = &[
    "art",
    "bg",
    "background",
    "badge",
    "blob",
    "crop",
    "decor",
    "dot",
    "glow",
    "grain",
    "image",
    "mask",
    "ornament",
    "overlay",
    "photo",
    "scrim",
    "shadow",
    "shine",
    "texture",
];

pub(super) fn js_round(value: f64) -> f64 {
    if !value.is_finite() {
        return value;
    }
    (value + 0.5).floor()
}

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

pub(super) fn is_heading_tag(tag: &str) -> bool {
    matches!(
        tag.to_ascii_lowercase().as_str(),
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6"
    )
}

pub(super) fn extract_geometry_slice<'a, T>(
    snapshot: &'a Snapshot,
    allowed_surfaces: &[&str],
    server_unknown_note: Option<&str>,
    inapplicable_note: &str,
    missing_note: &str,
    getter: impl FnOnce(&'a GeometryObservation) -> Option<&'a [T]>,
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
    let Some(samples) = getter(geometry) else {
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

pub(super) fn is_uppercase_text(text: &str, text_transform: &str) -> bool {
    if text_transform.trim().eq_ignore_ascii_case("uppercase") {
        return true;
    }
    let mut has_upper = false;
    for ch in text.chars() {
        if ch.is_lowercase() {
            return false;
        }
        if ch.is_uppercase() {
            has_upper = true;
        }
    }
    has_upper
}

pub(super) fn contains_year_1900_2099(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut idx = 0usize;
    while idx < bytes.len() {
        if bytes[idx].is_ascii_digit() {
            let start = idx;
            while idx < bytes.len() && bytes[idx].is_ascii_digit() {
                idx += 1;
            }
            if idx - start == 4 {
                if let Ok(year) = text[start..idx].parse::<u32>() {
                    if (1900..=2099).contains(&year) {
                        return true;
                    }
                }
            }
        } else {
            idx += 1;
        }
    }
    false
}

/// Return true when a CSS color string meets visible chroma thresholds for accent styling.
#[must_use]
pub fn is_accent_color(color: &str) -> bool {
    let trimmed = color.trim().to_ascii_lowercase();
    if trimmed.is_empty() {
        return false;
    }
    if let Some(hex) = trimmed.strip_prefix('#') {
        return hex_channel_spread(hex).is_some_and(|spread| spread >= 40);
    }
    if let Some(inner) =
        strip_fn_args(&trimmed, "rgba(").or_else(|| strip_fn_args(&trimmed, "rgb("))
    {
        return parse_rgb_spread(inner).is_some_and(|spread| spread >= 40.0);
    }
    if let Some(inner) = strip_fn_args(&trimmed, "oklch(") {
        return parse_oklch_chroma(inner).is_some_and(|chroma| chroma >= 0.05);
    }
    if let Some(inner) =
        strip_fn_args(&trimmed, "hsla(").or_else(|| strip_fn_args(&trimmed, "hsl("))
    {
        return parse_hsl_saturation(inner).is_some_and(|sat| sat >= 20.0);
    }
    false
}

fn strip_fn_args<'a>(input: &'a str, prefix: &str) -> Option<&'a str> {
    let rest = input.strip_prefix(prefix)?;
    let end = rest.find(')')?;
    Some(&rest[..end])
}

fn hex_channel_spread(hex: &str) -> Option<u8> {
    let (r, g, b) = match hex.len() {
        3 | 4 => {
            let bytes = hex.as_bytes();
            let nibble = |b: u8| -> Option<u8> {
                let d = u8::try_from((b as char).to_digit(16)?).ok()?;
                Some(d * 17)
            };
            (nibble(bytes[0])?, nibble(bytes[1])?, nibble(bytes[2])?)
        }
        6 | 8 => (
            u8::from_str_radix(&hex[0..2], 16).ok()?,
            u8::from_str_radix(&hex[2..4], 16).ok()?,
            u8::from_str_radix(&hex[4..6], 16).ok()?,
        ),
        _ => return None,
    };
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    Some(max - min)
}

fn parse_rgb_spread(args: &str) -> Option<f64> {
    let nums: Vec<f64> = args
        .split([',', ' ', '/'])
        .filter(|part| !part.is_empty())
        .take(3)
        .filter_map(|part| part.parse::<f64>().ok())
        .collect();
    if nums.len() < 3 {
        return None;
    }
    let max = nums[0].max(nums[1]).max(nums[2]);
    let min = nums[0].min(nums[1]).min(nums[2]);
    Some(max - min)
}

fn parse_oklch_chroma(args: &str) -> Option<f64> {
    let mut parts = args.split([',', ' ', '/']).filter(|part| !part.is_empty());
    let _lightness = parts.next()?;
    let chroma = parts.next()?;
    if let Some(pct) = chroma.strip_suffix('%') {
        pct.parse::<f64>().ok().map(|v| v * 0.004)
    } else {
        chroma.parse::<f64>().ok()
    }
}

fn parse_hsl_saturation(args: &str) -> Option<f64> {
    let mut parts = args.split([',', ' ', '/']).filter(|part| !part.is_empty());
    let _hue = parts.next()?;
    let sat = parts.next()?.strip_suffix('%')?;
    sat.parse::<f64>().ok()
}

pub(super) fn label_size_ceiling(
    heading_font_px: f64,
    base_max_px: f64,
    ratio: f64,
    abs_max_px: f64,
) -> f64 {
    base_max_px.max((heading_font_px * ratio).min(abs_max_px))
}

/// Split class and identifier strings into lowercase words and camelCase parts.
#[must_use]
pub fn ident_words(ident: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let bytes = ident.as_bytes();
    let mut idx = 0usize;
    while idx < bytes.len() {
        if !bytes[idx].is_ascii_alphanumeric() {
            idx += 1;
            continue;
        }
        let start = idx;
        while idx < bytes.len() && bytes[idx].is_ascii_alphanumeric() {
            idx += 1;
        }
        let run = &ident[start..idx];
        tokens.push(run.to_ascii_lowercase());
        let run_bytes = run.as_bytes();
        let mut piece_start = 0usize;
        for pos in 1..run_bytes.len() {
            if run_bytes[pos].is_ascii_uppercase() && run_bytes[pos - 1].is_ascii_lowercase() {
                tokens.push(run[piece_start..pos].to_ascii_lowercase());
                piece_start = pos;
            }
        }
        if piece_start > 0 {
            tokens.push(run[piece_start..].to_ascii_lowercase());
        }
    }
    tokens
}

pub(super) fn has_viewport_ident(ident: &str) -> bool {
    let tokens = ident_words(ident);
    if tokens
        .iter()
        .any(|token| VIEWPORT_WORDS.contains(&token.as_str()))
    {
        return true;
    }
    tokens.windows(2).any(|pair| {
        VIEWPORT_PAIRS
            .iter()
            .any(|&(first, second)| pair[0] == first && pair[1] == second)
    })
}

pub(super) fn has_decorative_ident(ident: &str) -> bool {
    ident_words(ident)
        .iter()
        .any(|token| DECORATIVE_WORDS.contains(&token.as_str()))
}
