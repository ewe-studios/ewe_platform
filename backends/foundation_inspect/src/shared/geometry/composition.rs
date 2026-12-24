//! Evaluate card, label, and composition rules.
//!
//! Covers `nested-cards`, `icon-tile-stack`, `hero-eyebrow-chip`,
//! `kicker-above-heading`, and `numbered-section-labels`.
//!
//! Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
//! <https://github.com/pbakaus/impeccable>

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{
    contains_year_1900_2099, extract_geometry_slice, finalize_warning_or_advisory, format_number,
    is_accent_color, is_heading_tag, is_uppercase_text, js_round, label_size_ceiling, BoxRect,
};
use crate::shared::{
    collapse_whitespace_trimmed, utf16_prefix, CheckResult, Finding, RuleSettings, Severity,
    Snapshot, Status,
};

pub(crate) const NESTED_CARDS_ID: &str = "nested-cards";
pub(crate) const ICON_TILE_STACK_ID: &str = "icon-tile-stack";
pub(crate) const HERO_EYEBROW_CHIP_ID: &str = "hero-eyebrow-chip";
pub(crate) const KICKER_ABOVE_HEADING_ID: &str = "kicker-above-heading";
pub(crate) const NUMBERED_SECTION_LABELS_ID: &str = "numbered-section-labels";

const NESTED_SAFE_TAGS: &[&str] = &[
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
    "video",
    "canvas",
    "picture",
];

const KICKER_LABEL_TAGS: &[&str] = &["p", "span", "div", "small"];
const NUMBERED_LABEL_TAGS: &[&str] = &["span", "p", "div", "small", "em", "strong", "b"];
const RANKING_WORDS: &[&str] = &[
    "rated",
    "ranked",
    "rank",
    "best",
    "top",
    "in",
    "pick",
    "choice",
    "overall",
    "seller",
    "bestseller",
    "selling",
    "voted",
    "place",
    "trending",
];

const fn default_true() -> bool {
    true
}

// ---------------------------------------------------------------------------
// Data models for Feature 01
// ---------------------------------------------------------------------------

/// Candidate inner card and ancestor context for `nested-cards`.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Serialized observation contract carries independent DOM and style flags"
)]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct NestedCardCandidate {
    /// Lowercase element tag name.
    pub tag_name: String,
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional outer panel identifier used to group static findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outer_panel_id: Option<String>,
    /// Optional source snippet for findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Rendered border-box rectangle in Cascading Style Sheets (CSS) pixels (px).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bounds_px: Option<BoxRect>,
    /// Four corner radii `[top-left, top-right, bottom-right, bottom-left]` in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corner_radii_px: Option<[f64; 4]>,
    /// Four border widths `[top, right, bottom, left]` in CSS px.
    pub border_widths_px: [f64; 4],
    /// Count of qualifying shadow layers with alpha at least `0.05` and nonzero geometry.
    pub shadow_count: u32,
    /// Count of sides with a painted border or outer shadow edge.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub painted_edge_sides: Option<u8>,
    /// Text length inside the box in Unicode Transformation Format, 16-bit (UTF-16) units.
    pub text_utf16_len: u32,
    /// True when the box has a static or declared four-sided border.
    pub has_four_sided_border: bool,
    /// True when the box has a static rounded class or border radius.
    pub has_rounded_style: bool,
    /// True when the box has a non-transparent background fill.
    pub has_background_fill: bool,
    /// True when the box paints a non-empty `background-image`.
    pub has_background_image: bool,
    /// Resolved opaque surface color behind the box (`[r, g, b, a]`), or `None` when unreadable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surface_rgba: Option<[u8; 4]>,
    /// True when sampled text reads at contrast ratio `>= 3.0` on `surface_rgba`.
    pub text_sanity_ok: bool,
    /// Greatest red/green/blue channel delta between own composited fill and `surface_rgba`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill_channel_delta: Option<f64>,
    /// Greatest channel delta between border color and `surface_rgba`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_channel_delta: Option<f64>,
    /// True when an ancestor before the page frame is card-like.
    pub has_card_like_ancestor: bool,
    /// True when the nearest card-like ancestor is the page frame.
    pub ancestor_is_page_frame: bool,
    /// True when the nearest card-like ancestor is a dialog card.
    pub ancestor_is_dialog_card: bool,
    /// True when the inner box is positioned `absolute` or `fixed`.
    pub is_positioned: bool,
    /// True when the inner box matches a popover, menu, modal, or dialog role or class.
    pub is_popover_or_overlay: bool,
    /// True when the inner box is a label, field, inline box, media frame, or control strip.
    pub is_excluded_box_kind: bool,
    /// True when the element runs along three edges of the outer card.
    pub shares_card_edges: bool,
    /// True when a corner tile sits inside a clipping ancestor.
    pub clipped_corner_tile: bool,
    /// True when this element itself contains another flagged inner card.
    pub holds_flagged_inner_card: bool,
    /// True when the box is painted at capture time.
    #[serde(default = "default_true")]
    pub painted_at_capture: bool,
    /// True when the box sits inside a drawn product mockup.
    pub in_drawn_mockup: bool,
}

impl Default for NestedCardCandidate {
    fn default() -> Self {
        Self {
            tag_name: "div".into(),
            selector: None,
            outer_panel_id: None,
            snippet: None,
            line: None,
            bounds_px: None,
            corner_radii_px: None,
            border_widths_px: [0.0; 4],
            shadow_count: 0,
            painted_edge_sides: None,
            text_utf16_len: 0,
            has_four_sided_border: false,
            has_rounded_style: false,
            has_background_fill: false,
            has_background_image: false,
            surface_rgba: None,
            text_sanity_ok: false,
            fill_channel_delta: None,
            border_channel_delta: None,
            has_card_like_ancestor: false,
            ancestor_is_page_frame: false,
            ancestor_is_dialog_card: false,
            is_positioned: false,
            is_popover_or_overlay: false,
            is_excluded_box_kind: false,
            shares_card_edges: false,
            clipped_corner_tile: false,
            holds_flagged_inner_card: false,
            painted_at_capture: true,
            in_drawn_mockup: false,
        }
    }
}

