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

pub(super) fn has_class(node: &DesktopNode, class: &str) -> bool {
    node.classes()
        .split_ascii_whitespace()
        .any(|name| name == class)
}

fn is_menu(node: &DesktopNode) -> bool {
    has_class(node, "menu")
}

fn is_open_menu(node: &DesktopNode) -> bool {
    is_menu(node) && picker_trigger(node).is_some_and(menu_expanded)
}

pub(super) fn menu_expanded(node: &DesktopNode) -> bool {
    if has_class(node, "split-trigger") {
        has_class(node, "split-expanded")
    } else {
        node.tab_selected().unwrap_or_default()
    }
}

fn is_disclosure(node: &DesktopNode) -> bool {
    has_class(node, "collapsible")
}

fn is_popup_control(node: &DesktopNode) -> bool {
    is_picker(node) || is_menu(node) || is_disclosure(node)
}

fn is_tabs_strip(node: &DesktopNode) -> bool {
    has_class(node, "tabs-strip")
}

pub(super) fn tab_choice(child: &DesktopNode) -> Option<&DesktopNode> {
    let button = if has_class(child, "button-with-content") {
        child.children().first()?
    } else {
        child
    };
    (button.kind() == NodeKind::BUTTON).then_some(button)
}

fn enabled_tabs(strip: &DesktopNode) -> impl Iterator<Item = &DesktopNode> + Clone {
    strip
        .children()
        .iter()
        .filter_map(tab_choice)
        .filter(|tab| tab.is_enabled() && !tab.is_hidden())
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
    if has_class(picker, "split-menu") {
        return tab_choice(picker.children().first()?).filter(|button| !button.is_hidden());
    }
    let first = picker.children().first().filter(|node| !node.is_hidden())?;
    if has_class(first, "button-with-content") {
        tab_choice(first)
            .filter(|button| button.kind() == NodeKind::BUTTON && !button.is_hidden())
    } else if first.kind() == NodeKind::BUTTON {
        Some(first)
    } else if first.kind() == NodeKind::STACK {
        first
            .children()
            .first()
            .filter(|node| node.kind() == NodeKind::BUTTON && !node.is_hidden())
    } else {
        None
    }
}

