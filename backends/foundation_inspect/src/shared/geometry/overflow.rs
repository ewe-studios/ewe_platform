//! Evaluate horizontal scroller, text occlusion, text overflow, and popover clip rules.
//!
//! Covers `edge-flush-cards`, `text-occlusion`, `text-overflow`, and
//! `clipped-overflow-container`.
//!
//! Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
//! <https://github.com/pbakaus/impeccable>

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{
    extract_geometry_slice, finalize_warning_or_advisory, format_number, has_decorative_ident,
    has_viewport_ident, js_round, BoxRect,
};
use crate::shared::{CheckResult, Finding, RuleSettings, Severity, Snapshot, Status};

pub(crate) const EDGE_FLUSH_CARDS_ID: &str = "edge-flush-cards";
pub(crate) const TEXT_OCCLUSION_ID: &str = "text-occlusion";
pub(crate) const TEXT_OVERFLOW_ID: &str = "text-overflow";
pub(crate) const CLIPPED_OVERFLOW_CONTAINER_ID: &str = "clipped-overflow-container";

const TABLE_PART_TAGS: &[&str] = &[
    "td", "th", "tr", "thead", "tbody", "tfoot", "caption", "colgroup", "col",
];

const TABLE_PART_DISPLAYS: &[&str] = &[
    "table-cell",
    "table-row",
    "table-row-group",
    "table-header-group",
    "table-footer-group",
    "table-caption",
    "table-column",
    "table-column-group",
];

const TEXT_OVERFLOW_SKIP_TAGS: &[&str] =
    &["textarea", "svg", "canvas", "select", "option", "marquee"];

const DECORATIVE_TAGS: &[&str] = &["img", "svg", "canvas", "video"];

const fn default_true() -> bool {
    true
}

// ---------------------------------------------------------------------------
// Data models for Feature 03
// ---------------------------------------------------------------------------

/// One card descendant inside a horizontal scroller for `edge-flush-cards`.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Serialized observation contract carries independent card visibility and table flags"
)]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct ScrollerCard {
    /// Element tag name.
    pub tag_name: String,
    /// Optional selector reported as an example card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Computed `display` value.
    pub display: String,
    /// Card bounding rectangle in Cascading Style Sheets (CSS) pixels (px).
    pub rect_px: BoxRect,
    /// Card background color alpha (`0.0..=1.0`).
    pub bg_alpha: f64,
    /// Count of visible border sides (`0..=4`).
    pub visible_border_count: u8,
    /// True when the card is rendered at capture time.
    #[serde(default = "default_true")]
    pub is_rendered: bool,
    /// True when the nearest scrolling owner is this scroller.
    #[serde(default = "default_true")]
    pub owned_by_scroller: bool,
}

impl Default for ScrollerCard {
    fn default() -> Self {
        Self {
            tag_name: "div".into(),
            selector: None,
            display: "block".into(),
            rect_px: BoxRect::default(),
            bg_alpha: 0.0,
            visible_border_count: 0,
            is_rendered: true,
            owned_by_scroller: true,
        }
    }
}

/// One horizontal scroller container for `edge-flush-cards`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct ScrollerTrack {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// True when the element is `<html>` or `<body>`.
    pub is_document_or_body: bool,
    /// Computed `overflow-x` value.
    pub overflow_x: String,
    /// Scroller inner content width in CSS px.
    pub client_width_px: f64,
    /// Scroller total scroll width in CSS px.
    pub scroll_width_px: f64,
    /// Current horizontal scroll offset in CSS px.
    pub scroll_left_px: f64,
    /// Left border width (`clientLeft`) in CSS px.
    pub client_left_px: f64,
    /// Scroller outer bounding rectangle in CSS px.
    pub rect_px: BoxRect,
    /// Distance from viewport left edge to scroller left edge when unbordered in CSS px.
    pub left_page_inset_px: f64,
    /// Distance from scroller right edge to viewport right edge when unbordered in CSS px.
    pub right_page_inset_px: f64,
    /// Candidate cards inside this scroller.
    pub cards: Vec<ScrollerCard>,
}

/// Occlusion probe shape tested for `text-occlusion`.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OcclusionShape {
    /// Hit-test grid probes over painted text line rectangles.
    #[default]
    Probe,
    /// Display headline overhanging an opaque card.
    HeadlineOverhang,
    /// Inline element fill leaking past its line boxes onto a sibling.
    InlineLeak,
}

/// Dominant occluder category for `text-occlusion`.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OccluderKind {
    /// Opaque filled box.
    Box,
    /// Multi-sided opaque border box.
    Border,
    /// Overlapping text run.
    Text,
    /// Scalable Vector Graphics (SVG) graphic outside victim drawing.
    Graphic,
    /// Opaque card under a display headline.
    Card,
    /// Leaking inline element background fill.
    InlineFill,
    /// No occluder answered.
    #[default]
    None,
}

