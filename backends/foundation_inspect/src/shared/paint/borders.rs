//! Evaluate border, glow, and shadow rules.
//!
//! Covers `side-tab`, `border-accent-on-rounded`, `dark-glow`,
//! `gpt-thin-border-wide-shadow`, and `hard-offset-shadow`.
//!
//! Adapted from Impeccable, Apache-2.0, copyright Paul Bakaus.
//! <https://github.com/pbakaus/impeccable>

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{
    channel_spread, color_to_hex, composite_color_over, extract_paint_slice, format_number,
    hue_degrees, lightness_saturation, parse_css_color, relative_luminance, rgb_to_oklch_lc,
    split_top_level, RgbaColor,
};
use crate::shared::geometry::BoxRect;
use crate::shared::{CheckResult, Finding, RuleSettings, Severity, Snapshot, Status};

pub(crate) const SIDE_TAB_ID: &str = "side-tab";
pub(crate) const BORDER_ACCENT_ON_ROUNDED_ID: &str = "border-accent-on-rounded";
pub(crate) const DARK_GLOW_ID: &str = "dark-glow";
pub(crate) const GPT_THIN_BORDER_WIDE_SHADOW_ID: &str = "gpt-thin-border-wide-shadow";
pub(crate) const HARD_OFFSET_SHADOW_ID: &str = "hard-offset-shadow";

const BORDER_SAFE_TAGS: &[&str] = &[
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

const SIDE_NAMES: [&str; 4] = ["top", "right", "bottom", "left"];
const FAR_CORNERS: [[usize; 2]; 4] = [[2, 3], [0, 3], [0, 1], [1, 2]];

const LENGTH_UNITS: &[&str] = &[
    "px", "em", "rem", "ex", "rex", "ch", "rch", "cap", "rcap", "ic", "ric", "lh", "rlh", "vw",
    "vh", "vi", "vb", "vmin", "vmax", "svw", "svh", "lvw", "lvh", "dvw", "dvh", "cqw", "cqh",
    "cqi", "cqb", "cqmin", "cqmax", "cm", "mm", "q", "in", "pt", "pc",
];

const fn default_true() -> bool {
    true
}

const fn default_opacity() -> f64 {
    1.0
}

// ---------------------------------------------------------------------------
// Data models for Feature 02
// ---------------------------------------------------------------------------

/// Border and corner geometry for `side-tab` and `border-accent-on-rounded`.
#[allow(
    clippy::struct_excessive_bools,
    reason = "Serialized observation contract carries independent DOM and exemption flags"
)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct BorderAccentBox {
    /// Lowercase element tag name.
    pub tag_name: String,
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional stable target identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_identity: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Border widths `[top, right, bottom, left]` in CSS pixels (px).
    pub widths_px: [f64; 4],
    /// Border colors `[top, right, bottom, left]`.
    pub colors: [Option<RgbaColor>; 4],
    /// Leading `border-radius` value in CSS px.
    pub leading_radius_px: f64,
    /// Optional four corner radii `[top-left, top-right, bottom-right, bottom-left]` in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corner_radii_px: Option<[f64; 4]>,
    /// Optional border-box dimensions `[width, height]` in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub box_size_px: Option<[f64; 2]>,
    /// Whether the element sits inside a live-region status role.
    pub status_context: bool,
    /// Whether the element sits inside a tab or active navigation context.
    pub tab_context: bool,
    /// Whether the element is a `span` that paints its own background.
    pub badge_like: bool,
    /// Whether the element is unpainted at rest on the browser surface.
    pub unpainted: bool,
}

/// Alternate CSS stripe forms detected by `side-tab`.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum StripeForm {
    /// A `::before` or `::after` pseudo-element stripe.
    #[default]
    Pseudo,
    /// An inset `box-shadow` stripe.
    InsetShadow,
    /// An empty dedicated stripe child element.
    StripeChild,
    /// A table or ARIA row or cell stripe.
    RowStripe,
}

/// One non-border stripe declaration evaluated by `side-tab`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct StripeDeclaration {
    /// Which stripe form this declaration represents.
    pub form: StripeForm,
    /// Edge name (`left`, `right`, `top`, `bottom`).
    pub side: String,
    /// Stripe thickness in CSS px.
    pub width_px: f64,
    /// Parsed stripe color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<RgbaColor>,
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
    /// Optional declared container width in CSS px.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub container_width_px: Option<f64>,
    /// Whether the selector targets a hover, selection, or current state.
    pub is_state_or_selection: bool,
    /// Whether a row stripe carries a status marker or paints nothing else.
    pub has_status_marker_or_stripe_only: bool,
    /// Optional far-corner radii `[a, b]` for browser rounded-away gating.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub far_corners_px: Option<[f64; 2]>,
}

/// Shadow property kind for `dark-glow`.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ShadowProperty {
    /// CSS `box-shadow`.
    #[default]
    BoxShadow,
    /// CSS `text-shadow`.
    TextShadow,
}

impl ShadowProperty {
    const fn as_str(self) -> &'static str {
        match self {
            Self::BoxShadow => "box-shadow",
            Self::TextShadow => "text-shadow",
        }
    }
}

