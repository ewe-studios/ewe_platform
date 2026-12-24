//! Keep temporary swatch hover separate from the accepted color.

use foundation_ui::components::fields::{RgbColor, COLOR_PREVIEW_CLASS, COLOR_SWATCH_PREFIX};
use gpui::{Context, Div, Stateful, StatefulInteractiveElement};

use crate::desktop::keyboard::has_class;

use super::{find_node_id, DesktopNode, Surface};

pub(super) struct Preview {
    picker: u32,
    swatch: u32,
    value: String,
}

// A themed swatch sends the appearance used for the current frame.
pub(super) fn tap(node: &DesktopNode, dark: bool) -> Option<(&str, crate::EventInput)> {
    let (reference, mut event) = node.tap_action()?;
    if dark && has_class(node, "themed-swatch") {
        event.value.push_str("/dark");
    }
    Some((reference, event))
}

pub(super) fn swatch(
    view: Stateful<Div>,
    node: &DesktopNode,
    dark: bool,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    if has_class(node, "preview-on-hover") {
        if let Some((reference, mut event)) = tap(node, dark) {
            let action = reference.to_owned();
            "preview".clone_into(&mut event.event_name);
            return view.on_hover(cx.listener(move |surface, entered: &bool, window, cx| {
                if *entered {
                    surface.activate(action.clone(), event.clone(), window, cx);
                }
            }));
        }
    }
    let Some(color) = node
        .classes()
        .split_ascii_whitespace()
        .find_map(|class| RgbColor::parse(class.strip_prefix(COLOR_SWATCH_PREFIX)?))
    else {
        return view;
    };
    let value = color.to_string();
    let picker = node.parent();
    let swatch = node.id();
    view.on_hover(cx.listener(move |surface, entered: &bool, _, cx| {
        if *entered {
            surface.color_preview = Some(Preview {
                picker,
                swatch,
                value: value.clone(),
            });
        } else if surface
            .color_preview
            .as_ref()
            .is_some_and(|preview| preview.swatch == swatch)
        {
            surface.color_preview = None;
        }
        cx.notify();
    }))
}

pub(super) fn text<'a>(node: &'a DesktopNode, surface: &'a Surface) -> Option<&'a str> {
    if has_class(node, COLOR_PREVIEW_CLASS) {
        if let Some(preview) = &surface.color_preview {
            if preview.picker == node.parent() {
                return Some(&preview.value);
            }
        }
    }
    node.text()
}

pub(super) fn valid(preview: &Preview, root: &DesktopNode) -> bool {
    find_node_id(root, preview.swatch).is_some_and(|node| !node.is_hidden())
}
