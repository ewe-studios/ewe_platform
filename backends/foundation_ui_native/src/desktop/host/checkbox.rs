//! Paint themed checkbox marks with the host's registered image paths.
use super::{DesktopNode, Surface, style};
use foundation_theme::compiled::KnownProp;
use gpui::{Div, ParentElement, Styled, div, px, rgb};

pub(super) fn row(
    node: &DesktopNode,
    state: super::CheckState,
    surface: &Surface,
    dark: bool,
    reduced: bool,
) -> Div {
    use super::super::keyboard::has_class;
    let (side, font, line) = if has_class(node, "checkbox-xsmall") {
        (12., 12., 15.)
    } else if has_class(node, "checkbox-small") {
        (14., 14., 17.)
    } else if has_class(node, "checkbox-large") {
        (18., 16., 20.)
    } else {
        (16., 14., 17.)
    };
    let selected = state != super::CheckState::Unchecked;
    let primary = rgb(if dark { 0x00fa_fafa } else { 0x0017_1717 });
    let foreground = rgb(if dark { 0x0017_1717 } else { 0x00fa_fafa });
    let outline = rgb(if dark { 0x0094_9494 } else { 0x0069_6969 });
    let mut square = div()
        .relative()
        .size(px(side))
        .flex_none()
        .rounded(px(4.))
        .border_1()
        .border_color(if selected { primary } else { outline })
        .bg(if selected {
            primary
        } else {
            rgb(if dark { 0x0017_1717 } else { 0x00ff_ffff })
        });
    let key_base = node
        .name()
        .map_or_else(|| node.id().to_string(), str::to_owned);
    let spring_control = surface.motion.tokens().spring_control;
    for (prop, key, kind) in [
        (
            KnownProp::CheckboxIcon,
            "checkbox-icon",
            super::CheckState::Checked,
        ),
        (
            KnownProp::CheckboxMixedIcon,
            "checkbox-mixed-icon",
            super::CheckState::Indeterminate,
        ),
    ] {
        let target = if state == kind { 1_f32 } else { 0_f32 };
        let alpha = if reduced {
            target
        } else {
            surface
                .motion
                .spring(
                    format!("kit-checkbox:{key_base}:{key}"),
                    target,
                    spring_control,
                )
                .clamp(0., 1.)
        };
        if alpha <= 0.001 {
            continue;
        }
        let Some(path) = style::text(node, &surface.utilities, prop, dark)
            .and_then(|name| surface.image_paths.as_ref()?(name))
        else {
            continue;
        };
        let glyph = gpui::svg()
            .external_path(path.to_string_lossy().into_owned())
            .size(px(side - 4.))
            .text_color(foreground);
        let mark = div()
            .absolute()
            .top(px(1.))
            .left(px(1.))
            .opacity(alpha)
            .child(glyph);
        square = square.child(mark);
    }
    let mut row = div()
        .flex()
        .items_start()
        .gap_2()
        .max_w_full()
        .min_w_0()
        .text_size(px(font))
        .line_height(px(line))
        .text_color(primary);
    if let Some(label) = surface.display_text(node).filter(|label| !label.is_empty()) {
        // Shift the indicator down by 1 pixel to align with the label baseline without growing the row height.
        row = row
            .child(square.mt(px((line - side) * 0.5)).top(px(1.)))
            .child(div().min_w_0().child(label.to_owned()));
    } else {
        row = row.child(square);
    }
    row
}
