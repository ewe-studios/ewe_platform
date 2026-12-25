//! Route keyboard input and focus requests for named form controls.

use foundation_ui::components::fields::{
    CalendarDate, CALENDAR_CLASS, CALENDAR_DAY_CLASS, CALENDAR_TODAY_CLASS, FOCUS_ON_UPDATE_CLASS,
    QUESTIONNAIRE_CHOICE_CLASS, QUESTIONNAIRE_CONFIRM_BTN_CLASS, QUESTIONNAIRE_FOCUS_CLASS,
    QUESTIONNAIRE_FREEFORM_CLASS, QUESTIONNAIRE_GROUP_CLASS, QUESTIONNAIRE_HAS_ANSWER_CLASS,
    QUESTIONNAIRE_PREV_BTN_CLASS, QUESTIONNAIRE_RADIO_CHOICE_CLASS, QUESTIONNAIRE_SHORTCUT_PREFIX,
    TIME_ADVANCE_CLASS, TIME_FIELD_CLASS, TIME_PERIOD_SEGMENT_CLASS, TIME_SEGMENT_CLASS,
    TIME_TWELVE_HOUR_CLASS,
};

use crate::{desktop::keyboard::has_class, EventInput};

use super::{DesktopDirection, DesktopNode};

pub(super) enum FormRoute {
    Focus(u32),
    Step(String, EventInput),
}

#[derive(Default)]
pub(super) struct TimeEntry {
    first: Option<(String, u8)>,
    advance: Option<String>,
}

pub(super) enum TimeDigitRoute {
    Consumed,
    Focus(u32),
    Set {
        action: String,
        event: EventInput,
        next: Option<String>,
    },
}

impl TimeEntry {
    pub(super) fn clear_partial(&mut self) {
        self.first = None;
    }

    pub(super) fn keep_partial_for(&mut self, focused: Option<&str>) {
        if self
            .first
            .as_ref()
            .is_some_and(|(name, _)| Some(name.as_str()) != focused)
        {
            self.clear_partial();
        }
    }

    pub(super) fn advance_after_update(&mut self, next: Option<String>) {
        self.advance = next;
    }

    pub(super) fn take_advance(&mut self) -> Option<String> {
        self.advance.take()
    }