/// Candidate heading and preceding icon tile for `icon-tile-stack`.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Serialized observation contract carries independent icon tile flags"
)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct IconTileCandidate {
    /// Heading tag (`h1` through `h6`, or card title tag).
    pub heading_tag: String,
    /// True when a non-heading tag qualifies as a browser card title.
    pub heading_is_card_title: bool,
    /// Heading text for finding messages and values.
    pub heading_text: String,
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional source snippet for findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Heading bounding box in CSS px (`None` on static surfaces).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heading_rect_px: Option<BoxRect>,
    /// Previous sibling tag name (`None` when no sibling exists).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sibling_tag: Option<String>,
    /// Tile bounding box in CSS px (`None` when static sizes are separate or missing).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sibling_rect_px: Option<BoxRect>,
    /// Declared or measured tile width in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sibling_width_px: Option<f64>,
    /// Declared or measured tile height in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sibling_height_px: Option<f64>,
    /// Tile background alpha (`0.0..=1.0`).
    pub sibling_bg_alpha: f64,
    /// True when the tile sets a non-empty `background-image`.
    pub sibling_has_bg_image: bool,
    /// Tile border width in CSS px.
    pub sibling_border_width_px: f64,
    /// True when a zero-blur box-shadow ring acts as the tile border.
    pub sibling_has_zero_blur_ring: bool,
    /// Tile corner radius in CSS px.
    pub sibling_border_radius_px: f64,
    /// True when the tile holds an icon, Scalable Vector Graphics (SVG), or emoji.
    pub has_icon_child: bool,
    /// Optional icon child width in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_child_width_px: Option<f64>,
    /// Wrapper climb depth (`0..=4`) from heading to tile.
    pub wrapper_climb_depth: u32,
}

/// Candidate display primary heading and preceding label for `hero-eyebrow-chip`.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Serialized observation contract carries independent eyebrow flags"
)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct HeroEyebrowCandidate {
    /// Heading tag (`h1` qualifies).
    pub heading_tag: String,
    /// Heading text for finding messages.
    pub heading_text: String,
    /// Heading font size in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heading_font_size_px: Option<f64>,
    /// True when the heading sits inside a `tabpanel`, `dialog`, or `application` role.
    pub heading_in_application_context: bool,
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Previous sibling tag name (`None` when absent).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sibling_tag: Option<String>,
    /// Label text.
    pub sibling_text: String,
    /// Computed or declared `text-transform`.
    pub sibling_text_transform: String,
    /// Label font size in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sibling_font_size_px: Option<f64>,
    /// Resolved letter spacing in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sibling_letter_spacing_px: Option<f64>,
    /// Computed numeric font weight (`100.0..=1000.0`).
    pub sibling_font_weight: f64,
    /// Computed or declared text color string.
    pub sibling_color: String,
    /// Optional pre-resolved accent color flag.
    pub sibling_has_accent_color: bool,
    /// True when `::before` or `::after` draws an accent dash.
    pub sibling_has_accent_dash_pseudo: bool,
    /// True when the label is or holds a `<time>` element.
    pub sibling_holds_time: bool,
}

/// Candidate heading and preceding kicker label for `kicker-above-heading`.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Serialized observation contract carries independent kicker context flags"
)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct KickerCandidate {
    /// Heading tag (`h1` through `h4` or `role="heading"`).
    pub heading_tag: String,
    /// Heading outline level (`1..=6`).
    pub heading_level: u8,
    /// Heading text for finding messages.
    pub heading_text: String,
    /// Heading font size in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heading_font_size_px: Option<f64>,
    /// Heading bounding box in CSS px (browser only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heading_rect_px: Option<BoxRect>,
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Label element tag (`p`, `span`, `div`, or `small`).
    pub kicker_tag: String,
    /// Label text.
    pub kicker_text: String,
    /// Label `text-transform`.
    pub kicker_text_transform: String,
    /// Combined `font-variant` and `font-variant-caps`.
    pub kicker_font_variant: String,
    /// Label font size in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kicker_font_size_px: Option<f64>,
    /// Resolved label letter spacing in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kicker_letter_spacing_px: Option<f64>,
    /// Label numeric font weight for hero handoff checks.
    pub kicker_font_weight: f64,
    /// Label color string for hero handoff checks.
    pub kicker_color: String,
    /// True when the label has an accent dash pseudo-element.
    pub kicker_has_accent_dash_pseudo: bool,
    /// True when the label is or holds a `<time>` element.
    pub kicker_holds_time: bool,
    /// Label type box in CSS px (browser only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kicker_rect_px: Option<BoxRect>,
    /// Wrapper climb depth (`0..=4`) from heading to label.
    pub wrapper_climb_depth: u32,
    /// True when the heading or label sits inside a skipped container.
    pub in_skip_container: bool,
    /// True when the heading sits inside an application context.
    pub in_application_context: bool,
    /// True when the label sits beside the heading rather than above it.
    pub beside_heading: bool,
    /// True when a card-context ancestor (`article`, `button`, `a`, `li`) holds both.
    pub in_kicker_card_context: bool,
    /// True when a painted card ancestor holds both and claims the label as metadata.
    pub in_painted_card: bool,
}

/// Candidate numbered section label for `numbered-section-labels`.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Serialized observation contract carries independent label style flags"
)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct NumberedLabelCandidate {
    /// Heading tag (`h2`, `h3`, or `h4`).
    pub heading_tag: String,
    /// Heading text for finding messages.
    pub heading_text: String,
    /// Heading font size in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heading_font_size_px: Option<f64>,
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Label tag name.
    pub label_tag: String,
    /// Raw label text.
    pub label_text: String,
    /// Label font size in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label_font_size_px: Option<f64>,
    /// Resolved label letter spacing in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label_letter_spacing_px: Option<f64>,
    /// Computed numeric font weight.
    pub label_font_weight: f64,
    /// Computed `font-family` stack.
    pub label_font_family: String,
    /// Computed `text-transform`.
    pub label_text_transform: String,
    /// Computed text color string.
    pub label_color: String,
    /// True when pre-classified as monospace.
    pub is_monospace: bool,
    /// True when pre-classified as accent color.
    pub is_accent_color: bool,
    /// True when inside a skipped container.
    pub in_skip_container: bool,
    /// True when inside a card-context metadata ancestor.
    pub in_kicker_card_context: bool,
    /// True when the label holds media (`img`, `picture`, `video`, `canvas`, or parent `svg`).
    pub holds_media: bool,
}

