//! Shape a highlighted label as one line-wrapping text value.

use gpui::{
    rgb, AnyElement, Div, FontWeight, HighlightStyle, IntoElement, ParentElement, Role, Stateful,
    StatefulInteractiveElement, Styled, StyledText,
};

use super::DesktopNode;
use crate::desktop::keyboard::has_class;

pub(super) fn runs(
    node: &DesktopNode,
    dark: bool,
) -> (String, Vec<(core::ops::Range<usize>, HighlightStyle)>) {
    let highlight = HighlightStyle {
        font_weight: Some(FontWeight::SEMIBOLD),
        background_color: Some(rgb(if dark { 0x0025_3f63 } else { 0x00e4_edff }).into()),
        ..Default::default()
    };
    let mut text = String::new();
    let mut ranges = Vec::new();
    for child in node.children().iter().filter(|child| !child.is_hidden()) {
        let start = text.len();
        text.push_str(child.text().unwrap_or_default());
        if start < text.len() && has_class(child, "label-match") {
            ranges.push((start..text.len(), highlight));
        } else if start < text.len() && has_class(child, "label-strong") {
            ranges.push((
                start..text.len(),
                HighlightStyle {
                    font_weight: Some(FontWeight::BOLD),
                    ..Default::default()
                },
            ));
        }
    }
    (text, ranges)
}
pub(super) fn render(view: Stateful<Div>, node: &DesktopNode, dark: bool) -> AnyElement {
    let (text, ranges) = runs(node, dark);
    let label = node.label().unwrap_or(&text).to_owned();
    view.role(Role::Label)
        .aria_label(label)
        .min_w_0()
        .whitespace_normal()
        .child(StyledText::new(text).with_highlights(ranges))
        .into_any_element()
}
