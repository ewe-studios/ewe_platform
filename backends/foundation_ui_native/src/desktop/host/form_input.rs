//! Route keyboard input and focus requests for named form controls.

use foundation_ui::components::fields::{
    CalendarDate, CALENDAR_CLASS, CALENDAR_DAY_CLASS, FOCUS_ON_UPDATE_CLASS, TIME_FIELD_CLASS,
    TIME_SEGMENT_CLASS,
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
    let (group, _) = control_group(
        root,
        node.id(),
        DesktopDirection::default(),
        TIME_FIELD_CLASS,
        TIME_SEGMENT_CLASS,
    )?;
    Some(controls(group, TIME_SEGMENT_CLASS).next()?.id() == node.id())
}

pub(super) fn time_key(root: &DesktopNode, focused: u32, key: &str) -> Option<TimeRoute> {
    if !matches!(key, "up" | "down" | "left" | "right") {
        return None;
    }
    let (group, direction) = control_group(
        root,
        focused,
        DesktopDirection::default(),
        TIME_FIELD_CLASS,
        TIME_SEGMENT_CLASS,
    )?;
    let controls: Vec<_> = controls(group, TIME_SEGMENT_CLASS).collect();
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

pub(super) fn calendar_tab_stop(root: &DesktopNode, node: &DesktopNode) -> Option<bool> {
    if !has_class(node, CALENDAR_DAY_CLASS) {
        return None;
    }
    let (calendar, _) = control_group(
        root,
        node.id(),
        DesktopDirection::default(),
        CALENDAR_CLASS,
        CALENDAR_DAY_CLASS,
    )?;
    let selected =
        controls(calendar, CALENDAR_DAY_CLASS).find(|day| day.tab_selected() == Some(true));
    let first = selected.or_else(|| controls(calendar, CALENDAR_DAY_CLASS).next())?;
    Some(first.id() == node.id())
}

pub(super) fn calendar_key(root: &DesktopNode, focused: u32, key: &str) -> Option<u32> {
    let (calendar, direction) = control_group(
        root,
        focused,
        DesktopDirection::default(),
        CALENDAR_CLASS,
        CALENDAR_DAY_CLASS,
    )?;
    let rtl = direction == DesktopDirection::RightToLeft;
    let delta = match (key, rtl) {
        ("left", false) | ("right", true) => -1,
        ("right", false) | ("left", true) => 1,
        ("up", _) => -7,
        ("down", _) => 7,
        _ => return None,
    };
    let ordinal = |node: &DesktopNode| -> Option<u32> {
        Some(node.value()?.parse::<CalendarDate>().ok()?.day_number())
    };
    let current = controls(calendar, CALENDAR_DAY_CLASS).find(|node| node.id() == focused)?;
    let requested = ordinal(current)?.checked_add_signed(delta)?;
    controls(calendar, CALENDAR_DAY_CLASS)
        .filter_map(|day| {
            let index = ordinal(day)?;
            let is_candidate = if delta > 0 {
                index >= requested
            } else {
                index <= requested
            };
            is_candidate.then_some((index.abs_diff(requested), day.id()))
        })
        .min()
        .map(|(_, id)| id)
}

fn control_group<'a>(
    node: &'a DesktopNode,
    focused: u32,
    inherited: DesktopDirection,
    group_class: &'static str,
    control_class: &'static str,
) -> Option<(&'a DesktopNode, DesktopDirection)> {
    if node.is_hidden() || !node.is_enabled() {
        return None;
    }
    let direction = node.direction().unwrap_or(inherited);
    if has_class(node, group_class)
        && controls(node, control_class).any(|child| child.id() == focused)
    {
        return Some((node, direction));
    }
    node.children()
        .iter()
        .find_map(|child| control_group(child, focused, direction, group_class, control_class))
}

fn controls<'a>(
    group: &'a DesktopNode,
    class: &'static str,
) -> impl Iterator<Item = &'a DesktopNode> {
    group
        .children()
        .iter()
        .filter(move |child| !child.is_hidden() && child.is_enabled() && has_class(child, class))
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