// ---------------------------------------------------------------------------
// 1. nested-cards
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_nested_cards(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        NESTED_CARDS_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "min_width_px": settings.nested_cards_min_width_px,
            "min_height_px": settings.nested_cards_min_height_px,
            "min_text_chars": settings.nested_cards_min_text_chars,
            "min_edge_sides": settings.nested_cards_min_edge_sides,
            "min_fill_channel_delta": settings.nested_cards_min_fill_channel_delta,
            "min_edge_channel_delta": settings.nested_cards_min_edge_channel_delta,
        }),
    );

    let Some(candidates) = extract_geometry_slice(
        snapshot,
        &["browser", "html"],
        Some("Server HTTP bytes lack layout and computed card boxes for nested-cards evaluation."),
        "Native surfaces do not nest cards the way a web page does.",
        "Nested card container observations are unavailable.",
        |geometry| geometry.nested_cards.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let is_browser = snapshot.surface == "browser";
    let mut missing_bounds = false;
    let mut static_panels: BTreeMap<String, Vec<(usize, &NestedCardCandidate)>> = BTreeMap::new();

    for (index, candidate) in candidates.iter().enumerate() {
        if !nested_candidate_passes_gates(candidate, is_browser, settings, &mut missing_bounds) {
            continue;
        }
        if is_browser {
            if candidate.holds_flagged_inner_card {
                continue;
            }
            result
                .findings
                .push(build_nested_card_finding(candidate, None));
        } else {
            let panel_key = candidate
                .outer_panel_id
                .clone()
                .unwrap_or_else(|| format!("__ungrouped_{index}"));
            static_panels
                .entry(panel_key)
                .or_default()
                .push((index, candidate));
        }
    }

    if !is_browser {
        for (_panel, group) in static_panels {
            if let Some((_, first)) = group.first() {
                let extra = group.len().saturating_sub(1);
                result
                    .findings
                    .push(build_nested_card_finding(first, Some(extra)));
            }
        }
    }

    if result.findings.is_empty() && missing_bounds {
        result.status = Status::Unknown;
        result
            .notes
            .push("Element layout bounds are missing for browser nested-cards evaluation.".into());
        return result;
    }

    finalize_warning_or_advisory(&mut result);
    result
}

fn nested_candidate_passes_gates(
    candidate: &NestedCardCandidate,
    is_browser: bool,
    settings: &RuleSettings,
    missing_bounds: &mut bool,
) -> bool {
    let tag = candidate.tag_name.to_ascii_lowercase();
    if NESTED_SAFE_TAGS.contains(&tag.as_str()) {
        return false;
    }
    if candidate.is_positioned
        || candidate.is_popover_or_overlay
        || candidate.is_excluded_box_kind
        || !candidate.painted_at_capture
        || !candidate.has_card_like_ancestor
        || candidate.ancestor_is_page_frame
        || candidate.ancestor_is_dialog_card
        || candidate.shares_card_edges
        || candidate.clipped_corner_tile
    {
        return false;
    }
    if candidate.text_utf16_len < settings.nested_cards_min_text_chars {
        return false;
    }
    if is_browser {
        let Some(bounds) = candidate.bounds_px else {
            *missing_bounds = true;
            return false;
        };
        if !bounds.is_valid()
            || bounds.width < settings.nested_cards_min_width_px
            || bounds.height < settings.nested_cards_min_height_px
        {
            return false;
        }
        browser_is_inner_card(candidate, settings)
    } else {
        static_is_inner_card(candidate)
    }
}

fn browser_is_inner_card(candidate: &NestedCardCandidate, settings: &RuleSettings) -> bool {
    let has_shadow = candidate.shadow_count > 0;
    let is_rounded = candidate
        .corner_radii_px
        .is_some_and(|radii| radii.iter().any(|&r| r > 0.0))
        || candidate.has_rounded_style;
    if !has_shadow && !is_rounded {
        return false;
    }

    let has_border_side = candidate.border_widths_px.iter().any(|&w| w >= 0.5);
    let shows_border_or_shadow = has_shadow || has_border_side || candidate.has_four_sided_border;
    if !shows_border_or_shadow {
        return false;
    }

    let surface_readable = candidate.surface_rgba.is_some() && candidate.text_sanity_ok;
    let edge_sides = candidate.painted_edge_sides.unwrap_or_else(|| {
        let count = candidate
            .border_widths_px
            .iter()
            .filter(|&&w| w >= 0.5)
            .count();
        let border_visible = !surface_readable
            || candidate
                .border_channel_delta
                .is_some_and(|delta| delta >= settings.nested_cards_min_edge_channel_delta);
        if border_visible {
            u8::try_from(count).unwrap_or(4)
        } else {
            0
        }
    });

    let fill_differs = candidate.has_background_image
        || if surface_readable {
            candidate
                .fill_channel_delta
                .is_some_and(|delta| delta > settings.nested_cards_min_fill_channel_delta)
        } else {
            candidate.has_background_fill
        };

    edge_sides >= settings.nested_cards_min_edge_sides || fill_differs
}

fn static_is_inner_card(candidate: &NestedCardCandidate) -> bool {
    let has_shadow = candidate.shadow_count > 0;
    let has_border = candidate.has_four_sided_border
        || candidate
            .border_widths_px
            .iter()
            .filter(|&&w| w >= 0.5)
            .count()
            >= 4;
    let is_rounded = candidate.has_rounded_style
        || candidate
            .corner_radii_px
            .is_some_and(|radii| radii.iter().any(|&r| r > 0.0));
    let has_bg = candidate.has_background_fill || candidate.has_background_image;
    (has_shadow || has_border) && (is_rounded || has_bg)
}