/// One parsed shadow layer.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct ShadowLayerSample {
    /// Whether the layer uses the `inset` keyword.
    pub is_inset: bool,
    /// Horizontal offset in CSS px.
    pub offset_x_px: f64,
    /// Vertical offset in CSS px.
    pub offset_y_px: f64,
    /// Blur radius in CSS px.
    pub blur_px: f64,
    /// Spread radius in CSS px (`0.0` for `text-shadow`).
    pub spread_px: f64,
    /// Parsed shadow color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<RgbaColor>,
}

/// One shadow-casting element for `dark-glow`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct ShadowElementSample {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional stable target identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_identity: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Shadow property (`box-shadow` or `text-shadow`).
    pub property: ShadowProperty,
    /// Parsed shadow layers in declaration order.
    #[serde(default)]
    pub layers: Vec<ShadowLayerSample>,
    /// Effective element opacity (`0.0..=1.0`).
    #[serde(default = "default_opacity")]
    pub opacity: f64,
    /// Optional measured border-box `[width, height]` in CSS px (browser only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub element_size_px: Option<[f64; 2]>,
    /// Optional resolved surface color the shadow lands on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surface_color: Option<RgbaColor>,
    /// Optional explicit dark-ground flag (`None` falls back to `surface_color` luminance).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surface_is_dark: Option<bool>,
    /// Whether the element is hidden or invisible.
    pub hidden_or_invisible: bool,
    /// Whether the rule is waived on this element.
    pub ignored: bool,
}

impl Default for ShadowElementSample {
    fn default() -> Self {
        Self {
            selector: None,
            target_identity: None,
            line: None,
            property: ShadowProperty::BoxShadow,
            layers: Vec::new(),
            opacity: 1.0,
            element_size_px: None,
            surface_color: None,
            surface_is_dark: None,
            hidden_or_invisible: false,
            ignored: false,
        }
    }
}

/// One candidate card inside a row for `gpt-thin-border-wide-shadow`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct HairlineHaloCard {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional stable target identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_identity: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Four border widths `[top, right, bottom, left]` in CSS px.
    pub widths_px: [f64; 4],
    /// Four border colors `[top, right, bottom, left]`.
    pub colors: [Option<RgbaColor>; 4],
    /// Parsed `box-shadow` layers on this card.
    #[serde(default)]
    pub shadows: Vec<ShadowLayerSample>,
    /// Optional measured bounds for 25 percent card-size comparison.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bounds_px: Option<BoxRect>,
    /// Whether the card paints at rest.
    #[serde(default = "default_true")]
    pub paints_at_rest: bool,
    /// Optional resolved painted surface under the card.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surface_color: Option<RgbaColor>,
    /// Optional element own fill color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub own_bg_color: Option<RgbaColor>,
}

impl Default for HairlineHaloCard {
    fn default() -> Self {
        Self {
            selector: None,
            target_identity: None,
            line: None,
            widths_px: [0.0; 4],
            colors: [None; 4],
            shadows: Vec::new(),
            bounds_px: None,
            paints_at_rest: true,
            surface_color: None,
            own_bg_color: None,
        }
    }
}

/// One row of sibling cards evaluated by `gpt-thin-border-wide-shadow`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct HairlineHaloRow {
    /// Comparable candidate cards in one row.
    #[serde(default)]
    pub cards: Vec<HairlineHaloCard>,
}

/// One element's raw `box-shadow` declaration for `hard-offset-shadow`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct HardOffsetShadowSample {
    /// Optional selector reported in findings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector: Option<String>,
    /// Optional stable target identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_identity: Option<String>,
    /// Optional one-based source line number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
    /// Raw CSS `box-shadow` declaration string.
    pub box_shadow: String,
    /// Resolved `currentColor` fallback for shadow layers omitting a color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_color: Option<RgbaColor>,
    /// Effective element opacity (`0.0..=1.0`).
    #[serde(default = "default_opacity")]
    pub opacity: f64,
    /// Whether the element or an ancestor is hidden or collapsed.
    pub hidden_or_invisible: bool,
    /// Whether `data-impeccable-ignore="hard-offset-shadow"` waives this element.
    pub ignored: bool,
}

impl Default for HardOffsetShadowSample {
    fn default() -> Self {
        Self {
            selector: None,
            target_identity: None,
            line: None,
            box_shadow: String::new(),
            current_color: None,
            opacity: 1.0,
            hidden_or_invisible: false,
            ignored: false,
        }
    }
}

// ---------------------------------------------------------------------------
// Shared border helpers for side-tab and border-accent-on-rounded
// ---------------------------------------------------------------------------

fn is_circle_box(item: &BorderAccentBox, max_aspect: f64) -> bool {
    let (Some([w, h]), Some(corners)) = (item.box_size_px, item.corner_radii_px) else {
        return false;
    };
    if !(w > 0.0 && h > 0.0) || w.max(h) > w.min(h) * max_aspect {
        return false;
    }
    let half = w.min(h) / 2.0;
    corners.iter().all(|&r| r >= half - 0.5)
}