/// Hit-test, overhang, or inline-leak occlusion sample for `text-occlusion`.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Serialized observation contract carries independent occlusion and exemption flags"
)]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct HitOcclusionProbe {
    /// Occlusion shape tested.
    pub shape_kind: OcclusionShape,
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional occluder selector or description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occluder_selector: Option<String>,
    /// Optional victim text snippet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
    /// Kept probe points on text line rectangles (`> 0` required for `Probe`).
    pub sample_total: u32,
    /// Probe points answered by a qualifying occluder.
    pub occluded_count: u32,
    /// Dominant occluder category.
    pub occluder_kind: OccluderKind,
    /// Victim text length in Unicode Transformation Format, 16-bit (UTF-16) units.
    pub text_utf16_len: u32,
    /// Victim visible non-whitespace character count.
    pub visible_char_count: u32,
    /// Victim effective opacity (`0.0..=1.0`).
    pub effective_opacity: f64,
    /// Maximum CSS `blur()` radius in CSS px across victim and ancestors.
    pub max_blur_px: f64,
    /// Victim font size in CSS px.
    pub font_size_px: f64,
    /// Victim line height in CSS px.
    pub line_height_px: f64,
    /// True when victim is painted at capture.
    #[serde(default = "default_true")]
    pub is_painted: bool,
    /// True when victim text is drawn at `<= 1` px.
    pub drawn_at_most_1px: bool,
    /// True when victim is screen-reader-only text.
    pub is_screen_reader_only: bool,
    /// True when victim is clipped to a sliver.
    pub clipped_to_sliver: bool,
    /// True when either victim or occluder is layered (`absolute`, `fixed`, or `sticky`).
    pub is_layered: bool,
    /// True when victim and occluder share the same non-empty `<svg>` ancestor.
    pub same_svg_ancestor: bool,
    /// True when the occluder is exempted (floated, marquee, pinned, arrow, or curtain-buried).
    pub exempted_occluder: bool,
    /// Measured headline/card intersection width or inline leak overhang in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overhang_px: Option<f64>,
    /// Headline/card intersection height in CSS px.
    pub intersection_height_px: f64,
    /// Headline text box width in CSS px.
    pub text_width_px: f64,
    /// True when headline center lies outside the card horizontal range.
    pub text_center_outside_card_x: bool,
    /// Card background alpha (`0.0..=1.0`).
    pub card_bg_alpha: f64,
    /// True when the card draws a border or shadow.
    pub card_has_border_or_shadow: bool,
    /// Card width in CSS px.
    pub card_width_px: f64,
    /// Card height in CSS px.
    pub card_height_px: f64,
    /// True when the card has a `gradient(` or `url(` background image or is a pinned overlay.
    pub card_excluded: bool,
    /// Inline element display flag for `InlineLeak`.
    pub is_inline: bool,
    /// Inline element vertical padding (`top + bottom`) in CSS px.
    pub vertical_padding_px: f64,
    /// Inline element bounding width in CSS px.
    pub rect_width_px: f64,
    /// Inline element bounding height in CSS px.
    pub rect_height_px: f64,
    /// True when the inline fill overlaps a sibling by more than `4` px on each axis.
    pub overlaps_sibling_gt_4px: bool,
    /// True when the victim sits inside a drawn product mockup.
    pub in_drawn_mockup: bool,
}

impl Default for HitOcclusionProbe {
    fn default() -> Self {
        Self {
            shape_kind: OcclusionShape::Probe,
            selector: None,
            occluder_selector: None,
            snippet: None,
            sample_total: 0,
            occluded_count: 0,
            occluder_kind: OccluderKind::None,
            text_utf16_len: 0,
            visible_char_count: 0,
            effective_opacity: 1.0,
            max_blur_px: 0.0,
            font_size_px: 16.0,
            line_height_px: 20.0,
            is_painted: true,
            drawn_at_most_1px: false,
            is_screen_reader_only: false,
            clipped_to_sliver: false,
            is_layered: false,
            same_svg_ancestor: false,
            exempted_occluder: false,
            overhang_px: None,
            intersection_height_px: 0.0,
            text_width_px: 0.0,
            text_center_outside_card_x: false,
            card_bg_alpha: 0.0,
            card_has_border_or_shadow: false,
            card_width_px: 0.0,
            card_height_px: 0.0,
            card_excluded: false,
            is_inline: false,
            vertical_padding_px: 0.0,
            rect_width_px: 0.0,
            rect_height_px: 0.0,
            overlaps_sibling_gt_4px: false,
            in_drawn_mockup: false,
        }
    }
}

