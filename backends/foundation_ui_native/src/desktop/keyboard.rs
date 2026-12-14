//! Keyboard and focus policy for named desktop controls.

use foundation_ui::shared::ui_base::RADIO_GROUP_CLASS;
use foundation_ui_wire::{Axis, NodeKind};

use super::{DesktopDirection, DesktopNode, DesktopView};
use crate::EventInput;

/// A navigation key handled by a desktop control.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DesktopControlKey {
    /// Move left in a horizontal control.
    Left,
    /// Move right in a horizontal control.
    Right,
    /// Move up in a vertical control.
    Up,
    /// Move down in a vertical control or open a picker.
    Down,
    /// Dismiss an expanded picker.
    Escape,
}

impl DesktopControlKey {
    pub(super) fn from_key(key: &str) -> Option<Self> {
        match key {
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            "up" => Some(Self::Up),
            "down" => Some(Self::Down),
            "escape" => Some(Self::Escape),
            _ => None,
        }
    }

    fn forward(self, axis: Axis, direction: DesktopDirection) -> Option<bool> {
        match (axis, direction, self) {
            (Axis::Horizontal, DesktopDirection::LeftToRight, Self::Right)
            | (Axis::Horizontal, DesktopDirection::RightToLeft, Self::Left)
            | (Axis::Vertical, _, Self::Down) => Some(true),
            (Axis::Horizontal, DesktopDirection::LeftToRight, Self::Left)
            | (Axis::Horizontal, DesktopDirection::RightToLeft, Self::Right)
            | (Axis::Vertical, _, Self::Up) => Some(false),
            _ => None,
        }
    }
}

fn is_picker(node: &DesktopNode) -> bool {
    matches!(
        node.kind(),
        NodeKind::SELECT | NodeKind::COMBOBOX | NodeKind::COMMAND
    )
}

pub(super) fn is_radio_group(node: &DesktopNode) -> bool {
    node.classes()
        .split_ascii_whitespace()
        .any(|class| class == RADIO_GROUP_CLASS)
}

fn picker_trigger(picker: &DesktopNode) -> Option<&DesktopNode> {
    picker
        .children()
        .first()
        .filter(|node| node.kind() == NodeKind::BUTTON && !node.is_hidden())
}

fn find_scope(
    node: &DesktopNode,
    focused: u32,
    direction: DesktopDirection,
    condition: fn(&DesktopNode) -> bool,
) -> Option<(&DesktopNode, &DesktopNode, DesktopDirection)> {
    fn visit<'a>(
        node: &'a DesktopNode,
        focused: u32,
        direction: DesktopDirection,
        condition: fn(&DesktopNode) -> bool,
        owner: Option<(&'a DesktopNode, DesktopDirection)>,
    ) -> Option<(&'a DesktopNode, &'a DesktopNode, DesktopDirection)> {
        if node.is_hidden() || !node.is_enabled() {
            return None;
        }
        let direction = node.direction().unwrap_or(direction);
        let owner = if condition(node) {
            Some((node, direction))
        } else {
            owner
        };
        if node.id() == focused {
            return owner.map(|(owner, direction)| (owner, node, direction));
        }
        node.children()
            .iter()
            .find_map(|child| visit(child, focused, direction, condition, owner))
    }
    visit(node, focused, direction, condition, None)
}

impl DesktopView {
    pub(super) fn owns_picker_focus(&self, id: u32) -> bool {
        find_scope(self.root(), id, DesktopDirection::default(), is_picker).is_some()
    }

    /// Resolve a picker key to the same open or close action as its named trigger.
    #[must_use]
    pub fn picker_key_action(
        &self,
        focused: u32,
        key: DesktopControlKey,
    ) -> Option<(&str, EventInput)> {
        let (picker, _, _) =
            find_scope(self.root(), focused, DesktopDirection::default(), is_picker)?;
        let trigger = picker_trigger(picker)?;
        match (key, picker.is_expanded(), trigger.value()) {
            (DesktopControlKey::Escape, true, Some("close")) => trigger.tap_action(),
            (DesktopControlKey::Down, false, Some("open")) if trigger.id() == focused => {
                trigger.tap_action()
            }
            _ => None,
        }
    }

    /// Find the next enabled toolbar command without taking arrows from an editor.
    #[must_use]
    pub fn toolbar_key_target(&self, focused: u32, key: DesktopControlKey) -> Option<u32> {
        let (toolbar, target, direction) =
            find_scope(self.root(), focused, DesktopDirection::default(), |node| {
                node.kind() == NodeKind::TOOLBAR
            })?;
        let forward = key.forward(toolbar.axis(), direction)?;
        if !toolbar_command(target) {
            return None;
        }
        let mut entries = Vec::new();
        collect_toolbar_commands(toolbar, &mut entries);
        adjacent(&entries, focused, forward).map(DesktopNode::id)
    }