fn build_nested_card_finding(
    candidate: &NestedCardCandidate,
    static_extra_count: Option<usize>,
) -> Finding {
    let advisory = candidate.in_drawn_mockup;
    let severity = if advisory {
        Severity::Advisory
    } else {
        Severity::Warning
    };
    let tag = candidate.tag_name.to_ascii_lowercase();
    let selector = candidate.selector.clone().unwrap_or_else(|| tag.clone());
    let message = match static_extra_count {
        Some(extra) if extra > 0 => {
            format!("Card inside card (<{tag}> and {extra} more in panel)")
        }
        _ => "Card inside card".into(),
    };
    Finding {
        check: NESTED_CARDS_ID.into(),
        severity,
        message,
        selector: Some(selector.clone()),
        target_identity: selector,
        file: None,
        line: candidate.line.unwrap_or(0),
        snippet: candidate.snippet.clone(),
        values: json!({
            "innerTag": tag,
            "advisory": advisory,
        }),
        advisory,
    }
}

// ---------------------------------------------------------------------------
// 2. icon-tile-stack
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_icon_tile_stack(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        ICON_TILE_STACK_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "min_px": settings.icon_tile_min_px,
            "max_px": settings.icon_tile_max_px,
            "min_ratio": settings.icon_tile_min_ratio,
            "max_ratio": settings.icon_tile_max_ratio,
            "max_bottom_overlap_px": settings.icon_tile_max_bottom_overlap_px,
        }),
    );

    let Some(candidates) = extract_geometry_slice(
        snapshot,
        &["browser", "html"],
        Some("Server HTTP bytes lack sibling layout and computed box sizes for icon-tile-stack."),
        "Native surfaces do not evaluate web icon-tile-stack patterns.",
        "Icon tile stack observations are unavailable.",
        |geometry| geometry.icon_tiles.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let is_browser = snapshot.surface == "browser";
    let mut missing_layout = false;

    for candidate in candidates {
        if let Some(finding) =
            evaluate_icon_tile_candidate(candidate, is_browser, settings, &mut missing_layout)
        {
            result.findings.push(finding);
        }
    }

    if result.findings.is_empty() && missing_layout {
        result.status = Status::Unknown;
        result.notes.push(
            "Computed tile and heading bounds are missing for browser icon-tile-stack.".into(),
        );
        return result;
    }

    if !result.findings.is_empty() {
        result.status = Status::Fail;
    }
    result
}

fn evaluate_icon_tile_candidate(
    candidate: &IconTileCandidate,
    is_browser: bool,
    settings: &RuleSettings,
    missing_layout: &mut bool,
) -> Option<Finding> {
    let heading_tag = candidate.heading_tag.to_ascii_lowercase();
    let valid_heading =
        is_heading_tag(&heading_tag) || (is_browser && candidate.heading_is_card_title);
    if !valid_heading {
        return None;
    }
    let sibling_tag = candidate.sibling_tag.as_deref()?;
    if is_heading_tag(sibling_tag) {
        return None;
    }
    if is_browser && candidate.wrapper_climb_depth > settings.icon_tile_max_climb_levels {
        return None;
    }

    let width = candidate
        .sibling_rect_px
        .map(|r| r.width)
        .or(candidate.sibling_width_px);
    let height = candidate
        .sibling_rect_px
        .map(|r| r.height)
        .or(candidate.sibling_height_px);
    let (Some(w), Some(h)) = (width, height) else {
        if is_browser {
            *missing_layout = true;
        }
        return None;
    };
    if !w.is_finite()
        || !h.is_finite()
        || w < settings.icon_tile_min_px
        || w > settings.icon_tile_max_px
        || h < settings.icon_tile_min_px
        || h > settings.icon_tile_max_px
    {
        return None;
    }
    let ratio = w / h;
    if ratio < settings.icon_tile_min_ratio || ratio > settings.icon_tile_max_ratio {
        return None;
    }

    let painted = candidate.sibling_bg_alpha >= settings.faint_paint_alpha
        || candidate.sibling_has_bg_image
        || candidate.sibling_border_width_px > 0.0
        || candidate.sibling_has_zero_blur_ring;
    if !painted || candidate.sibling_border_radius_px >= w * 0.5 || !candidate.has_icon_child {
        return None;
    }
    if candidate
        .icon_child_width_px
        .is_some_and(|icon_w| icon_w >= settings.icon_tile_max_icon_width_ratio * w)
    {
        return None;
    }

    if is_browser && !icon_tile_browser_position_matches(candidate, settings, missing_layout) {
        return None;
    }

    let w_round = js_round(w);
    let h_round = js_round(h);
    let heading_text = utf16_prefix(
        &collapse_whitespace_trimmed(&candidate.heading_text),
        settings.heading_text_limit_utf16 as usize,
    );
    let selector = candidate
        .selector
        .clone()
        .unwrap_or_else(|| heading_tag.clone());
    Some(Finding {
        check: ICON_TILE_STACK_ID.into(),
        severity: Severity::Warning,
        message: format!(
            "An {}x{}px icon tile sits above the {heading_tag} heading.",
            format_number(w_round),
            format_number(h_round)
        ),
        selector: Some(selector.clone()),
        target_identity: selector,
        file: None,
        line: candidate.line.unwrap_or(0),
        snippet: candidate.snippet.clone().or_else(|| {
            Some(format!(
                "{}x{}px icon tile above {heading_tag} \"{heading_text}\"",
                format_number(w_round),
                format_number(h_round)
            ))
        }),
        values: json!({
            "tileWidthPx": w_round,
            "tileHeightPx": h_round,
            "headingTag": heading_tag,
            "headingText": heading_text,
        }),
        advisory: false,
    })
}

