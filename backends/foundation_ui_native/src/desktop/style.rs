//! Map portable layout and theme values to GPUI styles.

use super::DesktopNode;
use foundation_theme::NativeUtilities;
use foundation_ui_wire::{Alignment, LengthT, LengthUnit};
use gpui::{px, relative, DefiniteLength, Length, Pixels, Rgba, Styled};

pub(super) fn apply<E: Styled>(
    mut element: E,
    node: &DesktopNode,
    utilities: &NativeUtilities,
    dark: bool,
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
        for (&property, values) in utilities.get(class).into_iter().flatten() {
            let value = values[usize::from(dark)].as_str();
            match property {
                "background" => {
                    if let Ok(color) = Rgba::try_from(value) {
                        element = element.bg(color);
                    }
                }
                "color" => {
                    if let Ok(color) = Rgba::try_from(value) {
                        element = element.text_color(color);
                    }
                }
                "border-color" => {
                    if let Ok(color) = Rgba::try_from(value) {
                        element = element.border_color(color);
                    }
                }
                "padding" | "border-radius" | "font-size" | "line-height" => {
                    if let Some(points) = points(value) {
                        element = match property {
                            "padding" => element.p(points),
                            "border-radius" => element.rounded(points),
                            "font-size" => element.text_size(points),
                            _ => element.line_height(points),
                        };
                    }
                }
                "max-width" | "max-height" => {
                    if let Ok(cap) = Length::try_from(value) {
                        element = if property == "max-width" {
                            element.max_w(cap)
                        } else {
                            element.max_h(cap)
                        };
                    }
                }
                "justify-content" if value == "center" => element = element.justify_center(),
                _ => {}
            }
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
