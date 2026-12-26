//! Map portable layout and theme values to GPUI styles.

use super::{DesktopDirection, DesktopNode};
use foundation_theme::NativeStyleValues;
use foundation_ui_wire::{first_platform_family, Alignment, FontPlatform, LengthT, LengthUnit};
use gpui::{
    px, relative, DefiniteLength, FontFeatureTag, FontFeatures, FontWeight, Length, Pixels, Rgba,
    Styled, Toggled,
};

const MEDIUM_WIDTH: f32 = 704.0;
const WIDE_WIDTH: f32 = 1120.0;
const LARGE_WIDTH: f32 = 1568.0;

#[derive(Clone, Copy)]
pub(super) struct Viewport {
    pub(super) width: f32,
    pub(super) height: f32,
    pub(super) dark: bool,
}

pub(super) fn is_narrow(width: f32) -> bool {
    width < MEDIUM_WIDTH
}

/// A node can collapse at its own maximum compact width. Grids keep their column thresholds.
fn uses_wide_layout(node: &DesktopNode, utilities: &NativeStyleValues, viewport: Viewport) -> bool {
    value(node, utilities, "compact-max-width", viewport.dark)
        .and_then(points)
        .map_or(viewport.width >= WIDE_WIDTH, |limit| {
            px(viewport.width) > limit
        })
}

pub(super) fn hidden_in_viewport(
    node: &DesktopNode,
    utilities: &NativeStyleValues,
    viewport: Viewport,
) -> bool {
    let property = if uses_wide_layout(node, utilities, viewport) {
        "hide-wide"
    } else {
        "hide-below-wide"
    };
    value(node, utilities, property, viewport.dark) == Some("true")
}

pub(super) fn value<'a>(
    node: &DesktopNode,
    utilities: &'a NativeStyleValues,
    property: &str,
    dark: bool,
) -> Option<&'a str> {
    node.classes()
        .split_whitespace()
        .rev()
        .find_map(|class| utilities.get(class)?.get(property))
        .map(|values| values[usize::from(dark)].as_str())
}

/// Position layers and apply the leading margin after the host resolves the inherited reading direction.
pub(super) fn place_inline<E: Styled>(
    element: E,
    node: &DesktopNode,
    utilities: &NativeStyleValues,
    dark: bool,
    direction: DesktopDirection,
) -> E {
    let rtl = direction == DesktopDirection::RightToLeft;
    let element = match value(node, utilities, "align-self", dark) {
        Some("start") if rtl => element.self_end(),
        Some("end") if !rtl => element.self_end(),
        Some("start" | "end") => element.self_start(),
        Some("center") => element.self_center(),
        _ => element,
    };
    let inset = |key| {
        value(node, utilities, key, dark)
            .and_then(signed_points)
            .unwrap_or_default()
    };
    let element = match value(node, utilities, "position", dark) {
        Some("absolute-bottom-end") => {
            let layer = element.absolute().bottom(inset("bottom"));
            if rtl {
                layer.left(inset("right"))
            } else {
                layer.right(inset("right"))
            }
        }
        Some("absolute-top-start") => {
            let layer = element.absolute().top(inset("top"));
            if rtl {
                layer.right(inset("left"))
            } else {
                layer.left(inset("left"))
            }
        }
        Some("absolute-fill") => element.absolute().top_0().left_0().size_full(),
        Some("absolute-end") => {
            let top = value(node, utilities, "top", dark)
                .and_then(signed_points)
                .unwrap_or_default();
            let inset = value(node, utilities, "right", dark)
                .and_then(signed_points)
                .unwrap_or_default();
            let layer = element.absolute().top(top);
            match direction {
                DesktopDirection::LeftToRight => layer.right(inset),
                DesktopDirection::RightToLeft => layer.left(inset),
            }
        }
        Some("absolute-bottom") => element.absolute().bottom_0().left_0(),
        Some("absolute-start") => {
            let layer = element.absolute().top_0().h_full();
            match direction {
                DesktopDirection::LeftToRight => layer.left_0(),
                DesktopDirection::RightToLeft => layer.right_0(),
            }
        }
        _ => element,
    };
    let Some(margin) = value(node, utilities, "margin-inline-start", dark).and_then(signed_points)
    else {
        return element;
    };
    match direction {
        DesktopDirection::LeftToRight => element.ml(margin),
        DesktopDirection::RightToLeft => element.mr(margin),
    }
}