fn menu_commands(menu: &DesktopNode) -> impl Iterator<Item = &DesktopNode> {
    menu.children()
        .get(1)
        .filter(|entries| !entries.is_hidden())
        .into_iter()
        .flat_map(DesktopNode::children)
        .filter(|item| !item.is_hidden() && item.is_enabled())
        .filter_map(|item| {
            if is_menu(item) {
                picker_trigger(item)
            } else if has_class(item, "button-with-content") {
                tab_choice(item).filter(|button| button.is_enabled() && !button.is_hidden())
            } else {
                Some(item)
            }
        })
        .filter(|item| item.tap_action().is_some())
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
        find_scope(
            self.root(),
            id,
            DesktopDirection::default(),
            is_popup_control,
        )
        .is_some()
    }

    pub(super) fn tab_key_target(
        &self,
        focused: u32,
        key: DesktopControlKey,
        narrow: bool,
    ) -> Option<u32> {
        if let Some((tabs, direction)) = self.responsive_tabs(focused) {
            use super::responsive_tabs::preferred;
            if focused == tabs.more.id() {
                return ((narrow || tabs.menu.is_some())
                    && tabs.is_open()
                    && key.forward(Axis::Vertical, direction) == Some(true))
                .then(|| {
                    preferred(enabled_tabs(tabs.menu.unwrap_or(tabs.overflow))).map(DesktopNode::id)
                })
                .flatten();
            }
            let (choices, axis): (Vec<_>, _) = if tabs.menu_contains(focused) && tabs.is_open() {
                (enabled_tabs(tabs.menu?).collect(), Axis::Vertical)
            } else if !narrow {
                (
                    tabs.wide_choices().filter(|tab| tab.is_enabled()).collect(),
                    Axis::Horizontal,
                )
            } else if tabs.is_overflow(focused) && tabs.is_open() {
                (enabled_tabs(tabs.overflow).collect(), Axis::Vertical)
            } else {
                (enabled_tabs(tabs.strip).collect(), Axis::Horizontal)
            };
            let forward = key.forward(axis, direction)?;
            return adjacent(&choices, focused, forward).map(DesktopNode::id);
        }
        let (strip, _, direction) = find_scope(
            self.root(),
            focused,
            DesktopDirection::default(),
            is_tabs_strip,
        )?;
        let forward = key.forward(Axis::Horizontal, direction)?;
        adjacent(&enabled_tabs(strip).collect::<Vec<_>>(), focused, forward).map(DesktopNode::id)
    }

    pub(super) fn tab_group_tab_stop(&self, id: u32, narrow: bool) -> Option<bool> {
        if let Some((tabs, _)) = self.responsive_tabs(id) {
            use super::responsive_tabs::preferred;
            if id == tabs.more.id() || tabs.menu_contains(id) {
                return None;
            }
            let selected = if !narrow {
                preferred(tabs.wide_choices())
            } else if tabs.is_overflow(id) {
                preferred(enabled_tabs(tabs.overflow))
            } else {
                preferred(enabled_tabs(tabs.strip))
            };
            return Some(selected.is_some_and(|tab| tab.id() == id));
        }
        let (strip, target, _) =
            find_scope(self.root(), id, DesktopDirection::default(), is_tabs_strip)?;
        tab_choice(target)?;
        let selected = enabled_tabs(strip)
            .find(|tab| tab.tab_selected() == Some(true))
            .or_else(|| enabled_tabs(strip).next());
        Some(selected.is_some_and(|tab| tab.id() == id))
    }

    pub(super) fn responsive_tab_focus(
        &self,
        focused: u32,
        narrow: bool,
        widened: bool,
    ) -> Option<u32> {
        self.responsive_tabs(focused)?
            .0
            .focus_replacement(focused, narrow, widened)
    }

    fn responsive_tabs(
        &self,
        focused: u32,
    ) -> Option<(super::responsive_tabs::ResponsiveTabs<'_>, DesktopDirection)> {
        use super::responsive_tabs::ResponsiveTabs;
        let (scope, _, direction) =
            find_scope(self.root(), focused, DesktopDirection::default(), |node| {
                ResponsiveTabs::from_node(node).is_some()
            })?;
        Some((ResponsiveTabs::from_node(scope)?, direction))
    }

    pub(super) fn menu_key_action(
        &self,
        focused: u32,
        key: DesktopControlKey,
    ) -> Option<(&str, EventInput)> {
        if key == DesktopControlKey::Escape {
            if let Some((tabs, _)) = self.responsive_tabs(focused) {
                if tabs.menu.is_some() && tabs.is_open() {
                    return tabs.more.tap_action();
                }
            }
        }
        let scope = if key == DesktopControlKey::Escape {
            is_open_menu
        } else {
            is_menu
        };
        let (menu, _, direction) =
            find_scope(self.root(), focused, DesktopDirection::default(), scope)?;
        let trigger = picker_trigger(menu)?;
        if key == DesktopControlKey::Escape {
            return trigger.tap_action();
        }
        let open_key = key == DesktopControlKey::Down
            || key.forward(Axis::Horizontal, direction) == Some(true);
        if !is_open_menu(menu) && open_key && trigger.id() == focused {
            return trigger.tap_action();
        }
        if key.forward(Axis::Horizontal, direction) == Some(false)
            && is_open_menu(menu)
            && find_scope(
                self.root(),
                menu.parent(),
                DesktopDirection::default(),
                is_open_menu,
            )
            .is_some()
        {
            return trigger.tap_action();
        }
        None
    }

    pub(super) fn menu_key_target(&self, focused: u32, key: DesktopControlKey) -> Option<u32> {
        let forward = key.forward(Axis::Vertical, DesktopDirection::default())?;
        let (menu, _, _) = find_scope(
            self.root(),
            focused,
            DesktopDirection::default(),
            is_open_menu,
        )?;
        let entries = menu_commands(menu).collect::<Vec<_>>();
        let trigger = picker_trigger(menu)?;
        if focused == trigger.id() {
            return if forward {
                entries.first()
            } else {
                entries.last()
            }
            .map(|node| node.id());
        }
        adjacent(&entries, focused, forward).map(DesktopNode::id)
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
        } else if is_picker(child) {
            if let Some(trigger) = picker_trigger(child)
                .filter(|trigger| trigger.is_enabled() && !trigger.is_hidden())
            {
                entries.push(trigger);
            }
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
            self.previous
                .iter()
                .rev()
                .filter(|picker| picker.members.contains(&id))
                .find_map(|before| {
                    let after = current.iter().find(|picker| picker.name == before.name)?;
                    match (before.open, after.open) {
                        (false, true) => Some(after.focus_on_open),
                        (true, false) => Some(after.trigger),
                        _ => None,
                    }
                })
        });
        self.previous = current;
        focus
    }
}

fn collect_pickers(node: &DesktopNode, scopes: &mut Vec<PickerScope>) {
    if node.is_hidden() || !node.is_enabled() {
        return;
    }
    if is_popup_control(node) {
        if let (Some(name), Some(trigger)) = (node.name(), picker_trigger(node)) {
            let mut members = Vec::new();
            collect_members(node, &mut members);
            let first = if is_menu(node) {
                menu_commands(node).next()
            } else {
                first_search_input(node)
            };
            let focus_on_open = first.map_or(trigger.id(), DesktopNode::id);
            scopes.push(PickerScope {
                name: name.to_owned(),
                open: if is_menu(node) || is_disclosure(node) {
                    trigger.tab_selected() == Some(true)
                } else {
                    node.is_expanded()
                },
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

fn first_search_input(node: &DesktopNode) -> Option<&DesktopNode> {
    for child in node.children() {
        if child.is_hidden() || !child.is_enabled() || is_popup_control(child) {
            continue;
        }
        if child.kind() == NodeKind::SEARCH_INPUT {
            return Some(child);
        }
        if let Some(found) = first_search_input(child) {
            return Some(found);
        }
    }
    None
}

fn collect_members(node: &DesktopNode, members: &mut Vec<u32>) {
    if !node.is_hidden() {
        members.push(node.id());
        for child in node.children() {
            collect_members(child, members);
        }
    }
}