/// Detection path for `text-overflow`.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TextSpillPath {
    /// Scroll width exceeds client width (`scrollWidth - clientWidth >= 16`).
    #[default]
    Scroll,
    /// Text spills past a painted border box.
    PaintedBox,
    /// Zero-width inline box spills past nearest non-zero-width container.
    ZeroWidth,
}

/// Horizontal text overflow observation for `text-overflow`.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Serialized observation contract carries independent overflow harm and skip flags"
)]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct TextSpillSample {
    /// Element tag name.
    pub tag_name: String,
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Detection path used.
    pub path_kind: TextSpillPath,
    /// Measured horizontal spill beyond box or container in CSS px.
    pub spill_px: f64,
    /// Pixels past border box for `PaintedBox` path.
    pub past_border_px: f64,
    /// Element `clientWidth` in CSS px.
    pub client_width_px: f64,
    /// Element bounding width in CSS px.
    pub rect_width_px: f64,
    /// Element font size in CSS px.
    pub font_size_px: f64,
    /// Direct text length in UTF-16 units.
    pub direct_text_utf16_len: u32,
    /// True when the element is in the SVG namespace.
    pub is_svg_namespace: bool,
    /// True when the element is rendered at capture time.
    #[serde(default = "default_true")]
    pub is_rendered: bool,
    /// True when the element is screen-reader-only text.
    pub is_screen_reader_only: bool,
    /// True when the element or a non-exempt ancestor is a horizontal scroll region.
    pub in_scroll_region: bool,
    /// True when the element holds code text inside a page shell scroller.
    pub is_code_text: bool,
    /// True when the element truncates by design (`text-overflow: ellipsis` or line clamp).
    pub truncates_by_design: bool,
    /// True when the element resizes mid-animation.
    pub resizes_mid_animation: bool,
    /// True when a truncating or transformed ancestor invalidates `ZeroWidth` spill.
    pub ancestor_truncates_or_transforms: bool,
    /// True when a painted overflow extent exists for `Scroll` path.
    #[serde(default = "default_true")]
    pub has_painted_extent: bool,
    /// True when a clipping ancestor cuts the spill.
    pub harms_by_clip: bool,
    /// True when the spill reaches another box within `0.25` em.
    pub harms_by_neighbor: bool,
    /// True when the spill reaches the viewport edge within `0.25` em.
    pub harms_by_viewport: bool,
}

impl Default for TextSpillSample {
    fn default() -> Self {
        Self {
            tag_name: "div".into(),
            selector: None,
            path_kind: TextSpillPath::Scroll,
            spill_px: 0.0,
            past_border_px: 0.0,
            client_width_px: 0.0,
            rect_width_px: 0.0,
            font_size_px: 16.0,
            direct_text_utf16_len: 1,
            is_svg_namespace: false,
            is_rendered: true,
            is_screen_reader_only: false,
            in_scroll_region: false,
            is_code_text: false,
            truncates_by_design: false,
            resizes_mid_animation: false,
            ancestor_truncates_or_transforms: false,
            has_painted_extent: true,
            harms_by_clip: false,
            harms_by_neighbor: false,
            harms_by_viewport: false,
        }
    }
}

/// Positioned mode of a trapped popover child for `clipped-overflow-container`.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PopoverPosition {
    /// CSS `position: absolute`.
    #[default]
    Absolute,
    /// CSS `position: fixed`.
    Fixed,
    /// Any other CSS position value.
    Other,
}

impl PopoverPosition {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Absolute => "absolute",
            Self::Fixed => "fixed",
            Self::Other => "other",
        }
    }
}

/// Clipped axes on an overflow container for `clipped-overflow-container`.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ClippedAxes {
    /// No clipped axis.
    None,
    /// Horizontal axis only (`overflow-x: hidden | clip`).
    X,
    /// Vertical axis only (`overflow-y: hidden | clip`).
    Y,
    /// Both axes (`overflow: hidden | clip`).
    #[default]
    Both,
}