fn icon_tile_browser_position_matches(
    candidate: &IconTileCandidate,
    settings: &RuleSettings,
    missing_layout: &mut bool,
) -> bool {
    let (Some(heading_rect), Some(sibling_rect)) =
        (candidate.heading_rect_px, candidate.sibling_rect_px)
    else {
        *missing_layout = true;
        return false;
    };
    if candidate.wrapper_climb_depth > 0 {
        if sibling_rect.top() > heading_rect.bottom() {
            return false;
        }
        let gap = (heading_rect.top() - sibling_rect.bottom())
            .max(heading_rect.left() - sibling_rect.right())
            .max(0.0);
        if gap > settings.icon_tile_climbed_max_gap_px {
            return false;
        }
    }
    sibling_rect.bottom() <= heading_rect.top() + settings.icon_tile_max_bottom_overlap_px
}

// ---------------------------------------------------------------------------
// 3. hero-eyebrow-chip
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_hero_eyebrow_chip(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        HERO_EYEBROW_CHIP_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "min_heading_px": settings.hero_eyebrow_min_heading_px,
            "max_label_px": settings.hero_eyebrow_max_label_px,
            "tracking_px": settings.hero_eyebrow_tracking_px,
            "tracking_em": settings.hero_eyebrow_tracking_em,
            "bold_weight": settings.hero_eyebrow_bold_weight,
        }),
    );

    let Some(candidates) = extract_geometry_slice(
        snapshot,
        &["browser", "html", "server"],
        None,
        "Hero eyebrow chip is web-only and does not apply on native surfaces.",
        "Hero eyebrow chip observations are unavailable.",
        |geometry| geometry.hero_eyebrows.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let mut missing_metrics = false;

    for candidate in candidates {
        if let Some(finding) =
            evaluate_hero_eyebrow_candidate(candidate, settings, &mut missing_metrics)
        {
            result.findings.push(finding);
        }
    }

    if result.findings.is_empty() && missing_metrics {
        result.status = Status::Unknown;
        result
            .notes
            .push("Label font size or letter spacing is missing for hero-eyebrow-chip.".into());
        return result;
    }

    if !result.findings.is_empty() {
        result.status = Status::Fail;
    }
    result
}

fn evaluate_hero_eyebrow_candidate(
    candidate: &HeroEyebrowCandidate,
    settings: &RuleSettings,
    missing_metrics: &mut bool,
) -> Option<Finding> {
    if !candidate.heading_tag.eq_ignore_ascii_case("h1") || candidate.heading_in_application_context
    {
        return None;
    }
    let Some(heading_size) = candidate.heading_font_size_px else {
        *missing_metrics = true;
        return None;
    };
    if !heading_size.is_finite() || heading_size < settings.hero_eyebrow_min_heading_px {
        return None;
    }
    let sibling_tag = candidate.sibling_tag.as_deref()?;
    if is_heading_tag(sibling_tag) {
        return None;
    }
    let label_text = collapse_whitespace_trimmed(&candidate.sibling_text);
    let label_len = label_text.encode_utf16().count();
    if label_len < settings.hero_eyebrow_min_label_chars as usize
        || label_len > settings.hero_eyebrow_max_label_chars as usize
    {
        return None;
    }
    let Some(label_size) = candidate.sibling_font_size_px else {
        *missing_metrics = true;
        return None;
    };
    if !label_size.is_finite()
        || label_size <= 0.0
        || label_size > settings.hero_eyebrow_max_label_px
    {
        return None;
    }

    let style_hit = classify_hero_eyebrow_style(
        &label_text,
        &candidate.sibling_text_transform,
        label_size,
        candidate.sibling_letter_spacing_px,
        candidate.sibling_font_weight,
        &candidate.sibling_color,
        candidate.sibling_has_accent_color,
        candidate.sibling_has_accent_dash_pseudo,
        candidate.sibling_holds_time,
        settings,
    );

    let Some(style_kind) = style_hit else {
        if candidate.sibling_letter_spacing_px.is_none()
            && is_uppercase_text(&label_text, &candidate.sibling_text_transform)
        {
            *missing_metrics = true;
        }
        return None;
    };

    let heading_text = utf16_prefix(
        &collapse_whitespace_trimmed(&candidate.heading_text),
        settings.heading_text_limit_utf16 as usize,
    );
    let label_snippet = utf16_prefix(&label_text, 40);
    let selector = candidate.selector.clone().unwrap_or_else(|| "h1".into());
    let letter_spacing = candidate.sibling_letter_spacing_px.unwrap_or(0.0);

    Some(Finding {
        check: HERO_EYEBROW_CHIP_ID.into(),
        severity: Severity::Warning,
        message: format!(
            "eyebrow chip ({style_kind}) \"{label_snippet}\" above h1 \"{heading_text}\""
        ),
        selector: Some(selector.clone()),
        target_identity: selector,
        file: None,
        line: candidate.line.unwrap_or(0),
        snippet: Some(label_text),
        values: json!({
            "style": style_kind,
            "headingFontSizePx": js_round(heading_size),
            "siblingFontSizePx": js_round(label_size),
            "siblingLetterSpacingPx": letter_spacing,
        }),
        advisory: false,
    })
}

#[allow(
    clippy::too_many_arguments,
    reason = "Direct parameters keep style classification stateless and shared with kicker handoff"
)]
fn classify_hero_eyebrow_style(
    label_text: &str,
    text_transform: &str,
    label_size: f64,
    letter_spacing_px: Option<f64>,
    font_weight: f64,
    color: &str,
    has_accent_flag: bool,
    has_accent_dash_pseudo: bool,
    holds_time: bool,
    settings: &RuleSettings,
) -> Option<&'static str> {
    let is_upper = is_uppercase_text(label_text, text_transform);
    let dated_meta = holds_time || contains_year_1900_2099(label_text);
    let tracked = letter_spacing_px.is_some_and(|spacing| {
        spacing >= settings.hero_eyebrow_tracking_px
            || (spacing > 0.0 && spacing >= label_size * settings.hero_eyebrow_tracking_em - 1e-9)
    });
    if is_upper && !dated_meta && tracked {
        return Some("tracked-caps");
    }

    let accent_bold = font_weight >= settings.hero_eyebrow_bold_weight
        && (has_accent_flag || is_accent_color(color));
    if accent_bold {
        return Some("accent-bold");
    }

    if has_accent_dash_pseudo {
        return Some("dash-prefix");
    }

    None
}

