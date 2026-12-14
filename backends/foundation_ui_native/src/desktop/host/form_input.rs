//! Route keyboard input and focus requests for named form controls.

use foundation_ui::components::fields::{
    FOCUS_ON_UPDATE_CLASS, TIME_FIELD_CLASS, TIME_SEGMENT_CLASS,
};

use crate::{desktop::keyboard::has_class, EventInput};

use super::{DesktopDirection, DesktopNode};

pub(super) enum TimeRoute {
    Focus(u32),
    Step(String, EventInput),
}

pub(super) fn time_tab_stop(root: &DesktopNode, node: &DesktopNode) -> Option<bool> {
    if !has_class(node, TIME_SEGMENT_CLASS) {
        return None;
    }
    let (group, _) = time_group(root, node.id(), DesktopDirection::default())?;
    Some(segments(group).next()?.id() == node.id())
}

pub(super) fn time_key(root: &DesktopNode, focused: u32, key: &str) -> Option<TimeRoute> {
    if !matches!(key, "up" | "down" | "left" | "right") {
        return None;
    }
    let (group, direction) = time_group(root, focused, DesktopDirection::default())?;
    let controls: Vec<_> = segments(group).collect();
    let index = controls.iter().position(|node| node.id() == focused)?;
    match key {
        "up" | "down" => {
            let (action, mut event) = controls[index].tap_action()?;
            event.event_name = "time-step".to_owned();
            event.value = format!("{}:{key}", event.value);
            Some(TimeRoute::Step(action.to_owned(), event))
        }
        "left" | "right" => {
            let forward = (key == "right") == (direction == DesktopDirection::LeftToRight);
            let target = if forward {
                index.checked_add(1)?
            } else {
                index.checked_sub(1)?
            };
            Some(TimeRoute::Focus(controls.get(target)?.id()))
        }
        _ => None,
    }
}

fn time_group(
    node: &DesktopNode,
    focused: u32,
    inherited: DesktopDirection,
) -> Option<(&DesktopNode, DesktopDirection)> {
    if node.is_hidden() || !node.is_enabled() {
        return None;
    }
    let direction = node.direction().unwrap_or(inherited);
    if has_class(node, TIME_FIELD_CLASS) && segments(node).any(|child| child.id() == focused) {
        return Some((node, direction));
    }
    node.children()
        .iter()
        .find_map(|child| time_group(child, focused, direction))
}

fn segments(group: &DesktopNode) -> impl Iterator<Item = &DesktopNode> {
    group.children().iter().filter(|child| {
        !child.is_hidden() && child.is_enabled() && has_class(child, TIME_SEGMENT_CLASS)
    })
}

pub(super) fn requested_focus(node: &DesktopNode) -> Option<u32> {
    if node.is_hidden() || !node.is_enabled() {
        return None;
    }
    if has_class(node, FOCUS_ON_UPDATE_CLASS)
        && (node.is_text_field() || node.tap_action().is_some())
    {
        return Some(node.id());
    }
    node.children().iter().find_map(requested_focus)
}