/// Trapped popover layer inside a clipping overflow container.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Serialized observation contract carries independent container and popover flags"
)]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct PopoverClipTrap {
    /// Container element tag name.
    pub container_tag: String,
    /// Optional container selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub container_selector: Option<String>,
    /// Container class and identifier string.
    pub container_ident: String,
    /// Direct child class and identifier string for track detection.
    pub direct_child_ident: String,
    /// Container `aria-roledescription` value.
    pub aria_roledescription: String,
    /// Clipped axes on the container.
    pub clipped_axes: ClippedAxes,
    /// Overflow mode label (`hidden` or `clip`).
    pub overflow_value: String,
    /// True when the container scrolls (`auto` or `scroll`) on any axis.
    pub container_scrolls_any_axis: bool,
    /// True when the container generates a box (`display` not `none` or `contents`, area > 0).
    #[serde(default = "default_true")]
    pub container_generates_box: bool,
    /// True when the container is the page shell.
    pub is_page_shell: bool,
    /// True when a pre-classified intentional viewport flag is set.
    pub is_intentional_viewport: bool,
    /// Child element tag name.
    pub child_tag: String,
    /// Optional child selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub child_selector: Option<String>,
    /// Child class and identifier string.
    pub child_ident: String,
    /// Child CSS `position` mode.
    pub child_position: PopoverPosition,
    /// True when child or descendant matches a popover, dialog, listbox, menu, or tooltip layer.
    pub is_popover_layer: bool,
    /// True when child is a `:modal` dialog in browser capture.
    pub is_modal: bool,
    /// True when child is `aria-hidden`, `role="none"`, or `presentation`.
    pub is_decorative_role_or_hidden: bool,
    /// True when child holds non-empty text or an interactive control.
    pub has_substantive_content: bool,
    /// Measured escape distance past the container on a clipped axis in CSS px (`None` when static).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub escape_px: Option<f64>,
    /// True when inset styles on a clipped axis hold negative or `100%` offsets.
    pub inset_implies_escape: bool,
    /// True when a nearer clipping container traps the same child.
    pub deferred_to_nearer: bool,
    /// True when an intervening scrolling containing block owns the child.
    pub scroller_between_owns_child: bool,
    /// True when the child is unpainted inside the container.
    pub child_unpainted_inside: bool,
    /// True when the container box itself is unpainted.
    pub container_unpainted: bool,
    /// True when a `position: fixed` child is actually clipped by this container.
    #[serde(default = "default_true")]
    pub fixed_box_clippable: bool,
    /// Optional source snippet for findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
}

impl Default for PopoverClipTrap {
    fn default() -> Self {
        Self {
            container_tag: "div".into(),
            container_selector: None,
            container_ident: String::new(),
            direct_child_ident: String::new(),
            aria_roledescription: String::new(),
            clipped_axes: ClippedAxes::Both,
            overflow_value: "hidden".into(),
            container_scrolls_any_axis: false,
            container_generates_box: true,
            is_page_shell: false,
            is_intentional_viewport: false,
            child_tag: "div".into(),
            child_selector: None,
            child_ident: String::new(),
            child_position: PopoverPosition::Absolute,
            is_popover_layer: true,
            is_modal: false,
            is_decorative_role_or_hidden: false,
            has_substantive_content: true,
            escape_px: None,
            inset_implies_escape: false,
            deferred_to_nearer: false,
            scroller_between_owns_child: false,
            child_unpainted_inside: false,
            container_unpainted: false,
            fixed_box_clippable: true,
            snippet: None,
            line: None,
        }
    }
}

// ---------------------------------------------------------------------------
// 10. edge-flush-cards
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_edge_flush_cards(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        EDGE_FLUSH_CARDS_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "max_gap_px": settings.edge_flush_max_gap_px,
            "min_opposite_gutter_px": settings.edge_flush_min_opposite_gutter_px,
            "max_rest_scroll_left_px": settings.edge_flush_max_rest_scroll_left_px,
            "min_scroll_overflow_px": settings.edge_flush_min_scroll_overflow_px,
        }),
    );

    let Some(scrollers) = extract_geometry_slice(
        snapshot,
        &["browser"],
        None,
        "Static HTML and non-browser surfaces lack horizontal scroller geometry.",
        "Horizontal scroller geometry observations are unavailable.",
        |geometry| geometry.scrollers.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let vh = snapshot
        .geometry
        .as_deref()
        .and_then(|geometry| geometry.viewport_height_px)
        .filter(|value| value.is_finite() && *value > 0.0)
        .unwrap_or(settings.opening_column_default_viewport_height_px);
    let scroll_y = snapshot
        .geometry
        .as_deref()
        .and_then(|geometry| geometry.scroll_y_px)
        .unwrap_or(0.0);

    for scroller in scrollers {
        if let Some(finding) = evaluate_single_scroller(scroller, vh, scroll_y, settings) {
            result.findings.push(finding);
        }
    }

    if !result.findings.is_empty() {
        result.status = Status::Fail;
    }
    result
}