// ---------------------------------------------------------------------------
// 4. kicker-above-heading
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_kicker_above_heading(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        KICKER_ABOVE_HEADING_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "min_heading_px": settings.kicker_min_heading_px,
            "base_max_px": settings.kicker_base_max_px,
            "label_heading_size_ratio": settings.label_heading_size_ratio,
            "label_max_px": settings.label_max_px,
            "tracking_em": settings.kicker_tracking_em,
        }),
    );

    let Some(candidates) = extract_geometry_slice(
        snapshot,
        &["browser", "html", "server"],
        None,
        "Kicker above heading is web-only and does not apply on native surfaces.",
        "Kicker above heading observations are unavailable.",
        |geometry| geometry.kickers.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let is_browser = snapshot.surface == "browser";
    let mut missing_metrics = false;

    for candidate in candidates {
        if let Some(finding) =
            evaluate_kicker_candidate(candidate, is_browser, settings, &mut missing_metrics)
        {
            result.findings.push(finding);
        }
    }

    if result.findings.is_empty() && missing_metrics {
        result.status = Status::Unknown;
        result
            .notes
            .push("Font size or letter spacing is missing for kicker-above-heading.".into());
        return result;
    }

    if !result.findings.is_empty() {
        result.status = Status::Fail;
    }
    result
}

fn evaluate_kicker_candidate(
    candidate: &KickerCandidate,
    is_browser: bool,
    settings: &RuleSettings,
    missing_metrics: &mut bool,
) -> Option<Finding> {
    if !(1..=4).contains(&candidate.heading_level)
        || candidate.in_skip_container
        || candidate.in_application_context
        || candidate.in_kicker_card_context
        || (is_browser && candidate.in_painted_card)
    {
        return None;
    }
    let heading_text = collapse_whitespace_trimmed(&candidate.heading_text);
    if heading_text.encode_utf16().count() < 3 || heading_text.starts_with('/') {
        return None;
    }
    let Some(heading_size) = candidate.heading_font_size_px else {
        *missing_metrics = true;
        return None;
    };
    if !heading_size.is_finite() || heading_size < settings.kicker_min_heading_px {
        return None;
    }

    let kicker_tag = candidate.kicker_tag.to_ascii_lowercase();
    if !KICKER_LABEL_TAGS.contains(&kicker_tag.as_str()) {
        return None;
    }
    let kicker_text = collapse_whitespace_trimmed(&candidate.kicker_text);
    let kicker_len = kicker_text.encode_utf16().count();
    if kicker_len < settings.kicker_min_label_chars as usize
        || kicker_len > settings.kicker_max_label_chars as usize
        || is_excluded_kicker_text(&kicker_text)
    {
        return None;
    }

    let is_small_caps = candidate
        .kicker_font_variant
        .to_ascii_lowercase()
        .contains("small-caps");
    if !is_uppercase_text(&kicker_text, &candidate.kicker_text_transform) && !is_small_caps {
        return None;
    }

    let Some(kicker_size) = candidate.kicker_font_size_px else {
        *missing_metrics = true;
        return None;
    };
    let ceiling = label_size_ceiling(
        heading_size,
        settings.kicker_base_max_px,
        settings.label_heading_size_ratio,
        settings.label_max_px,
    );
    if !kicker_size.is_finite() || kicker_size <= 0.0 || kicker_size > ceiling {
        return None;
    }

    let Some(spacing) = candidate.kicker_letter_spacing_px else {
        *missing_metrics = true;
        return None;
    };
    if !spacing.is_finite() || spacing < kicker_size * settings.kicker_tracking_em - 1e-9 {
        return None;
    }
    if (is_browser && is_kicker_beside_heading(candidate))
        || hands_off_to_hero_eyebrow(
            candidate,
            &kicker_text,
            heading_size,
            kicker_size,
            spacing,
            is_browser,
            settings,
        )
    {
        return None;
    }

    let heading_tag = candidate.heading_tag.to_ascii_lowercase();
    let heading_snippet = utf16_prefix(&heading_text, settings.heading_text_limit_utf16 as usize);
    let selector = candidate
        .selector
        .clone()
        .unwrap_or_else(|| heading_tag.clone());
    Some(Finding {
        check: KICKER_ABOVE_HEADING_ID.into(),
        severity: Severity::Warning,
        message: format!("kicker \"{kicker_text}\" above {heading_tag} \"{heading_snippet}\""),
        selector: Some(selector.clone()),
        target_identity: selector,
        file: None,
        line: candidate.line.unwrap_or(0),
        snippet: Some(kicker_text.clone()),
        values: json!({
            "headingTag": heading_tag,
            "headingText": heading_snippet,
            "kickerText": kicker_text,
        }),
        advisory: false,
    })
}

fn is_kicker_beside_heading(candidate: &KickerCandidate) -> bool {
    if candidate.beside_heading {
        return true;
    }
    let (Some(label_box), Some(heading_box)) =
        (candidate.kicker_rect_px, candidate.heading_rect_px)
    else {
        return false;
    };
    if !label_box.has_area() || !heading_box.is_valid() {
        return false;
    }
    if label_box.top() >= heading_box.bottom() - 1.0 {
        return true;
    }
    let horizontally_beside = label_box.right() <= heading_box.left() + 1.0
        || label_box.left() >= heading_box.right() - 1.0;
    horizontally_beside && label_box.bottom() > heading_box.top() + label_box.height / 2.0
}