fn is_rounded_away(corner_radii: Option<[f64; 4]>, side_index: usize, min_radius_px: f64) -> bool {
    let Some(corners) = corner_radii else {
        return true;
    };
    let [a, b] = FAR_CORNERS[side_index];
    corners[a] >= min_radius_px && corners[b] >= min_radius_px
}

fn box_should_skip(item: &BorderAccentBox, is_browser: bool, settings: &RuleSettings) -> bool {
    let tag = item.tag_name.to_ascii_lowercase();
    if is_browser {
        if BORDER_SAFE_TAGS.contains(&tag.as_str()) {
            return true;
        }
        if item.unpainted {
            return true;
        }
        if let Some([w, h]) = item.box_size_px {
            if w < settings.border_browser_min_box_px || h < settings.border_browser_min_box_px {
                return true;
            }
        }
    } else {
        let span_badge = tag == "span" && item.badge_like;
        if BORDER_SAFE_TAGS.contains(&tag.as_str()) && !span_badge {
            return true;
        }
    }
    item.status_context || is_circle_box(item, settings.circle_max_aspect)
}

// ---------------------------------------------------------------------------
// 6. side-tab
// ---------------------------------------------------------------------------

#[allow(
    clippy::too_many_lines,
    reason = "Evaluates border, pseudo, inset-shadow, stripe-child, and row-stripe forms"
)]
pub(crate) fn evaluate_side_tab(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        SIDE_TAB_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "side_accent_min_radius_px": settings.side_accent_min_radius_px,
            "border_accent_min_width_px": settings.border_accent_min_width_px,
            "border_neutral_spread": settings.border_neutral_spread,
        }),
    );

    let Some(boxes) = extract_paint_slice(
        snapshot,
        &["server", "browser", "html", "svg"],
        None,
        "Native surfaces do not define CSS rounded side-tab borders.",
        "Border box observations are unavailable.",
        |paint| paint.border_boxes.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let is_browser = snapshot.surface == "browser";

    for (idx, item) in boxes.iter().enumerate() {
        if box_should_skip(item, is_browser, settings) {
            continue;
        }
        let tag = item.tag_name.to_ascii_lowercase();
        let span_badge = tag == "span" && item.badge_like;
        let target_id = item
            .target_identity
            .clone()
            .or_else(|| item.selector.clone())
            .unwrap_or_else(|| format!("border-box-{idx}"));

        for side in 0..4 {
            let width = item.widths_px[side];
            let Some(color) = item.colors[side] else {
                continue;
            };
            if width < 1.0 || channel_spread(color) < settings.border_neutral_spread {
                continue;
            }
            let max_other = (0..4)
                .filter(|&other| other != side)
                .map(|other| item.widths_px[other])
                .fold(0.0_f64, f64::max);
            if !(width >= settings.border_accent_min_width_px
                && (max_other <= 1.0 || width >= max_other * 2.0))
            {
                continue;
            }
            let side_name = SIDE_NAMES[side];
            let is_horizontal_edge = side == 1 || side == 3;
            let width_text = format_number(width);
            let radius_text = format_number(item.leading_radius_px);

            if is_horizontal_edge {
                if span_badge
                    || !is_rounded_away(
                        item.corner_radii_px,
                        side,
                        settings.side_accent_min_radius_px,
                    )
                {
                    continue;
                }
                let snippet = if item.leading_radius_px > 0.0 {
                    Some(format!(
                        "border-{side_name}: {width_text}px + border-radius: {radius_text}px"
                    ))
                } else if width >= settings.side_tab_square_min_width_px {
                    Some(format!("border-{side_name}: {width_text}px"))
                } else if let Some(corners) = item.corner_radii_px {
                    let [a, b] = FAR_CORNERS[side];
                    let far = corners[a].min(corners[b]);
                    if far > 0.0 {
                        Some(format!(
                            "border-{side_name}: {width_text}px + border-radius: {}px",
                            format_number(far)
                        ))
                    } else {
                        None
                    }
                } else {
                    None
                };

                if let Some(snippet_text) = snippet {
                    result.findings.push(Finding {
                        check: SIDE_TAB_ID.into(),
                        severity: Severity::Warning,
                        message: format!(
                            "A {width_text}px colored {side_name} border sits on a card rounded away from it."
                        ),
                        selector: item.selector.clone(),
                        target_identity: target_id.clone(),
                        file: None,
                        line: item.line.unwrap_or(0),
                        snippet: Some(snippet_text),
                        values: json!({
                            "form": "border",
                            "side": side_name,
                            "widthPx": width,
                            "radiusPx": item.leading_radius_px,
                        }),
                        advisory: false,
                    });
                }
            } else if !(item.tab_context
                || (item.leading_radius_px > 0.0 && width >= settings.border_accent_min_width_px))
                && width >= settings.side_tab_square_min_width_px
                && width <= settings.side_tab_stripe_max_width_px
                && is_rounded_away(
                    item.corner_radii_px,
                    side,
                    settings.side_accent_min_radius_px,
                )
            {
                result.findings.push(Finding {
                    check: SIDE_TAB_ID.into(),
                    severity: Severity::Warning,
                    message: format!(
                        "A {width_text}px colored {side_name} stripe sits on a rounded box."
                    ),
                    selector: item.selector.clone(),
                    target_identity: target_id.clone(),
                    file: None,
                    line: item.line.unwrap_or(0),
                    snippet: Some(format!("border-{side_name}: {width_text}px")),
                    values: json!({
                        "form": "border",
                        "side": side_name,
                        "widthPx": width,
                        "radiusPx": item.leading_radius_px,
                    }),
                    advisory: false,
                });
            }
        }
    }

    // Evaluate non-border stripe forms (pseudo-element, inset shadow, stripe child, row stripe).
    if let Some(paint) = snapshot.paint.as_deref() {
        for (idx, stripe) in paint.stripe_declarations.iter().enumerate() {
            if stripe.is_state_or_selection {
                continue;
            }
            let Some(color) = stripe.color else {
                continue;
            };
            if channel_spread(color) < settings.border_neutral_spread {
                continue;
            }
            let (min_w, max_w, min_alpha, form_name) = match stripe.form {
                StripeForm::Pseudo => (
                    settings.side_tab_square_min_width_px,
                    settings.side_tab_stripe_max_width_px,
                    0.1,
                    "pseudo",
                ),
                StripeForm::InsetShadow => (
                    settings.side_tab_square_min_width_px,
                    settings.side_tab_stripe_max_width_px,
                    0.1,
                    "inset-shadow",
                ),
                StripeForm::StripeChild => (
                    settings.border_accent_min_width_px,
                    settings.side_tab_stripe_max_width_px,
                    0.1,
                    "stripe-child",
                ),
                StripeForm::RowStripe => (
                    settings.row_stripe_min_width_px,
                    settings.row_stripe_max_width_px,
                    0.1,
                    "row-stripe",
                ),
            };

            if stripe.width_px < min_w || stripe.width_px > max_w {
                continue;
            }
            if matches!(stripe.form, StripeForm::StripeChild) {
                if color.alpha_or_one() <= min_alpha {
                    continue;
                }
            } else if color.alpha_or_one() < min_alpha {
                continue;
            }
            if matches!(stripe.form, StripeForm::InsetShadow | StripeForm::RowStripe)
                && stripe
                    .container_width_px
                    .is_some_and(|w| w <= settings.stripe_min_container_width_px)
            {
                continue;
            }
            if matches!(stripe.form, StripeForm::RowStripe) {
                let (_, oklch_chroma) = rgb_to_oklch_lc(color);
                if oklch_chroma < settings.row_stripe_min_oklch_chroma
                    || !stripe.has_status_marker_or_stripe_only
                {
                    continue;
                }
            }
            if is_browser {
                if let Some([a, b]) = stripe.far_corners_px {
                    if a < settings.side_accent_min_radius_px
                        || b < settings.side_accent_min_radius_px
                    {
                        continue;
                    }
                }
            }

            let target_id = stripe
                .target_identity
                .clone()
                .or_else(|| stripe.selector.clone())
                .unwrap_or_else(|| format!("stripe-{idx}"));
            let width_text = format_number(stripe.width_px);
            let side = if stripe.side.is_empty() {
                "left"
            } else {
                stripe.side.as_str()
            };
            let snippet = stripe
                .snippet
                .clone()
                .unwrap_or_else(|| format!("{form_name} {width_text}px stripe ({side} edge)"));
            result.findings.push(Finding {
                check: SIDE_TAB_ID.into(),
                severity: Severity::Warning,
                message: format!(
                    "A {width_text}px colored {form_name} stripe sits on the {side} edge."
                ),
                selector: stripe.selector.clone(),
                target_identity: target_id,
                file: None,
                line: stripe.line.unwrap_or(0),
                snippet: Some(snippet),
                values: json!({
                    "form": form_name,
                    "side": side,
                    "widthPx": stripe.width_px,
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
// 7. border-accent-on-rounded
// ---------------------------------------------------------------------------

pub(crate) fn evaluate_border_accent_on_rounded(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        BORDER_ACCENT_ON_ROUNDED_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "border_accent_min_width_px": settings.border_accent_min_width_px,
            "border_neutral_spread": settings.border_neutral_spread,
            "circle_max_aspect": settings.circle_max_aspect,
        }),
    );

    let Some(boxes) = extract_paint_slice(
        snapshot,
        &["server", "browser", "html", "svg"],
        None,
        "Native surfaces do not define CSS rounded top or bottom border accents.",
        "Border box observations are unavailable.",
        |paint| paint.border_boxes.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    let is_browser = snapshot.surface == "browser";

    for (idx, item) in boxes.iter().enumerate() {
        if box_should_skip(item, is_browser, settings) || item.leading_radius_px <= 0.0 {
            continue;
        }
        let target_id = item
            .target_identity
            .clone()
            .or_else(|| item.selector.clone())
            .unwrap_or_else(|| format!("border-box-{idx}"));

        for side in [0usize, 2usize] {
            let width = item.widths_px[side];
            let Some(color) = item.colors[side] else {
                continue;
            };
            if width < settings.border_accent_min_width_px
                || channel_spread(color) < settings.border_neutral_spread
            {
                continue;
            }
            let max_other = (0..4)
                .filter(|&other| other != side)
                .map(|other| item.widths_px[other])
                .fold(0.0_f64, f64::max);
            if !(max_other <= 1.0 || width >= max_other * 2.0) {
                continue;
            }
            let side_name = SIDE_NAMES[side];
            let width_text = format_number(width);
            let radius_text = format_number(item.leading_radius_px);
            result.findings.push(Finding {
                check: BORDER_ACCENT_ON_ROUNDED_ID.into(),
                severity: Severity::Warning,
                message: format!(
                    "A {width_text}px colored {side_name} band sits on a box rounded {radius_text}px."
                ),
                selector: item.selector.clone(),
                target_identity: target_id.clone(),
                file: None,
                line: item.line.unwrap_or(0),
                snippet: Some(format!(
                    "border-{side_name}: {width_text}px + border-radius: {radius_text}px"
                )),
                values: json!({
                    "side": side_name,
                    "widthPx": width,
                    "radiusPx": item.leading_radius_px,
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
// 8. dark-glow
// ---------------------------------------------------------------------------

fn hue_distance(a: f64, b: f64) -> f64 {
    let diff = (a - b).abs() % 360.0;
    diff.min(360.0 - diff)
}

fn compute_glow_surface_lift(
    layers: &[ShadowLayerSample],
    surface: RgbaColor,
    opacity: f64,
    settings: &RuleSettings,
) -> f64 {
    layers
        .iter()
        .filter_map(|layer| {
            let color = layer.color?;
            if channel_spread(color) < settings.border_neutral_spread {
                return None;
            }
            let strength = layer.blur_px * color.alpha_or_one() * opacity;
            if strength < settings.glow_min_strength_px / 2.0 {
                return None;
            }
            let is_offset = layer.offset_x_px != 0.0 || layer.offset_y_px != 0.0;
            let is_shade = is_offset
                && lightness_saturation(color).0 < settings.glow_shade_max_lightness
                && relative_luminance(color) < relative_luminance(surface)
                && channel_spread(surface) >= settings.border_neutral_spread
                && hue_distance(hue_degrees(color), hue_degrees(surface))
                    <= settings.glow_shade_max_hue_distance;
            if is_shade {
                return Some(0.0);
            }
            let diff = (color.r - surface.r)
                .abs()
                .max((color.g - surface.g).abs())
                .max((color.b - surface.b).abs());
            Some(0.5 * color.alpha_or_one() * opacity * diff)
        })
        .sum()
}

#[allow(
    clippy::too_many_lines,
    reason = "Evaluates chroma, blur, perceptibility, scale, lift, and dark-ground gates"
)]
pub(crate) fn evaluate_dark_glow(snapshot: &Snapshot, settings: &RuleSettings) -> CheckResult {
    let mut result = CheckResult::new(
        DARK_GLOW_ID,
        snapshot,
        Status::Pass,
        Severity::Warning,
        json!({
            "glow_min_blur_px": settings.glow_min_blur_px,
            "glow_min_strength_px": settings.glow_min_strength_px,
            "glow_max_area_ratio": settings.glow_max_area_ratio,
            "glow_min_lift": settings.glow_min_lift,
            "dark_ground_max_luminance": settings.dark_ground_max_luminance,
        }),
    );

    let Some(samples) = extract_paint_slice(
        snapshot,
        &["server", "browser", "html", "native"],
        None,
        "SVG filter drop shadows do not use CSS box-shadow or text-shadow glow rules.",
        "Shadow layer observations are unavailable.",
        |paint| paint.shadow_samples.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    for (idx, sample) in samples.iter().enumerate() {
        if sample.hidden_or_invisible || sample.ignored || sample.layers.is_empty() {
            continue;
        }
        let target_id = sample
            .target_identity
            .clone()
            .or_else(|| sample.selector.clone())
            .unwrap_or_else(|| format!("shadow-el-{idx}"));
        let opacity = if sample.opacity.is_finite() {
            sample.opacity.clamp(0.0, 1.0)
        } else {
            1.0
        };
        let on_dark_bg = sample
            .surface_is_dark
            .or_else(|| {
                sample
                    .surface_color
                    .map(|surface| relative_luminance(surface) < settings.dark_ground_max_luminance)
            })
            .unwrap_or(false);
        let surface_lift = sample
            .surface_color
            .map(|surface| compute_glow_surface_lift(&sample.layers, surface, opacity, settings));

        for layer in &sample.layers {
            let Some(color) = layer.color else {
                continue;
            };
            if channel_spread(color) < settings.border_neutral_spread {
                continue;
            }
            if layer.blur_px <= settings.glow_min_blur_px {
                continue;
            }
            let extent = layer.blur_px / 2.0 + layer.spread_px;
            if extent <= 0.0 {
                continue;
            }
            let ink_alpha = color.alpha_or_one() * opacity;
            if layer.blur_px * ink_alpha < settings.glow_min_strength_px {
                continue;
            }
            if let Some([width, height]) = sample.element_size_px {
                let area = width * height;
                if area <= 0.0 {
                    continue;
                }
                let lit_area = (width + 2.0 * extent) * (height + 2.0 * extent) - area;
                if lit_area > area * settings.glow_max_area_ratio {
                    continue;
                }
                if surface_lift.is_some_and(|lift| lift < settings.glow_min_lift) {
                    continue;
                }
            }

            let zero_offset = layer.offset_x_px == 0.0 && layer.offset_y_px == 0.0;
            if !zero_offset && !on_dark_bg {
                continue;
            }
            let hex = color_to_hex(color);
            let prop = sample.property.as_str();
            let snippet = if zero_offset {
                format!("Zero-offset {prop} glow ({hex})")
            } else {
                format!("Colored {prop} glow ({hex}) on dark background")
            };
            result.findings.push(Finding {
                check: DARK_GLOW_ID.into(),
                severity: Severity::Warning,
                message: "A chromatic shadow glow reads as an AI dark-mode accent.".into(),
                selector: sample.selector.clone(),
                target_identity: target_id,
                file: None,
                line: sample.line.unwrap_or(0),
                snippet: Some(snippet),
                values: json!({
                    "property": prop,
                    "color": hex,
                    "offsetX": layer.offset_x_px,
                    "offsetY": layer.offset_y_px,
                    "blurPx": layer.blur_px,
                }),
                advisory: false,
            });
            break;
        }
    }

    if !result.findings.is_empty() {
        result.status = Status::Fail;
        result.severity = Severity::Warning;
    }

    result
}

// ---------------------------------------------------------------------------
// 9. gpt-thin-border-wide-shadow
// ---------------------------------------------------------------------------

fn paint_shows_over(paint: RgbaColor, surface: RgbaColor, min_delta: f64) -> bool {
    let over = composite_color_over(paint, surface);
    let delta = (over.r - surface.r)
        .abs()
        .max((over.g - surface.g).abs())
        .max((over.b - surface.b).abs());
    delta >= min_delta
}

fn card_hairline_halo_pair(card: &HairlineHaloCard, settings: &RuleSettings) -> Option<(f64, f64)> {
    if !card.paints_at_rest {
        return None;
    }
    let fill = match (card.surface_color, card.own_bg_color) {
        (Some(surface), Some(own_bg)) if own_bg.alpha_or_one() > settings.faint_paint_alpha => {
            Some(composite_color_over(own_bg, surface))
        }
        (Some(surface), _) => Some(surface),
        (None, _) => None,
    };

    let mut hairline_count = 0u32;
    let mut max_hairline = 0.0_f64;
    for side in 0..4 {
        let width = card.widths_px[side];
        if width <= 0.0 || width > settings.gpt_hairline_max_px {
            continue;
        }
        let Some(color) = card.colors[side] else {
            continue;
        };
        if color.alpha_or_one() < settings.gpt_hairline_min_alpha {
            continue;
        }
        if let Some(base) = fill {
            if !paint_shows_over(color, base, settings.gpt_visible_edge_channel_delta) {
                continue;
            }
        }
        hairline_count += 1;
        max_hairline = max_hairline.max(width);
    }
    if hairline_count < settings.gpt_hairline_min_sides {
        return None;
    }

    let mut max_halo_blur: Option<f64> = None;
    for layer in &card.shadows {
        if layer.is_inset {
            continue;
        }
        let alpha = layer.color.map_or(1.0, RgbaColor::alpha_or_one);
        if alpha < settings.gpt_halo_min_alpha {
            continue;
        }
        let adjusted_blur = layer.blur_px + layer.spread_px.min(0.0);
        if adjusted_blur < settings.gpt_halo_min_blur_px {
            continue;
        }
        if let (Some(surface), Some(color)) = (card.surface_color, layer.color) {
            if !paint_shows_over(color, surface, settings.gpt_visible_edge_channel_delta) {
                continue;
            }
        }
        max_halo_blur = Some(max_halo_blur.map_or(layer.blur_px, |prev| prev.max(layer.blur_px)));
    }

    max_halo_blur.map(|blur| (max_hairline, blur))
}

fn cards_comparable(a: &HairlineHaloCard, b: &HairlineHaloCard, tolerance: f64) -> bool {
    let (Some(ra), Some(rb)) = (a.bounds_px, b.bounds_px) else {
        return true;
    };
    if !ra.has_area() || !rb.has_area() {
        return false;
    }
    let width_ok = (ra.width - rb.width).abs() / ra.width.max(rb.width) <= tolerance;
    let height_ok = (ra.height - rb.height).abs() / ra.height.max(rb.height) <= tolerance;
    width_ok && height_ok
}

pub(crate) fn evaluate_gpt_thin_border_wide_shadow(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        GPT_THIN_BORDER_WIDE_SHADOW_ID,
        snapshot,
        Status::Pass,
        Severity::Advisory,
        json!({
            "gpt_hairline_max_px": settings.gpt_hairline_max_px,
            "gpt_halo_min_blur_px": settings.gpt_halo_min_blur_px,
            "gpt_border_shadow_min_row": settings.gpt_border_shadow_min_row,
            "gpt_border_shadow_size_tolerance": settings.gpt_border_shadow_size_tolerance,
        }),
    );

    let Some(rows) = extract_paint_slice(
        snapshot,
        &["browser", "html"],
        Some("Server HTTP capture lacks computed card row layout and sizes."),
        "Surface does not support hairline-and-halo card row checks.",
        "Hairline-and-halo card row observations are unavailable.",
        |paint| paint.hairline_halo_rows.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    for (row_idx, row) in rows.iter().enumerate() {
        let pairs: Vec<Option<(f64, f64)>> = row
            .cards
            .iter()
            .map(|card| card_hairline_halo_pair(card, settings))
            .collect();

        for (card_idx, card) in row.cards.iter().enumerate() {
            let Some((border_px, blur_px)) = pairs[card_idx] else {
                continue;
            };
            let mut row_size = 1u32;
            for (mate_idx, mate) in row.cards.iter().enumerate() {
                if mate_idx == card_idx || pairs[mate_idx].is_none() {
                    continue;
                }
                if cards_comparable(card, mate, settings.gpt_border_shadow_size_tolerance) {
                    row_size += 1;
                }
            }
            if row_size < settings.gpt_border_shadow_min_row {
                continue;
            }
            let target_id = card
                .target_identity
                .clone()
                .or_else(|| card.selector.clone())
                .unwrap_or_else(|| format!("row-{row_idx}-card-{card_idx}"));
            let border_text = format_number(border_px);
            let blur_rounded = blur_px.round();
            result.findings.push(Finding {
                check: GPT_THIN_BORDER_WIDE_SHADOW_ID.into(),
                severity: Severity::Advisory,
                message: format!(
                    "A {border_text}px hairline border and a {blur_rounded:.0}px shadow blur repeat across the row."
                ),
                selector: card.selector.clone(),
                target_identity: target_id,
                file: None,
                line: card.line.unwrap_or(0),
                snippet: Some(format!(
                    "border: {border_text}px + shadow blur: {blur_rounded:.0}px (row of {row_size})"
                )),
                values: json!({
                    "borderPx": border_px,
                    "blurPx": blur_rounded,
                    "rowSize": row_size,
                }),
                advisory: true,
            });
        }
    }

    if !result.findings.is_empty() {
        result.status = Status::Advisory;
        result.severity = Severity::Advisory;
    }

    result
}

// ---------------------------------------------------------------------------
// 10. hard-offset-shadow
// ---------------------------------------------------------------------------

fn is_length_unit(unit: &str) -> bool {
    LENGTH_UNITS
        .iter()
        .any(|known| unit.eq_ignore_ascii_case(known))
}

fn tokenize_shadow_layer(layer: &str) -> Option<Vec<&str>> {
    let mut tokens = Vec::new();
    let bytes = layer.as_bytes();
    let mut idx = 0usize;
    while idx < bytes.len() {
        while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
            idx += 1;
        }
        if idx >= bytes.len() {
            break;
        }
        let start = idx;
        let b = bytes[idx];
        if b == b'#' {
            idx += 1;
            while idx < bytes.len() && bytes[idx].is_ascii_hexdigit() {
                idx += 1;
            }
            tokens.push(&layer[start..idx]);
        } else if b.is_ascii_alphabetic() {
            while idx < bytes.len() && (bytes[idx].is_ascii_alphanumeric() || bytes[idx] == b'-') {
                idx += 1;
            }
            if idx < bytes.len() && bytes[idx] == b'(' {
                let mut depth = 0i32;
                while idx < bytes.len() {
                    if bytes[idx] == b'(' {
                        depth += 1;
                    } else if bytes[idx] == b')' {
                        depth -= 1;
                        idx += 1;
                        if depth == 0 {
                            break;
                        }
                        continue;
                    }
                    idx += 1;
                }
                if depth != 0 {
                    return None;
                }
            }
            tokens.push(&layer[start..idx]);
        } else if b == b'-' || b == b'+' || b == b'.' || b.is_ascii_digit() {
            if b == b'-' || b == b'+' {
                idx += 1;
            }
            let mut has_digit = false;
            while idx < bytes.len() && bytes[idx].is_ascii_digit() {
                has_digit = true;
                idx += 1;
            }
            if idx < bytes.len() && bytes[idx] == b'.' {
                idx += 1;
                while idx < bytes.len() && bytes[idx].is_ascii_digit() {
                    has_digit = true;
                    idx += 1;
                }
            }
            if !has_digit {
                return None;
            }
            while idx < bytes.len() && bytes[idx].is_ascii_alphabetic() {
                idx += 1;
            }
            tokens.push(&layer[start..idx]);
        } else {
            return None;
        }
    }
    Some(tokens)
}

fn parse_shadow_length_px(token: &str) -> Option<f64> {
    let split = token
        .find(|ch: char| !(ch.is_ascii_digit() || ch == '.' || ch == '-' || ch == '+'))
        .unwrap_or(token.len());
    if split == 0 {
        return None;
    }
    let num: f64 = token[..split].parse().ok()?;
    if !num.is_finite() {
        return None;
    }
    let unit = &token[split..];
    if unit.eq_ignore_ascii_case("px") {
        Some(num)
    } else if num == 0.0 && (unit.is_empty() || is_length_unit(unit)) {
        Some(0.0)
    } else {
        None
    }
}

fn parse_strict_shadow_layer(layer: &str, current_color: RgbaColor) -> Option<ShadowLayerSample> {
    let tokens = tokenize_shadow_layer(layer)?;
    let mut lengths = Vec::new();
    let mut color: Option<RgbaColor> = None;
    let mut is_inset = false;
    let mut lengths_closed = false;

    for token in tokens {
        if token.eq_ignore_ascii_case("inset") {
            if is_inset {
                return None;
            }
            is_inset = true;
            lengths_closed |= !lengths.is_empty();
            continue;
        }
        let first = token.as_bytes()[0];
        if first == b'-' || first == b'+' || first == b'.' || first.is_ascii_digit() {
            if lengths_closed {
                return None;
            }
            let value = parse_shadow_length_px(token)?;
            lengths.push(value);
            continue;
        }
        lengths_closed |= !lengths.is_empty();
        let parsed = if token.eq_ignore_ascii_case("currentcolor") {
            current_color
        } else {
            parse_css_color(token)?
        };
        if color.replace(parsed).is_some() {
            return None;
        }
    }

    if !(2..=4).contains(&lengths.len()) || lengths.get(2).is_some_and(|&blur| blur < 0.0) {
        return None;
    }
    Some(ShadowLayerSample {
        is_inset,
        offset_x_px: lengths[0],
        offset_y_px: lengths[1],
        blur_px: lengths.get(2).copied().unwrap_or(0.0),
        spread_px: lengths.get(3).copied().unwrap_or(0.0),
        color: Some(color.unwrap_or(current_color)),
    })
}

pub(crate) fn evaluate_hard_offset_shadow(
    snapshot: &Snapshot,
    settings: &RuleSettings,
) -> CheckResult {
    let mut result = CheckResult::new(
        HARD_OFFSET_SHADOW_ID,
        snapshot,
        Status::Pass,
        Severity::Advisory,
        json!({
            "hard_offset_min_px": settings.hard_offset_min_px,
            "hard_offset_min_alpha": settings.hard_offset_min_alpha,
        }),
    );

    let Some(samples) = extract_paint_slice(
        snapshot,
        &["browser", "html", "native"],
        Some("Server HTTP capture lacks resolved shadow opacity and visibility."),
        "SVG filters do not use CSS box-shadow declarations.",
        "Hard-offset shadow observations are unavailable.",
        |paint| paint.hard_offset_shadows.as_deref(),
        &mut result,
    ) else {
        return result;
    };

    for (idx, sample) in samples.iter().enumerate() {
        if sample.hidden_or_invisible || sample.ignored {
            continue;
        }
        let trimmed = sample.box_shadow.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") {
            continue;
        }
        let raw_layers = split_top_level(trimmed, |ch| ch == ',');
        if raw_layers.is_empty() {
            continue;
        }
        let current_color = sample
            .current_color
            .unwrap_or_else(|| RgbaColor::rgb(0.0, 0.0, 0.0));
        // Every layer must parse cleanly; a malformed layer rejects the entire declaration.
        let mut parsed_layers = Vec::with_capacity(raw_layers.len());
        let mut all_valid = true;
        for raw in &raw_layers {
            if let Some(layer) = parse_strict_shadow_layer(raw, current_color) {
                parsed_layers.push((*raw, layer));
            } else {
                all_valid = false;
                break;
            }
        }
        if !all_valid {
            continue;
        }

        let target_id = sample
            .target_identity
            .clone()
            .or_else(|| sample.selector.clone())
            .unwrap_or_else(|| format!("hard-shadow-{idx}"));

        for (raw_text, layer) in parsed_layers {
            let color_alpha = layer.color.map_or(1.0, RgbaColor::alpha_or_one);
            if layer.is_inset
                || !sample.opacity.is_finite()
                || color_alpha * sample.opacity <= settings.hard_offset_min_alpha
            {
                continue;
            }
            if layer.blur_px == 0.0
                && layer.spread_px >= 0.0
                && layer.offset_x_px.abs().max(layer.offset_y_px.abs())
                    >= settings.hard_offset_min_px
            {
                result.findings.push(Finding {
                    check: HARD_OFFSET_SHADOW_ID.into(),
                    severity: Severity::Advisory,
                    message: format!(
                        "A {}px by {}px offset shadow with no blur needs a design check.",
                        format_number(layer.offset_x_px),
                        format_number(layer.offset_y_px),
                    ),
                    selector: sample.selector.clone(),
                    target_identity: target_id,
                    file: None,
                    line: sample.line.unwrap_or(0),
                    snippet: Some(format!("box-shadow: {}", raw_text.trim())),
                    values: json!({
                        "offsetXPx": layer.offset_x_px,
                        "offsetYPx": layer.offset_y_px,
                        "blurPx": layer.blur_px,
                        "spreadPx": layer.spread_px,
                    }),
                    advisory: true,
                });
                break;
            }
        }
    }

    if !result.findings.is_empty() {
        result.status = Status::Advisory;
        result.severity = Severity::Advisory;
    }

    result
}