fn evaluate_single_scroller(
    scroller: &ScrollerTrack,
    viewport_height: f64,
    scroll_y: f64,
    settings: &RuleSettings,
) -> Option<Finding> {
    if scroller.is_document_or_body {
        return None;
    }
    let overflow_x = scroller.overflow_x.trim().to_ascii_lowercase();
    if !matches!(overflow_x.as_str(), "auto" | "scroll") {
        return None;
    }
    if !scroller.client_width_px.is_finite()
        || !scroller.scroll_width_px.is_finite()
        || !scroller.scroll_left_px.is_finite()
        || scroller.scroll_width_px
            <= scroller.client_width_px + settings.edge_flush_min_scroll_overflow_px
        || scroller.scroll_left_px > settings.edge_flush_max_rest_scroll_left_px
    {
        return None;
    }
    if !scroller.rect_px.is_valid()
        || scroller.rect_px.width < 120.0
        || scroller.rect_px.height < 60.0
        || scroller.rect_px.top() + scroll_y > 2.0 * viewport_height
    {
        return None;
    }

    let content_left = scroller.rect_px.left() + scroller.client_left_px;
    let content_right = content_left + scroller.client_width_px;

    let mut first_right = f64::INFINITY;
    let mut last_left = f64::NEG_INFINITY;
    let mut flush_hits: Vec<(&'static str, f64, String)> = Vec::new();

    for card in &scroller.cards {
        if !card.is_rendered
            || !card.owned_by_scroller
            || is_table_part(card)
            || !card.rect_px.is_valid()
            || card.rect_px.width < 80.0
            || card.rect_px.height < 40.0
        {
            continue;
        }
        let paints_card = card.bg_alpha > 0.5 || card.visible_border_count >= 2;
        if !paints_card {
            continue;
        }

        first_right = first_right.min(card.rect_px.right());
        last_left = last_left.max(card.rect_px.left());

        let left_gutter = card.rect_px.left() - content_left;
        let right_gap = content_right - card.rect_px.right();
        let flush_right = left_gutter >= settings.edge_flush_min_opposite_gutter_px
            && right_gap < settings.edge_flush_max_gap_px
            && right_gap > settings.edge_flush_min_gap_px
            && !(right_gap >= 0.0 && in_page_gutter(scroller.right_page_inset_px, settings));
        let flush_left = right_gap >= settings.edge_flush_min_opposite_gutter_px
            && left_gutter < settings.edge_flush_max_gap_px
            && left_gutter > settings.edge_flush_min_gap_px
            && !(left_gutter >= 0.0 && in_page_gutter(scroller.left_page_inset_px, settings));

        if !flush_right && !flush_left {
            continue;
        }
        let (edge, gap) = if flush_right {
            ("right", right_gap)
        } else {
            ("left", left_gutter)
        };
        let card_name = card
            .selector
            .clone()
            .unwrap_or_else(|| card.tag_name.to_ascii_lowercase());
        flush_hits.push((edge, gap, card_name));
    }

    if flush_hits.is_empty() || first_right > last_left + 1.0 {
        return None;
    }

    let &(worst_edge, worst_gap, ref example) =
        flush_hits.iter().min_by(|a, b| a.1.total_cmp(&b.1))?;
    let gap_round = js_round(worst_gap);
    let count = flush_hits.len();
    let noun = if count == 1 { "card" } else { "cards" };
    let selector = scroller.selector.clone().unwrap_or_else(|| "div".into());

    Some(Finding {
        check: EDGE_FLUSH_CARDS_ID.into(),
        severity: Severity::Warning,
        message: format!(
            "{count} {noun} flush against the {worst_edge} edge of {selector} at rest ({}px gap, e.g. {example})",
            format_number(gap_round)
        ),
        selector: Some(selector.clone()),
        target_identity: selector,
        file: None,
        line: 0,
        snippet: None,
        values: json!({
            "edge": worst_edge,
            "gapPx": gap_round,
            "cards": count,
        }),
        advisory: false,
    })
}

fn is_table_part(card: &ScrollerCard) -> bool {
    TABLE_PART_TAGS.contains(&card.tag_name.to_ascii_lowercase().as_str())
        || TABLE_PART_DISPLAYS.contains(&card.display.to_ascii_lowercase().as_str())
}

fn in_page_gutter(inset: f64, settings: &RuleSettings) -> bool {
    inset >= settings.edge_flush_page_gutter_min_px
        && inset <= settings.edge_flush_page_gutter_max_px
}

// ---------------------------------------------------------------------------
// 11. text-occlusion
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_text_occlusion(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        TEXT_OCCLUSION_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "min_box_share": settings.text_occlusion_min_box_share,
            "min_text_share": settings.text_occlusion_min_text_share,
            "min_opacity": settings.text_occlusion_min_opacity,
            "illegible_blur_px": settings.text_occlusion_illegible_blur_px,
            "headline_min_font_px": settings.text_occlusion_headline_min_font_px,
            "headline_min_overlap_px": settings.text_occlusion_headline_min_overlap_px,
            "leak_min_padding_px": settings.text_occlusion_leak_min_padding_px,
            "leak_min_line_heights": settings.text_occlusion_leak_min_line_heights,
        }),
    );

    let Some(probes) = extract_geometry_slice(
        snapshot,
        &["browser"],
        None,
        "Static HTML and non-browser surfaces lack hit-test stacks and layout bounds.",
        "Text occlusion probe data is unavailable.",
        |geometry| geometry.occlusion_probes.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let viewport_width = snapshot
        .geometry
        .as_deref()
        .and_then(|geometry| geometry.viewport_width_px)
        .filter(|value| value.is_finite() && *value > 0.0)
        .unwrap_or(settings.opening_column_default_viewport_width_px);

    let mut missing_samples = false;

    for probe in probes {
        if !victim_qualifies_for_occlusion(probe, settings) {
            continue;
        }
        let finding = match probe.shape_kind {
            OcclusionShape::Probe => {
                evaluate_probe_occlusion(probe, settings, &mut missing_samples)
            }
            OcclusionShape::HeadlineOverhang => {
                evaluate_headline_overhang_occlusion(probe, viewport_width, settings)
            }
            OcclusionShape::InlineLeak => evaluate_inline_leak_occlusion(probe, settings),
        };
        if let Some(item) = finding {
            result.findings.push(item);
        }
    }

    if result.findings.is_empty() && missing_samples {
        result.status = Status::Unknown;
        result
            .notes
            .push("Hit-test sample denominator is missing for probe occlusion evaluation.".into());
        return result;
    }

    finalize_warning_or_advisory(&mut result);
    result
}