pub(super) fn layout<E: Styled>(
    mut element: E,
    node: &DesktopNode,
    utilities: &NativeStyleValues,
    viewport: Viewport,
    direction: DesktopDirection,
) -> E {
    let property = |key| value(node, utilities, key, viewport.dark);
    let columns = [
        (LARGE_WIDTH, "grid-columns-large"),
        (WIDE_WIDTH, "grid-columns-wide"),
        (MEDIUM_WIDTH, "grid-columns-medium"),
        (0.0, "grid-columns"),
    ]
    .into_iter()
    .filter(|(width, _)| viewport.width >= *width)
    .find_map(|(_, key)| property(key)?.parse::<u16>().ok())
    .filter(|count| *count > 0);
    if let Some(columns) = columns {
        return element.grid().grid_cols(columns).items_stretch();
    }
    if property("flex-direction") == Some("row-reverse") {
        return match direction {
            DesktopDirection::LeftToRight => element.flex_row_reverse(),
            DesktopDirection::RightToLeft => element.flex_row(),
        };
    }
    let axis = if viewport.width < MEDIUM_WIDTH {
        property("layout-narrow")
    } else {
        None
    }
    .or_else(|| {
        (!uses_wide_layout(node, utilities, viewport))
            .then(|| property("layout-below-wide"))
            .flatten()
    })
    .or_else(|| property("layout"));
    element = match axis {
        Some("horizontal") => element.flex_row(),
        Some("vertical") => element.flex_col(),
        _ => element,
    };
    element
}

pub(super) fn underline_tab<E: Styled + gpui::StatefulInteractiveElement>(
    element: E,
    node: &DesktopNode,
    utilities: &NativeStyleValues,
    dark: bool,
    selected: bool,
) -> E {
    let accent = value(node, utilities, "accent-color", dark)
        .and_then(|text| Rgba::try_from(text).ok())
        .unwrap_or_else(|| gpui::rgb(0x0024_57C5));
    let element = element.border_b(px(3.0)).aria_toggled(if selected {
        Toggled::True
    } else {
        Toggled::False
    });
    if selected {
        element
            .border_color(accent)
            .text_color(accent)
            .font_weight(FontWeight(750.0))
    } else {
        element.border_color(gpui::transparent_black())
    }
}

fn apply_dimensions<E: Styled>(mut element: E, node: &DesktopNode) -> E {
    if let Some(width) = node.width() {
        element = element.w(length(width));
    }
    if let Some(height) = node.height() {
        element = element.h(length(height));
    }
    element = match node.alignment() {
        Some(Alignment::Start) => element.items_start(),
        Some(Alignment::Center) => element.items_center(),
        Some(Alignment::End) => element.items_end(),
        Some(Alignment::Stretch) => element.items_stretch(),
        _ => element,
    };
    if let Some(spacing) = node.spacing() {
        element = element.gap(inset(spacing));
    }
    if let Some(padding) = node.padding() {
        element = element.p(inset(padding));
    }
    element
}

// A field can hold any red, green, blue and alpha value.
// A theme swatch also supplies its color for dark windows.
fn selected_fill(node: &DesktopNode, dark: bool) -> Option<Rgba> {
    node.classes().split_ascii_whitespace().find_map(|class| {
        let pair = class.strip_prefix("color-fill-")?;
        let digits = pair
            .split_once('-')
            .map_or(pair, |(light, night)| if dark { night } else { light });
        if digits.len() != 8 {
            return None;
        }
        u32::from_str_radix(digits, 16).ok().map(gpui::rgba)
    })
}

/// Order shorthand properties before axis and directional overrides.
fn property_specificity(property: &str) -> u8 {
    match property {
        "padding-narrow" | "font-size-narrow" | "width-wide" | "min-width-wide" => 1,
        "padding-horizontal"
        | "padding-vertical"
        | "margin-horizontal"
        | "margin-vertical"
        | "border-radius-top"
        | "border-radius-bottom"
        | "border-radius-left"
        | "border-radius-right" => 2,
        "padding-top"
        | "padding-right"
        | "padding-bottom"
        | "padding-left"
        | "margin-top"
        | "margin-right"
        | "margin-bottom"
        | "margin-left"
        | "border-top-width"
        | "border-right-width"
        | "border-bottom-width"
        | "border-left-width"
        | "top-rule-width" => 3,
        _ => 0,
    }
}