fn hands_off_to_hero_eyebrow(
    candidate: &KickerCandidate,
    kicker_text: &str,
    heading_size: f64,
    kicker_size: f64,
    spacing: f64,
    is_browser: bool,
    settings: &RuleSettings,
) -> bool {
    if !candidate.heading_tag.eq_ignore_ascii_case("h1")
        || heading_size < settings.hero_eyebrow_min_heading_px
    {
        return false;
    }
    let qualifies_hero_shape = classify_hero_eyebrow_style(
        kicker_text,
        &candidate.kicker_text_transform,
        kicker_size,
        Some(spacing),
        candidate.kicker_font_weight,
        &candidate.kicker_color,
        false,
        candidate.kicker_has_accent_dash_pseudo,
        candidate.kicker_holds_time,
        settings,
    )
    .is_some();

    if !qualifies_hero_shape || kicker_size > settings.hero_eyebrow_max_label_px {
        return false;
    }
    if spacing >= settings.hero_eyebrow_tracking_px {
        return true;
    }
    (!is_browser || candidate.wrapper_climb_depth == 0)
        && spacing > 0.0
        && spacing >= kicker_size * settings.hero_eyebrow_tracking_em - 1e-9
}

fn is_excluded_kicker_text(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("step") {
        let trimmed = rest.trim_start();
        if trimmed.chars().next().is_some_and(|ch| ch.is_ascii_digit()) {
            return true;
        }
    }
    if (1..=2).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit()) {
        return true;
    }
    if text.contains('·')
        || text.contains('•')
        || text.contains('|')
        || text.contains(" / ")
        || text.contains(" > ")
        || text.contains(" › ")
        || text.contains(" » ")
        || contains_year_1900_2099(text)
    {
        return true;
    }
    if text.starts_with('§') || is_dotted_index(&lower) || is_doc_numbering_prefix(&lower) {
        return true;
    }
    false
}

fn is_dotted_index(lower: &str) -> bool {
    let mut parts = lower.split('.');
    let Some(first) = parts.next() else {
        return false;
    };
    if first.is_empty() || !first.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let mut count = 1usize;
    for part in parts {
        if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
        count += 1;
    }
    count >= 2
}

fn is_doc_numbering_prefix(lower: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "section", "article", "clause", "appendix", "exhibit", "schedule", "chapter", "part",
        "rule", "title",
    ];
    const WORDS: &[&str] = &[
        "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven",
        "twelve",
    ];
    let mut words = lower.split_whitespace();
    let Some(first) = words.next() else {
        return false;
    };
    let Some(second) = words.next() else {
        return false;
    };
    if !PREFIXES.contains(&first) {
        return false;
    }
    let second_clean = second.trim_end_matches([':', '.', ')']);
    WORDS.contains(&second_clean)
        || (!second_clean.is_empty()
            && second_clean
                .bytes()
                .all(|b| b.is_ascii_digit() || matches!(b, b'i' | b'v' | b'x' | b'l' | b'c')))
}

// ---------------------------------------------------------------------------
// 5. numbered-section-labels
// ---------------------------------------------------------------------------

struct QualifiedNumberedCandidate<'a> {
    candidate: &'a NumberedLabelCandidate,
    heading_tag: String,
    heading_text: String,
    label_text: String,
    index: u32,
    is_hash: bool,
    hash_first_word: Option<String>,
}

pub(crate) fn evaluate_numbered_section_labels(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        NUMBERED_SECTION_LABELS_ID,
        snapshot,
        Status::Pass,
        Severity::Advisory,
        json!({
            "base_max_px": settings.numbered_label_base_max_px,
            "min_heading_ratio": settings.numbered_label_min_heading_ratio,
            "max_index": settings.numbered_label_max_index,
            "min_candidates": settings.numbered_label_min_candidates,
            "min_distinct_indexes": settings.numbered_label_min_distinct_indexes,
        }),
    );

    let Some(candidates) = extract_geometry_slice(
        snapshot,
        &["browser", "html", "server"],
        None,
        "Numbered section labels is web-only and does not apply on native surfaces.",
        "Numbered section label observations are unavailable.",
        |geometry| geometry.numbered_labels.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let is_browser = snapshot.surface == "browser";
    let mut missing_metrics = false;
    let mut qualified: Vec<QualifiedNumberedCandidate<'_>> = Vec::new();

    for candidate in candidates {
        if let Some(item) =
            qualify_numbered_candidate(candidate, is_browser, settings, &mut missing_metrics)
        {
            qualified.push(item);
        }
    }

    if is_browser && should_drop_hash_ranked_group(&qualified) {
        qualified.retain(|item| !item.is_hash);
    }

    let distinct_count = qualified
        .iter()
        .map(|item| item.index)
        .collect::<BTreeSet<_>>()
        .len();

    if qualified.len() >= settings.numbered_label_min_candidates as usize
        && distinct_count >= settings.numbered_label_min_distinct_indexes as usize
    {
        let total = qualified.len();
        for item in &qualified {
            result
                .findings
                .push(build_numbered_label_finding(item, total, settings));
        }
        result.status = Status::Advisory;
        return result;
    }

    if missing_metrics {
        result.status = Status::Unknown;
        result
            .notes
            .push("Label or heading font size is missing for numbered-section-labels.".into());
    }
    result
}

fn qualify_numbered_candidate<'a>(
    candidate: &'a NumberedLabelCandidate,
    is_browser: bool,
    settings: &RuleSettings,
    missing_metrics: &mut bool,
) -> Option<QualifiedNumberedCandidate<'a>> {
    if candidate.in_skip_container || candidate.in_kicker_card_context || candidate.holds_media {
        return None;
    }
    let heading_tag = candidate.heading_tag.to_ascii_lowercase();
    if !matches!(heading_tag.as_str(), "h2" | "h3" | "h4") {
        return None;
    }
    let heading_text = collapse_whitespace_trimmed(&candidate.heading_text);
    if heading_text.encode_utf16().count() < 3 {
        return None;
    }
    let label_tag = candidate.label_tag.to_ascii_lowercase();
    if !NUMBERED_LABEL_TAGS.contains(&label_tag.as_str()) {
        return None;
    }

    let parsed = parse_numbered_label(
        &candidate.label_text,
        is_browser,
        settings.numbered_label_max_index,
        settings.numbered_label_max_chars as usize,
    )?;

    let (Some(heading_size), Some(label_size)) =
        (candidate.heading_font_size_px, candidate.label_font_size_px)
    else {
        *missing_metrics = true;
        return None;
    };
    let ceiling = label_size_ceiling(
        heading_size,
        settings.numbered_label_base_max_px,
        settings.label_heading_size_ratio,
        settings.label_max_px,
    );
    if !heading_size.is_finite()
        || !label_size.is_finite()
        || label_size <= 0.0
        || label_size > ceiling
        || heading_size < label_size * settings.numbered_label_min_heading_ratio
        || !numbered_label_is_styled(candidate, settings)
    {
        return None;
    }

    Some(QualifiedNumberedCandidate {
        candidate,
        heading_tag,
        heading_text,
        label_text: parsed.text,
        index: parsed.index,
        is_hash: parsed.is_hash,
        hash_first_word: parsed.hash_first_word,
    })
}