fn victim_qualifies_for_occlusion(probe: &HitOcclusionProbe, settings: &RuleSettings) -> bool {
    probe.is_painted
        && probe.text_utf16_len >= 2
        && probe.visible_char_count >= 2
        && probe.effective_opacity > settings.text_occlusion_min_opacity
        && !probe.drawn_at_most_1px
        && probe.max_blur_px < settings.text_occlusion_illegible_blur_px
        && !probe.is_screen_reader_only
        && !probe.clipped_to_sliver
}

fn evaluate_probe_occlusion(
    probe: &HitOcclusionProbe,
    settings: &RuleSettings,
    missing_samples: &mut bool,
) -> Option<Finding> {
    if probe.sample_total == 0 {
        *missing_samples = true;
        return None;
    }
    if probe.exempted_occluder || probe.occluder_kind == OccluderKind::None {
        return None;
    }

    let covered = f64::from(probe.occluded_count) / f64::from(probe.sample_total);
    let qualifies = match probe.occluder_kind {
        OccluderKind::Box | OccluderKind::Border => {
            covered >= settings.text_occlusion_min_box_share
        }
        OccluderKind::Text | OccluderKind::Graphic => {
            covered >= settings.text_occlusion_min_text_share
                && probe.is_layered
                && !probe.same_svg_ancestor
        }
        OccluderKind::Card | OccluderKind::InlineFill | OccluderKind::None => false,
    };
    if !qualifies {
        return None;
    }

    let advisory = probe.in_drawn_mockup;
    let severity = if advisory {
        Severity::Advisory
    } else {
        Severity::Warning
    };
    let pct = js_round(covered * 100.0);
    let selector = probe.selector.clone().unwrap_or_else(|| "p".into());
    let occluder_name = probe
        .occluder_selector
        .as_deref()
        .unwrap_or("overlapping element");

    Some(Finding {
        check: TEXT_OCCLUSION_ID.into(),
        severity,
        message: format!(
            "Text is {}% occluded by {occluder_name}",
            format_number(pct)
        ),
        selector: Some(selector.clone()),
        target_identity: selector,
        file: None,
        line: 0,
        snippet: probe.snippet.clone(),
        values: json!({
            "coveredPercent": pct,
            "occludedCount": probe.occluded_count,
            "sampleTotal": probe.sample_total,
            "advisory": advisory,
        }),
        advisory,
    })
}

fn evaluate_headline_overhang_occlusion(
    probe: &HitOcclusionProbe,
    viewport_width: f64,
    settings: &RuleSettings,
) -> Option<Finding> {
    if probe.font_size_px < settings.text_occlusion_headline_min_font_px
        || probe.card_excluded
        || probe.card_bg_alpha <= 0.7
        || !probe.card_has_border_or_shadow
        || probe.card_width_px < 100.0
        || probe.card_width_px > 0.8 * viewport_width
        || probe.card_height_px < 60.0
        || !probe.text_center_outside_card_x
    {
        return None;
    }
    let overlap_w = probe.overhang_px?;
    if overlap_w < settings.text_occlusion_headline_min_overlap_px
        || probe.intersection_height_px < 0.5 * probe.line_height_px
        || probe.text_width_px <= 0.0
        || overlap_w > 0.5 * probe.text_width_px
    {
        return None;
    }

    let advisory = probe.in_drawn_mockup;
    let severity = if advisory {
        Severity::Advisory
    } else {
        Severity::Warning
    };
    let overlap_round = js_round(overlap_w);
    let selector = probe.selector.clone().unwrap_or_else(|| "h1".into());

    Some(Finding {
        check: TEXT_OCCLUSION_ID.into(),
        severity,
        message: format!(
            "Display headline overhangs opaque card by {}px",
            format_number(overlap_round)
        ),
        selector: Some(selector.clone()),
        target_identity: selector,
        file: None,
        line: 0,
        snippet: probe.snippet.clone(),
        values: json!({
            "shape": "headline_overhang",
            "overhangPx": overlap_round,
            "advisory": advisory,
        }),
        advisory,
    })
}