pub(super) fn apply<E: Styled>(
    element: E,
    node: &DesktopNode,
    utilities: &NativeStyleValues,
    viewport: Viewport,
) -> E {
    let mut element = apply_dimensions(element, node);

    for class in node.classes().split_whitespace() {
        if matches!(class, "kit-dp-tabular" | "tabular-nums") {
            element = element.font_features(tabular_nums_features());
        }
        let Some(properties) = utilities.get(class) else {
            continue;
        };
        let mut ordered: Vec<_> = properties.iter().collect();
        ordered.sort_by_key(|(property, _)| property_specificity(property.as_str()));
        for (property, values) in ordered {
            let value = values[usize::from(viewport.dark)].as_str();
            let property = property.as_str();
            element = match property {
                "background" | "color" | "border-color" | "top-rule-color" => {
                    if let Ok(color) = Rgba::try_from(value) {
                        match property {
                            "background" => element.bg(color),
                            "color" => element.text_color(color),
                            _ => element.border_color(color),
                        }
                    } else {
                        element
                    }
                }
                "hide-disabled" if value == "true" && !node.is_enabled() => element.hidden(),
                "visually-hidden" if value == "true" => {
                    element.absolute().opacity(0.0).w(px(1.0)).h(px(1.0))
                }
                "opacity" => match value.parse::<f32>() {
                    Ok(alpha) if (0.0..=1.0).contains(&alpha) => element.opacity(alpha),
                    _ => element,
                },
                "box-shadow" if value == "small" => element.shadow_sm(),
                "box-shadow" if value == "dialog" => element.shadow(dialog_shadow()),
                "fill-width" if value == "true" => element.w_full(),
                "flex-shrink" => match value.parse::<f32>() {
                    Ok(shrink) if shrink.is_finite() && shrink >= 0. => element.flex_shrink(shrink),
                    _ => element,
                },
                "border-style" if value == "dashed" => element.border_dashed(),
                "overflow" if value == "hidden" => element.overflow_hidden(),
                "width-percent" => match value.parse::<f32>() {
                    Ok(percent) if (0.0..=100.0).contains(&percent) => {
                        element.w(relative(percent / 100.))
                    }
                    _ => element,
                },
                "flex-wrap" if value == "wrap" => element.flex_wrap(),
                "fill-height" if value == "true" => element.h_full(),
                "fill-height-wide"
                    if uses_wide_layout(node, utilities, viewport) && value == "true" =>
                {
                    element.h_full()
                }
                "text-overflow" if value == "ellipsis" => element.truncate(),
                "text-align" if value == "center" => element.text_center(),
                "text-align" if value == "right" => element.text_right(),
                "width-share" if viewport.width >= MEDIUM_WIDTH => match value.parse::<f32>() {
                    Ok(share) if share.is_finite() && share > 0.0 => {
                        element.flex_basis(px(0.0)).flex_grow(share)
                    }
                    _ => element,
                },
                "flex-grow" => match value.parse::<f32>() {
                    Ok(grow) if grow.is_finite() && grow >= 0.0 => element.flex_grow(grow),
                    _ => element,
                },
                "font-family" => {
                    let family = first_platform_family(value, FontPlatform::current())
                        .map_or_else(|| value.to_owned(), std::borrow::Cow::into_owned);
                    element.font_family(family)
                }
                "font-weight" => match value.parse::<f32>() {
                    Ok(weight) if weight.is_finite() => element.font_weight(FontWeight(weight)),
                    _ => element,
                },
                "font-variant-numeric" if value == "tabular-nums" => {
                    element.font_features(tabular_nums_features())
                }
                "justify-content" if value == "start" => element.justify_start(),
                "justify-content" if value == "center" => element.justify_center(),
                "justify-content" if value == "end" => element.justify_end(),
                "justify-content" if value == "space-between" => element.justify_between(),
                "align-items" if value == "center" => element.items_center(),
                "max-width" | "max-height" => match Length::try_from(value) {
                    Ok(cap) if property == "max-width" => element.max_w(cap),
                    Ok(cap) => element.max_h(cap),
                    Err(_) => element,
                },
                "padding-narrow" | "font-size-narrow" if viewport.width >= MEDIUM_WIDTH => element,
                _ => match points(value) {
                    Some(size) => apply_points(element, node, utilities, viewport, property, size),
                    None => element,
                },
            };
        }
    }

    apply_fill(element, node, utilities, viewport.dark)
}

/// Enable OpenType tabular digits so numeric strings align in fixed-width columns.
fn tabular_nums_features() -> FontFeatures {
    FontFeatures::new([(FontFeatureTag::expect_valid(*b"tnum"), 1)])
}