    pub(super) fn digit(
        &mut self,
        root: &DesktopNode,
        focused: u32,
        digit: u8,
    ) -> Option<TimeDigitRoute> {
        let (group, _) = control_group(
            root,
            focused,
            DesktopDirection::default(),
            TIME_FIELD_CLASS,
            TIME_SEGMENT_CLASS,
        )?;
        let mut entries =
            controls(group, TIME_SEGMENT_CLASS).skip_while(|node| node.id() != focused);
        let node = entries.next()?;
        if has_class(node, TIME_PERIOD_SEGMENT_CLASS) {
            return None;
        }
        let name = node.name()?;
        let (action, mut event) = node.tap_action()?;
        let (min, max) = match event.value.as_str() {
            "hour" if has_class(group, TIME_TWELVE_HOUR_CLASS) => (1, 12),
            "hour" => (0, 23),
            "minute" | "second" => (0, 59),
            _ => return None,
        };
        let value = match self.first.take() {
            Some((previous, first)) if previous == name => first * 10 + digit,
            _ if digit <= max / 10 => {
                self.first = Some((name.to_owned(), digit));
                return Some(TimeDigitRoute::Consumed);
            }
            _ => digit,
        };
        if !(min..=max).contains(&value) {
            return Some(TimeDigitRoute::Consumed);
        }
        let next = has_class(group, TIME_ADVANCE_CLASS)
            .then(|| entries.next())
            .flatten();
        if node.text().and_then(|text| text.parse::<u8>().ok()) == Some(value) {
            return Some(next.map_or(TimeDigitRoute::Consumed, |node| {
                TimeDigitRoute::Focus(node.id())
            }));
        }
        "time-digit".clone_into(&mut event.event_name);
        event.value = format!("{}:{value:02}", event.value);
        Some(TimeDigitRoute::Set {
            action: action.to_owned(),
            event,
            next: next.and_then(DesktopNode::name).map(str::to_owned),
        })
    }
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

pub(super) fn time_key(root: &DesktopNode, focused: u32, key: &str) -> Option<FormRoute> {
    let (group, direction) = control_group(
        root,
        focused,
        DesktopDirection::default(),
        TIME_FIELD_CLASS,
        TIME_SEGMENT_CLASS,
    )?;
    let controls: Vec<_> = controls(group, TIME_SEGMENT_CLASS).collect();
    let index = controls.iter().position(|node| node.id() == focused)?;
    let current = controls[index];
    if has_class(current, TIME_PERIOD_SEGMENT_CLASS) && matches!(key, "a" | "A" | "p" | "P") {
        let (action, mut event) = current.tap_action()?;
        "time-digit".clone_into(&mut event.event_name);
        let period = if matches!(key, "a" | "A") { "am" } else { "pm" };
        event.value = format!("period:{period}");
        return Some(FormRoute::Step(action.to_owned(), event));
    }
    if !matches!(key, "up" | "down" | "left" | "right") {
        return None;
    }
    match key {
        "up" | "down" => {
            let (action, mut event) = current.tap_action()?;
            "time-step".clone_into(&mut event.event_name);
            event.value = format!("{}:{key}", event.value);
            Some(FormRoute::Step(action.to_owned(), event))
        }
        "left" | "right" => {
            let forward = (key == "right") == (direction == DesktopDirection::LeftToRight);
            let target = if forward {
                index.checked_add(1)?
            } else {
                index.checked_sub(1)?
            };
            Some(FormRoute::Focus(controls.get(target)?.id()))
        }
        _ => None,
    }
}

pub(super) fn questionnaire_cmd_enter(
    root: &DesktopNode,
    focused: u32,
) -> Option<(String, EventInput)> {
    let group = find_ancestor_with_class(root, focused, QUESTIONNAIRE_GROUP_CLASS)?;
    let confirm = find_descendant_with_class(group, QUESTIONNAIRE_CONFIRM_BTN_CLASS)?;
    let (action, event) = confirm.tap_action()?;
    Some((action.to_owned(), event))
}

pub(super) fn questionnaire_key(
    root: &DesktopNode,
    focused: u32,
    key: &str,
    input_empty: bool,
) -> Option<FormRoute> {
    let group = find_ancestor_with_class(root, focused, QUESTIONNAIRE_GROUP_CLASS)?;
    let focus_node = find_descendant_with_class(group, QUESTIONNAIRE_FOCUS_CLASS)
        .filter(|node| node.id() == focused);
    let freeform = find_descendant_with_class(group, QUESTIONNAIRE_FREEFORM_CLASS);
    let choices = collect_descendants_with_class(group, QUESTIONNAIRE_CHOICE_CLASS);
    let has_answer = has_class(group, QUESTIONNAIRE_HAS_ANSWER_CLASS);

    if freeform.is_some_and(|node| node.id() == focused) {
        if !input_empty {
            return None;
        }
        return match key {
            "up" => choices.last().map(|choice| FormRoute::Focus(choice.id())),
            "down" => choices.first().map(|choice| FormRoute::Focus(choice.id())),
            _ => None,
        };
    }

    let mut focus_ring: Vec<&DesktopNode> = choices.clone();
    if let Some(input) = freeform {
        focus_ring.push(input);
    }

    match key {
        "up" | "down" => {
            if focus_ring.is_empty() {
                return None;
            }
            if let Some(pos) = focus_ring.iter().position(|node| node.id() == focused) {
                let target = if key == "down" {
                    (pos + 1) % focus_ring.len()
                } else if pos == 0 {
                    focus_ring.len() - 1
                } else {
                    pos - 1
                };
                return Some(FormRoute::Focus(focus_ring[target].id()));
            }
            if focus_node.is_some() {
                let target = if key == "down" {
                    focus_ring.first()
                } else {
                    focus_ring.last()
                };
                return target.map(|node| FormRoute::Focus(node.id()));
            }
            None
        }
        "left" | "right" => {
            if let Some(pos) = choices.iter().position(|node| node.id() == focused) {
                if has_class(choices[pos], QUESTIONNAIRE_RADIO_CHOICE_CLASS) {
                    let target = if key == "right" {
                        (pos + 1) % choices.len()
                    } else if pos == 0 {
                        choices.len() - 1
                    } else {
                        pos - 1
                    };
                    return Some(FormRoute::Focus(choices[target].id()));
                }
            }
            if key == "left" {
                let prev = find_descendant_with_class(group, QUESTIONNAIRE_PREV_BTN_CLASS)?;
                let (action, event) = prev.tap_action()?;
                return Some(FormRoute::Step(action.to_owned(), event));
            }
            if has_answer {
                let confirm = find_descendant_with_class(group, QUESTIONNAIRE_CONFIRM_BTN_CLASS)?;
                let (action, event) = confirm.tap_action()?;
                return Some(FormRoute::Step(action.to_owned(), event));
            }
            Some(FormRoute::Focus(focused))
        }
        "enter" if focus_node.is_some() => {
            if has_answer {
                let confirm = find_descendant_with_class(group, QUESTIONNAIRE_CONFIRM_BTN_CLASS)?;
                let (action, event) = confirm.tap_action()?;
                return Some(FormRoute::Step(action.to_owned(), event));
            }
            Some(FormRoute::Focus(focused))
        }
        _ if key.len() == 1 => {
            let ch = key.chars().next()?.to_ascii_lowercase();
            if !(ch.is_ascii_alphabetic() || ch.is_ascii_digit()) {
                return None;
            }
            let target_class = format!("{QUESTIONNAIRE_SHORTCUT_PREFIX}{ch}");
            let choice = choices
                .into_iter()
                .find(|node| has_class(node, &target_class))?;
            let (action, event) = choice.tap_action()?;
            Some(FormRoute::Step(action.to_owned(), event))
        }
        _ => None,
    }
}

fn find_ancestor_with_class<'a>(
    node: &'a DesktopNode,
    target_id: u32,
    class: &str,
) -> Option<&'a DesktopNode> {
    if node.is_hidden() || !node.is_enabled() {
        return None;
    }
    if has_class(node, class) && contains_node_id(node, target_id) {
        if let Some(deeper) = node
            .children()
            .iter()
            .find_map(|child| find_ancestor_with_class(child, target_id, class))
        {
            return Some(deeper);
        }
        return Some(node);
    }
    node.children()
        .iter()
        .find_map(|child| find_ancestor_with_class(child, target_id, class))
}