fn build_numbered_label_finding(
    item: &QualifiedNumberedCandidate<'_>,
    total: usize,
    settings: &RuleSettings,
) -> Finding {
    let heading_snippet = utf16_prefix(
        &item.heading_text,
        settings.heading_text_limit_utf16 as usize,
    );
    let selector = item
        .candidate
        .selector
        .clone()
        .unwrap_or_else(|| item.heading_tag.clone());
    Finding {
        check: NUMBERED_SECTION_LABELS_ID.into(),
        severity: Severity::Advisory,
        message: format!(
            "tiny numbered label \"{}\" beside {} \"{heading_snippet}\" ({total} on page)",
            item.label_text, item.heading_tag
        ),
        selector: Some(selector.clone()),
        target_identity: selector,
        file: None,
        line: item.candidate.line.unwrap_or(0),
        snippet: Some(item.label_text.clone()),
        values: json!({
            "index": item.index,
            "labelText": item.label_text,
            "headingTag": item.heading_tag,
            "headingText": heading_snippet,
            "onPage": total,
        }),
        advisory: true,
    }
}

fn should_drop_hash_ranked_group(items: &[QualifiedNumberedCandidate<'_>]) -> bool {
    let hash_items: Vec<&QualifiedNumberedCandidate<'_>> =
        items.iter().filter(|item| item.is_hash).collect();
    if hash_items.len() < 2 {
        return false;
    }
    let Some(first_word) = hash_items[0].hash_first_word.as_deref() else {
        return false;
    };
    hash_items
        .iter()
        .all(|item| item.hash_first_word.as_deref() == Some(first_word))
}

fn numbered_label_is_styled(candidate: &NumberedLabelCandidate, settings: &RuleSettings) -> bool {
    let family = candidate.label_font_family.to_ascii_lowercase();
    let monospace = candidate.is_monospace
        || family.contains("mono")
        || family.contains("courier")
        || family.contains("consolas")
        || family.contains("menlo");
    let bold = candidate.label_font_weight >= settings.numbered_label_min_weight;
    let tracked = candidate
        .label_letter_spacing_px
        .is_some_and(|spacing| spacing >= settings.numbered_label_min_tracking_px);
    let uppercase = candidate
        .label_text_transform
        .trim()
        .eq_ignore_ascii_case("uppercase");
    let accent = candidate.is_accent_color || is_accent_color(&candidate.label_color);
    monospace || bold || tracked || uppercase || accent
}

struct ParsedNumberedLabel {
    index: u32,
    text: String,
    is_hash: bool,
    hash_first_word: Option<String>,
}

fn parse_numbered_label(
    raw: &str,
    allow_hash: bool,
    max_index: u32,
    max_chars: usize,
) -> Option<ParsedNumberedLabel> {
    let text = collapse_whitespace_trimmed(raw);
    if text.is_empty() || text.encode_utf16().count() > max_chars {
        return None;
    }

    if let Some(after_hash) = text.strip_prefix('#') {
        if !allow_hash {
            return None;
        }
        return parse_hash_label(after_hash, text.clone(), max_index);
    }

    if text.len() == 2 && text.bytes().all(|b| b.is_ascii_digit()) {
        let index = text.parse::<u32>().ok()?;
        return (index <= max_index).then_some(ParsedNumberedLabel {
            index,
            text,
            is_hash: false,
            hash_first_word: None,
        });
    }

    let bytes = text.as_bytes();
    let mut digits_end = 0usize;
    while digits_end < bytes.len() && bytes[digits_end].is_ascii_digit() {
        digits_end += 1;
    }
    if !(1..=2).contains(&digits_end) {
        return None;
    }
    let index = text[..digits_end].parse::<u32>().ok()?;
    if index > max_index {
        return None;
    }
    let rest = text[digits_end..].trim_start();
    let first_sep = rest.chars().next()?;
    if first_sep.is_ascii_alphanumeric() || first_sep == '_' || first_sep.is_whitespace() {
        return None;
    }
    let trailing = rest[first_sep.len_utf8()..].trim();
    if trailing.is_empty() {
        return None;
    }

    Some(ParsedNumberedLabel {
        index,
        text,
        is_hash: false,
        hash_first_word: None,
    })
}

fn parse_hash_label(
    after_hash: &str,
    full_text: String,
    max_index: u32,
) -> Option<ParsedNumberedLabel> {
    let bytes = after_hash.as_bytes();
    let mut digits_end = 0usize;
    while digits_end < bytes.len() && bytes[digits_end].is_ascii_digit() {
        digits_end += 1;
    }
    if !(1..=2).contains(&digits_end) {
        return None;
    }
    let index = after_hash[..digits_end].parse::<u32>().ok()?;
    if index > max_index {
        return None;
    }
    let rest = &after_hash[digits_end..];
    if rest.is_empty() {
        return Some(ParsedNumberedLabel {
            index,
            text: full_text,
            is_hash: true,
            hash_first_word: None,
        });
    }
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let first_word = rest
        .split_whitespace()
        .next()?
        .trim_matches(|ch: char| !ch.is_ascii_alphanumeric())
        .to_ascii_lowercase();
    if first_word.is_empty() || RANKING_WORDS.contains(&first_word.as_str()) {
        return None;
    }
    Some(ParsedNumberedLabel {
        index,
        text: full_text,
        is_hash: true,
        hash_first_word: Some(first_word),
    })
}