fn evaluate_inline_leak_occlusion(
    probe: &HitOcclusionProbe,
    settings: &RuleSettings,
) -> Option<Finding> {
    if !probe.is_inline
        || probe.card_bg_alpha <= 0.6
        || probe.vertical_padding_px < settings.text_occlusion_leak_min_padding_px
        || probe.rect_width_px < 12.0
        || probe.rect_height_px < 24.0
        || probe.line_height_px <= 0.0
        || probe.rect_height_px
            < settings.text_occlusion_leak_min_line_heights * probe.line_height_px
        || !probe.overlaps_sibling_gt_4px
    {
        return None;
    }
    let overhang = probe.overhang_px?;
    if !overhang.is_finite() || overhang <= 0.0 {
        return None;
    }

    let advisory = probe.in_drawn_mockup;
    let severity = if advisory {
        Severity::Advisory
    } else {
        Severity::Warning
    };
    let overhang_round = js_round(overhang);
    let selector = probe.selector.clone().unwrap_or_else(|| "span".into());

    Some(Finding {
        check: TEXT_OCCLUSION_ID.into(),
        severity,
        message: format!(
            "Inline background fill leaks {}px past its line boxes",
            format_number(overhang_round)
        ),
        selector: Some(selector.clone()),
        target_identity: selector,
        file: None,
        line: 0,
        snippet: probe.snippet.clone(),
        values: json!({
            "shape": "inline_leak",
            "overhangPx": overhang_round,
            "advisory": advisory,
        }),
        advisory,
    })
}

// ---------------------------------------------------------------------------
// 12. text-overflow
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_text_overflow(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        TEXT_OVERFLOW_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "min_px": settings.text_overflow_min_px,
            "painted_spill_min_px": settings.text_overflow_painted_spill_min_px,
            "spill_meets_em": settings.text_overflow_spill_meets_em,
        }),
    );

    let Some(spills) = extract_geometry_slice(
        snapshot,
        &["browser"],
        Some("Server HTTP bytes lack browser layout measurements for text-overflow evaluation."),
        "Static HTML and non-browser surfaces lack rendered layout measurements for text-overflow.",
        "Text overflow measurements are unavailable.",
        |geometry| geometry.text_spills.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let min_px = settings.text_overflow_min_px;

    for spill in spills {
        if !text_spill_qualifies(spill, settings) {
            continue;
        }
        let harm = if spill.is_code_text {
            spill.harms_by_neighbor || spill.harms_by_viewport
        } else {
            spill.harms_by_clip || spill.harms_by_neighbor || spill.harms_by_viewport
        };
        if !harm {
            continue;
        }

        let spill_round = js_round(spill.spill_px);
        let selector = spill
            .selector
            .clone()
            .unwrap_or_else(|| spill.tag_name.to_ascii_lowercase());
        let target_noun = if spill.path_kind == TextSpillPath::ZeroWidth {
            "container"
        } else {
            "box"
        };
        let snippet = format!(
            "{selector} overflows its {target_noun} by {}px",
            format_number(spill_round)
        );

        result.findings.push(Finding {
            check: TEXT_OVERFLOW_ID.into(),
            severity: Severity::Warning,
            message: format!(
                "The text overflows its {target_noun} by {}px.",
                format_number(spill_round)
            ),
            selector: Some(selector.clone()),
            target_identity: selector,
            file: None,
            line: 0,
            snippet: Some(snippet),
            values: json!({
                "spillPx": spill_round,
                "minPx": min_px,
            }),
            advisory: false,
        });
    }

    if !result.findings.is_empty() {
        result.status = Status::Fail;
    }
    result
}

fn text_spill_qualifies(spill: &TextSpillSample, settings: &RuleSettings) -> bool {
    let tag = spill.tag_name.to_ascii_lowercase();
    if TEXT_OVERFLOW_SKIP_TAGS.contains(&tag.as_str())
        || spill.is_svg_namespace
        || !spill.is_rendered
        || spill.direct_text_utf16_len == 0
        || spill.is_screen_reader_only
        || spill.in_scroll_region
        || spill.truncates_by_design
        || spill.resizes_mid_animation
        || !spill.spill_px.is_finite()
        || spill.spill_px < settings.text_overflow_min_px
    {
        return false;
    }

    match spill.path_kind {
        TextSpillPath::Scroll => spill.client_width_px > 0.0 && spill.has_painted_extent,
        TextSpillPath::PaintedBox => {
            let border_floor = (spill.font_size_px * settings.text_overflow_spill_meets_em)
                .max(settings.text_overflow_painted_spill_min_px);
            spill.client_width_px > 0.0 && spill.past_border_px >= border_floor
        }
        TextSpillPath::ZeroWidth => {
            spill.client_width_px == 0.0
                && spill.rect_width_px > 0.0
                && !spill.ancestor_truncates_or_transforms
        }
    }
}