fn contains_node_id(node: &DesktopNode, target_id: u32) -> bool {
    if node.id() == target_id {
        return true;
    }
    node.children()
        .iter()
        .any(|child| contains_node_id(child, target_id))
}

fn find_descendant_with_class<'a>(node: &'a DesktopNode, class: &str) -> Option<&'a DesktopNode> {
    if node.is_hidden() || !node.is_enabled() {
        return None;
    }
    if has_class(node, class) {
        return Some(node);
    }
    for child in node.children() {
        if has_class(child, QUESTIONNAIRE_GROUP_CLASS) {
            continue;
        }
        if let Some(found) = find_descendant_with_class(child, class) {
            return Some(found);
        }
    }
    None
}

fn collect_descendants_with_class<'a>(
    node: &'a DesktopNode,
    class: &str,
) -> Vec<&'a DesktopNode> {
    fn collect<'a>(node: &'a DesktopNode, class: &str, out: &mut Vec<&'a DesktopNode>) {
        if node.is_hidden() || !node.is_enabled() {
            return;
        }
        if has_class(node, class) {
            out.push(node);
        }
        for child in node.children() {
            if has_class(child, QUESTIONNAIRE_GROUP_CLASS) {
                continue;
            }
            collect(child, class, out);
        }
    }
    let mut out = Vec::new();
    collect(node, class, &mut out);
    out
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
    let days = calendar_days(calendar);
    let first = days
        .iter()
        .find(|day| day.tab_selected() == Some(true))
        .or_else(|| days.iter().find(|day| has_class(day, CALENDAR_TODAY_CLASS)))
        .or_else(|| days.first())?;
    Some(first.id() == node.id())
}