/// Return the two-layer shadow that modal dialogs use.
fn dialog_shadow() -> Vec<gpui::BoxShadow> {
    vec![
        gpui::BoxShadow {
            color: gpui::hsla(0., 0., 0., 0.1),
            offset: gpui::point(gpui::px(0.), gpui::px(20.)),
            blur_radius: gpui::px(25.),
            spread_radius: gpui::px(-5.),
            inset: false,
        },
        gpui::BoxShadow {
            color: gpui::hsla(0., 0., 0., 0.1),
            offset: gpui::point(gpui::px(0.), gpui::px(8.)),
            blur_radius: gpui::px(10.),
            spread_radius: gpui::px(-6.),
            inset: false,
        },
    ]
}

fn apply_fill<E: Styled>(
    mut element: E,
    node: &DesktopNode,
    utilities: &NativeStyleValues,
    dark: bool,
) -> E {
    if let Some(fill) = selected_fill(node, dark) {
        element = element.bg(fill);
        if let Some(amount) = value(node, utilities, "fill-border-darken", dark)
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|v| (0.0..=1.0).contains(v))
        {
            let mut border = gpui::Hsla::from(fill);
            border.l *= 1.0 - amount;
            element = element.border_color(border);
        }
    }
    element
}

fn inset(value: &LengthT) -> DefiniteLength {
    match value.unit {
        LengthUnit::Percent => relative(value.value / 100.0),
        _ => px(value.value).into(),
    }
}

fn length(value: &LengthT) -> Length {
    match value.unit {
        LengthUnit::Point => px(value.value).into(),
        LengthUnit::Percent => relative(value.value / 100.0).into(),
        _ => Length::Auto,
    }
}

pub(super) fn points(value: &str) -> Option<Pixels> {
    signed_points(value).filter(|value| *value >= px(0.))
}

pub(super) fn signed_points(value: &str) -> Option<Pixels> {
    value
        .strip_suffix("px")
        .or_else(|| value.strip_suffix("pt"))
        .unwrap_or(value)
        .parse::<f32>()
        .ok()
        .filter(|value| value.is_finite())
        .map(px)
}

fn apply_points<E: Styled>(
    element: E,
    node: &DesktopNode,
    utilities: &NativeStyleValues,
    viewport: Viewport,
    property: &str,
    size: Pixels,
) -> E {
    match property {
        "width" => element.w(size),
        "width-wide" if uses_wide_layout(node, utilities, viewport) => element.w(size),
        "min-width-wide" if uses_wide_layout(node, utilities, viewport) => element.min_w(size),
        "height" => element.h(size),
        "min-width" => element.min_w(size),
        "flex-basis" => element.flex_basis(size),
        "min-height" => element.min_h(size),
        "padding" | "padding-narrow" => element.p(size),
        "padding-horizontal" => element.px(size),
        "padding-left" => element.pl(size),
        "padding-right" => element.pr(size),
        "padding-vertical" => element.py(size),
        "padding-top" => element.pt(size),
        "padding-bottom" => element.pb(size),
        "margin-top" => element.mt(size),
        "margin-bottom" => element.mb(size),
        "gap" => element.gap(size),
        "border-width" => element.border(size),
        "border-bottom-width" => element.border_b(size),
        "border-right-width" => element.border_r(size),
        "border-left-width" => element.border_l(size),
        "top-rule-width" => element.border_t(size),
        "border-radius" => element.rounded(size),
        "border-radius-top" => element.rounded_t(size),
        "font-size" | "font-size-narrow" => element.text_size(size),
        "line-height" => element.line_height(size),
        _ => element,
    }
}

/// Adjacent buttons share one border. Only the ends keep their outer corners.
pub(super) fn joined_button<E: Styled>(element: E, node: &DesktopNode) -> E {
    let mut face = element;
    for class in node.classes().split_ascii_whitespace() {
        match class {
            "joined-left" => return face.rounded_r(px(0.)),
            "joined-center" | "joined-right" => {
                face.style().border_widths.left = Some(px(0.).into());
                return if class == "joined-center" {
                    face.rounded(px(0.))
                } else {
                    face.rounded_l(px(0.))
                };
            }
            "joined-top" => return face.rounded_b(px(0.)),
            "joined-middle" | "joined-bottom" => {
                face.style().border_widths.top = Some(px(0.).into());
                return if class == "joined-middle" {
                    face.rounded(px(0.))
                } else {
                    face.rounded_t(px(0.))
                };
            }
            _ => {}
        }
    }
    face
}
