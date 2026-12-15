//! Project the same named tabs into the desktop strip and its overflow.

use foundation_ui::shared::tabs::RESPONSIVE_TABS_CLASS;

use super::{
    keyboard::{has_class, tab_choice},
    DesktopNode,
};

#[derive(Clone, Copy)]
pub(super) struct ResponsiveTabs<'a> {
    pub(super) strip: &'a DesktopNode,
    pub(super) more: &'a DesktopNode,
    pub(super) overflow: &'a DesktopNode,
    pub(super) menu: Option<&'a DesktopNode>,
}

impl<'a> ResponsiveTabs<'a> {
    pub(super) fn from_node(node: &'a DesktopNode) -> Option<Self> {
        let [strip, more, overflow, rest @ ..] = node.children() else {
            return None;
        };
        has_class(node, RESPONSIVE_TABS_CLASS).then_some(Self {
            strip,
            more,
            overflow,
            menu: rest.first().filter(|node| has_class(node, "menu-entries")),
        })
    }

    pub(super) fn is_open(self) -> bool {
        self.more.tab_selected() == Some(true)
    }

    pub(super) fn is_overflow(self, node: u32) -> bool {
        self.overflow
            .children()
            .iter()
            .filter_map(tab_choice)
            .any(|tab| tab.id() == node)
    }

    pub(super) fn wide_choices(self) -> impl Iterator<Item = &'a DesktopNode> + Clone {
        self.strip
            .children()
            .iter()
            .chain(self.overflow.children())
            .filter_map(tab_choice)
    }

    pub(super) fn menu_contains(self, id: u32) -> bool {
        self.menu
            .is_some_and(|menu| menu.children().iter().any(|node| node.id() == id))
    }

    pub(super) fn focus_replacement(
        self,
        focused: u32,
        narrow: bool,
        widened: bool,
    ) -> Option<u32> {
        if self.menu_contains(focused) && !self.is_open() {
            return Some(self.more.id());
        }
        if narrow && !self.is_open() && self.is_overflow(focused) {
            return Some(self.more.id());
        }
        if !narrow && (self.menu.is_none() || widened) && focused == self.more.id() {
            return preferred(self.wide_choices()).map(DesktopNode::id);
        }
        None
    }
}

pub(super) fn preferred<'a>(
    choices: impl Iterator<Item = &'a DesktopNode> + Clone,
) -> Option<&'a DesktopNode> {
    let enabled = choices.filter(|tab| tab.is_enabled() && !tab.is_hidden());
    enabled
        .clone()
        .find(|tab| tab.tab_selected() == Some(true))
        .or_else(|| enabled.clone().next())
}