pub(super) fn calendar_key(root: &DesktopNode, focused: u32, key: &str) -> Option<FormRoute> {
    if !matches!(
        key,
        "home"
            | "end"
            | "pageup"
            | "pagedown"
            | "shift-pageup"
            | "shift-pagedown"
            | "up"
            | "down"
            | "left"
            | "right"
    ) {
        return None;
    }
    let (calendar, direction) = control_group(
        root,
        focused,
        DesktopDirection::default(),
        CALENDAR_CLASS,
        CALENDAR_DAY_CLASS,
    )?;
    let days = calendar_days(calendar);
    let current = *days.iter().find(|node| node.id() == focused)?;
    let origin = current.value()?.parse::<CalendarDate>().ok()?;
    if has_class(calendar, "calendar-paging") {
        let target = calendar_target(current, origin, key, direction)?;
        let value = target.to_string();
        if let Some(day) = days.iter().find(|day| day.value() == Some(value.as_str())) {
            return Some(FormRoute::Focus(day.id()));
        }
        let (action, mut event) = current.tap_action()?;
        "calendar-focus".clone_into(&mut event.event_name);
        event.value = format!("{origin}/{target}");
        return Some(FormRoute::Step(action.to_owned(), event));
    }
    let delta = arrow_delta(key, direction)?;
    let requested = origin.day_number().checked_add_signed(i32::from(delta))?;
    days.into_iter()
        .filter_map(|day| {
            let index = day.value()?.parse::<CalendarDate>().ok()?.day_number();
            let is_candidate = if delta > 0 {
                index >= requested
            } else {
                index <= requested
            };
            is_candidate.then_some((index.abs_diff(requested), day.id()))
        })
        .min()
        .map(|(_, id)| FormRoute::Focus(id))
}

fn arrow_delta(key: &str, direction: DesktopDirection) -> Option<i8> {
    match (key, direction == DesktopDirection::RightToLeft) {
        ("left", false) | ("right", true) => Some(-1),
        ("right", false) | ("left", true) => Some(1),
        ("up", _) => Some(-7),
        ("down", _) => Some(7),
        _ => None,
    }
}

fn calendar_target(
    current: &DesktopNode,
    origin: CalendarDate,
    key: &str,
    direction: DesktopDirection,
) -> Option<CalendarDate> {
    let weekday = i8::try_from(origin.sunday_index()).ok()?;
    let (mut target, step) = match key {
        "home" => (origin.shift_days(-weekday)?, 1),
        "end" => (origin.shift_days(6 - weekday)?, -1),
        "pageup" => (origin.shift_months(-1)?, -1),
        "pagedown" => (origin.shift_months(1)?, 1),
        "shift-pageup" => (origin.shift_months(-12)?, -1),
        "shift-pagedown" => (origin.shift_months(12)?, 1),
        _ => {
            let delta = arrow_delta(key, direction)?;
            (origin.shift_days(delta)?, delta.signum())
        }
    };
    let available = |date: CalendarDate| {
        !has_class(
            current,
            &format!("calendar-blocked-{}", date.sunday_index()),
        )
    };
    // A month or year step stays in its destination month, including a short February.
    if key.contains("page") {
        return [step, -step].into_iter().find_map(|direction| {
            (0..7)
                .filter_map(|offset| target.shift_days(direction * offset))
                .take_while(|date| date.month() == target.month())
                .find(|date| available(*date))
        });
    }
    for _ in 0..7 {
        if available(target) {
            return Some(target);
        }
        target = target.shift_days(step)?;
    }
    None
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
    if has_class(node, group_class) {
        let contains = if control_class == CALENDAR_DAY_CLASS {
            calendar_days(node)
                .into_iter()
                .any(|child| child.id() == focused)
        } else {
            controls(node, control_class).any(|child| child.id() == focused)
        };
        if contains {
            return Some((node, direction));
        }
    }
    node.children()
        .iter()
        .find_map(|child| control_group(child, focused, direction, group_class, control_class))
}

fn calendar_days(group: &DesktopNode) -> Vec<&DesktopNode> {
    fn collect<'a>(group: &'a DesktopNode, days: &mut Vec<&'a DesktopNode>) {
        for child in group.children() {
            if child.is_hidden() || !child.is_enabled() {
                continue;
            }
            if has_class(child, CALENDAR_DAY_CLASS) {
                days.push(child);
            } else if !has_class(child, CALENDAR_CLASS) {
                collect(child, days);
            }
        }
    }

    let mut days = Vec::new();
    collect(group, &mut days);
    days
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

pub(super) fn requested_focus(node: &DesktopNode) -> Vec<u32> {
    let mut targets = Vec::new();
    collect_requested_focus(node, &mut targets);
    targets
}

fn collect_requested_focus(node: &DesktopNode, targets: &mut Vec<u32>) {
    if node.is_hidden() || !node.is_enabled() {
        return;
    }
    if has_class(node, FOCUS_ON_UPDATE_CLASS)
        && (node.is_text_field() || node.tap_action().is_some())
    {
        targets.push(node.id());
    }
    for child in node.children() {
        collect_requested_focus(child, targets);
    }
}