    /// Find the next enabled radio in the group and its named selection.
    #[must_use]
    pub fn radio_group_key_target(
        &self,
        focused: u32,
        key: DesktopControlKey,
    ) -> Option<&DesktopNode> {
        let (group, target, direction) = find_scope(
            self.root(),
            focused,
            DesktopDirection::default(),
            is_radio_group,
        )?;
        if target.kind() != NodeKind::RADIO {
            return None;
        }
        let forward = key.forward(group.axis(), direction)?;
        adjacent(&radios(group).collect::<Vec<_>>(), focused, forward)
    }

    /// The selected enabled radio is the group's tab stop, or its first enabled option.
    #[must_use]
    pub fn radio_group_tab_stop(&self, id: u32) -> Option<bool> {
        let (group, target, _) =
            find_scope(self.root(), id, DesktopDirection::default(), is_radio_group)?;
        if target.kind() != NodeKind::RADIO {
            return None;
        }
        let selected = radios(group)
            .find(|node| node.is_checked())
            .or_else(|| radios(group).next())?;
        Some(selected.id() == id)
    }
}

fn radios(group: &DesktopNode) -> impl Iterator<Item = &DesktopNode> {
    group
        .children()
        .iter()
        .filter(|node| node.kind() == NodeKind::RADIO && node.is_enabled() && !node.is_hidden())
}

fn toolbar_command(node: &DesktopNode) -> bool {
    if !node.is_enabled() || node.is_hidden() {
        return false;
    }
    match node.kind() {
        NodeKind::BUTTON | NodeKind::CANCEL_BUTTON => node.tap_action().is_some(),
        NodeKind::TOGGLE_BUTTON => node.toggle_action().is_some(),
        NodeKind::TOGGLE => node.switch_action().is_some(),
        NodeKind::CHECKBOX => node.checkbox_action().is_some(),
        _ => false,
    }
}

fn collect_toolbar_commands<'a>(node: &'a DesktopNode, entries: &mut Vec<&'a DesktopNode>) {
    for child in node
        .children()
        .iter()
        .filter(|child| child.is_enabled() && !child.is_hidden())
    {
        if toolbar_command(child) {
            entries.push(child);
        } else if child.kind() == NodeKind::STACK && !is_radio_group(child) {
            collect_toolbar_commands(child, entries);
        }
    }
}

fn adjacent<'a>(
    entries: &[&'a DesktopNode],
    focused: u32,
    forward: bool,
) -> Option<&'a DesktopNode> {
    let current = entries.iter().position(|node| node.id() == focused)?;
    if entries.len() < 2 {
        return None;
    }
    let next = if forward {
        (current + 1) % entries.len()
    } else {
        (current + entries.len() - 1) % entries.len()
    };
    Some(entries[next])
}

/// Track picker transitions so focus stays with the named trigger after dismissal.
#[derive(Default)]
pub struct DesktopPickerFocus {
    previous: Vec<PickerScope>,
}

struct PickerScope {
    name: String,
    open: bool,
    trigger: u32,
    focus_on_open: u32,
    members: Vec<u32>,
}

impl DesktopPickerFocus {
    /// Resolve focus after a picker opens or closes in a new frame.
    #[must_use]
    pub fn update(&mut self, view: &DesktopView, focused: Option<u32>) -> Option<u32> {
        let mut current = Vec::new();
        collect_pickers(view.root(), &mut current);
        let focus = focused.and_then(|id| {
            let before = self
                .previous
                .iter()
                .rev()
                .find(|picker| picker.members.contains(&id))?;
            let after = current.iter().find(|picker| picker.name == before.name)?;
            match (before.open, after.open) {
                (false, true) => Some(after.focus_on_open),
                (true, false) => Some(after.trigger),
                _ => None,
            }
        });
        self.previous = current;
        focus
    }
}

fn collect_pickers(node: &DesktopNode, scopes: &mut Vec<PickerScope>) {
    if node.is_hidden() || !node.is_enabled() {
        return;
    }
    if is_picker(node) {
        if let (Some(name), Some(trigger)) = (node.name(), picker_trigger(node)) {
            let mut members = Vec::new();
            collect_members(node, &mut members);
            let focus_on_open = node
                .children()
                .iter()
                .find(|child| {
                    child.kind() == NodeKind::SEARCH_INPUT
                        && child.is_enabled()
                        && !child.is_hidden()
                })
                .map_or(trigger.id(), DesktopNode::id);
            scopes.push(PickerScope {
                name: name.to_owned(),
                open: node.is_expanded(),
                trigger: trigger.id(),
                focus_on_open,
                members,
            });
        }
    }
    for child in node.children() {
        collect_pickers(child, scopes);
    }
}

fn collect_members(node: &DesktopNode, members: &mut Vec<u32>) {
    if !node.is_hidden() {
        members.push(node.id());
        for child in node.children() {
            collect_members(child, members);
        }
    }
}