// ---------------------------------------------------------------------------
// 13. clipped-overflow-container
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_clipped_overflow_container(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        CLIPPED_OVERFLOW_CONTAINER_ID,
        snapshot,
        Status::Pass,
        Severity::Advisory,
        json!({
            "min_escape_px": settings.clipped_overflow_min_escape_px,
        }),
    );

    let Some(traps) = extract_geometry_slice(
        snapshot,
        &["browser", "html"],
        Some("Server HTTP bytes lack computed overflow and positioned child context."),
        "Native surfaces follow platform clipping semantics outside clipped-overflow-container.",
        "Overflow container and positioned popover observations are unavailable.",
        |geometry| geometry.popover_clips.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let is_browser = snapshot.surface == "browser";
    let mut reported_containers: BTreeSet<String> = BTreeSet::new();

    for trap in traps {
        if !popover_trap_qualifies(trap, is_browser, settings) {
            continue;
        }
        let container_sel = trap
            .container_selector
            .clone()
            .unwrap_or_else(|| trap.container_tag.to_ascii_lowercase());
        if !reported_containers.insert(container_sel.clone()) {
            continue;
        }

        let child_sel = trap
            .child_selector
            .clone()
            .unwrap_or_else(|| trap.child_tag.to_ascii_lowercase());
        let overflow_label = if trap.overflow_value.is_empty() {
            "hidden".to_string()
        } else {
            trap.overflow_value.clone()
        };

        result.findings.push(Finding {
            check: CLIPPED_OVERFLOW_CONTAINER_ID.into(),
            severity: Severity::Advisory,
            message: format!(
                "An overflow-{overflow_label} box clips a positioned {} ({child_sel}).",
                trap.child_position.as_str()
            ),
            selector: Some(container_sel.clone()),
            target_identity: container_sel.clone(),
            file: None,
            line: trap.line.unwrap_or(0),
            snippet: trap.snippet.clone(),
            values: json!({
                "containerSelector": container_sel,
                "childSelector": child_sel,
                "position": trap.child_position.as_str(),
                "overflow": overflow_label,
            }),
            advisory: true,
        });
    }

    if !result.findings.is_empty() {
        result.status = Status::Advisory;
    }
    result
}

fn popover_trap_qualifies(
    trap: &PopoverClipTrap,
    is_browser: bool,
    settings: &RuleSettings,
) -> bool {
    if trap.clipped_axes == ClippedAxes::None
        || trap.container_scrolls_any_axis
        || !trap.container_generates_box
        || trap.deferred_to_nearer
    {
        return false;
    }

    let container_tag = trap.container_tag.to_ascii_lowercase();
    if matches!(container_tag.as_str(), "html" | "body") {
        return false;
    }
    if trap.is_intentional_viewport
        || has_viewport_ident(&trap.container_ident)
        || has_viewport_ident(&trap.direct_child_ident)
        || trap.aria_roledescription.split_whitespace().any(|word| {
            word.eq_ignore_ascii_case("carousel") || word.eq_ignore_ascii_case("slider")
        })
    {
        return false;
    }
    if is_browser && trap.is_page_shell {
        return false;
    }

    if trap.child_position == PopoverPosition::Other
        || !trap.is_popover_layer
        || (is_browser && trap.is_modal)
    {
        return false;
    }

    let child_tag = trap.child_tag.to_ascii_lowercase();
    let decorative = trap.is_decorative_role_or_hidden
        || DECORATIVE_TAGS.contains(&child_tag.as_str())
        || (has_decorative_ident(&trap.child_ident) && !trap.has_substantive_content);
    if decorative || has_viewport_ident(&trap.child_ident) {
        return false;
    }

    let escapes = if is_browser {
        trap.escape_px.map_or(trap.inset_implies_escape, |px| {
            px > settings.clipped_overflow_min_escape_px
        })
    } else {
        trap.inset_implies_escape
    };
    if !escapes {
        return false;
    }

    if is_browser {
        if trap.scroller_between_owns_child
            || trap.child_unpainted_inside
            || trap.container_unpainted
        {
            return false;
        }
        if trap.child_position == PopoverPosition::Fixed && !trap.fixed_box_clippable {
            return false;
        }
    }

    true
}
