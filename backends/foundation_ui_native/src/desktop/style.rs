//! Map portable layout and theme values to GPUI styles.

use super::DesktopNode;
use foundation_theme::NativeStyleValues;
use foundation_ui_wire::{Alignment, LengthT, LengthUnit};
use gpui::{px, relative, DefiniteLength, FontWeight, Length, Pixels, Rgba, Styled, Toggled};

const MEDIUM_WIDTH: f32 = 704.0;
const WIDE_WIDTH: f32 = 1120.0;
const LARGE_WIDTH: f32 = 1568.0;

#[derive(Clone, Copy)]
pub(super) struct Viewport {
    pub(super) width: f32,
    pub(super) dark: bool,
}

pub(super) fn is_narrow(width: f32) -> bool {
    width < MEDIUM_WIDTH
}

pub(super) fn is_wide(width: f32) -> bool {
    width >= WIDE_WIDTH
}

pub(super) fn hides_below_wide(
    node: &DesktopNode,
    utilities: &NativeStyleValues,
    viewport: Viewport,
) -> bool {
    !is_wide(viewport.width)
        && value(node, utilities, "hide-below-wide", viewport.dark) == Some("true")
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

pub(super) fn layout<E: Styled>(
    mut element: E,
    node: &DesktopNode,
    utilities: &NativeStyleValues,
    viewport: Viewport,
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
    let axis = if viewport.width < MEDIUM_WIDTH {
        property("layout-narrow").or_else(|| property("layout"))
    } else {
        property("layout")
    };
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

pub(super) fn apply<E: Styled>(
    mut element: E,
    node: &DesktopNode,
    utilities: &NativeStyleValues,
    viewport: Viewport,
) -> E {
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

    for class in node.classes().split_whitespace() {
        for (property, values) in utilities.get(class).into_iter().flatten() {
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
                "fill-width" if value == "true" => element.w_full(),
                "flex-wrap" if value == "wrap" => element.flex_wrap(),
                "fill-height" if value == "true" => element.h_full(),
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
                "font-family" => element.font_family(value.to_owned()),
                "font-weight" => match value.parse::<f32>() {
                    Ok(weight) if weight.is_finite() => element.font_weight(FontWeight(weight)),
                    _ => element,
                },
                "justify-content" if value == "center" => element.justify_center(),
                "justify-content" if value == "space-between" => element.justify_between(),
                "align-items" if value == "center" => element.items_center(),
                "max-width" | "max-height" => match Length::try_from(value) {
                    Ok(cap) if property == "max-width" => element.max_w(cap),
                    Ok(cap) => element.max_h(cap),
                    Err(_) => element,
                },
                "padding-narrow" | "font-size-narrow" if viewport.width >= MEDIUM_WIDTH => element,
                _ => match points(value) {
                    Some(size) => match property {
                        "width" => element.w(size),
                        "height" => element.h(size),
                        "min-width" => element.min_w(size),
                        "flex-basis" => element.flex_basis(size),
                        "min-height" => element.min_h(size),
                        "padding" | "padding-narrow" => element.p(size),
                        "padding-horizontal" => element.px(size),
                        "padding-vertical" => element.py(size),
                        "padding-top" => element.pt(size),
                        "padding-bottom" => element.pb(size),
                        "margin-top" => element.mt(size),
                        "margin-bottom" => element.mb(size),
                        "gap" => element.gap(size),
                        "border-width" => element.border(size),
                        "border-bottom-width" => element.border_b(size),
                        "top-rule-width" => element.border_t(size),
                        "border-radius" => element.rounded(size),
                        "font-size" | "font-size-narrow" => element.text_size(size),
                        "line-height" => element.line_height(size),
                        _ => element,
                    },
                    None => element,
                },
            };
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

fn points(value: &str) -> Option<Pixels> {
    value
        .strip_suffix("px")
        .or_else(|| value.strip_suffix("pt"))
        .unwrap_or(value)
        .parse::<f32>()
        .ok()
        .filter(|value| value.is_finite() && *value >= 0.0)
        .map(px)
}
