//! Project the same named tabs into the desktop strip and its overflow.

use foundation_ui::shared::tabs::RESPONSIVE_TABS_CLASS;

use super::{keyboard::has_class, DesktopNode};

#[derive(Clone, Copy)]
pub(super) struct ResponsiveTabs<'a> {
    pub(super) strip: &'a DesktopNode,
    pub(super) more: &'a DesktopNode,
    pub(super) overflow: &'a DesktopNode,
}

impl<'a> ResponsiveTabs<'a> {
    pub(super) fn from_node(node: &'a DesktopNode) -> Option<Self> {
        let [strip, more, overflow] = node.children() else {
            return None;
        };
        has_class(node, RESPONSIVE_TABS_CLASS).then_some(Self {
            strip,
            more,
            overflow,
        })
    }

    pub(super) fn is_open(self) -> bool {
        self.more.tab_selected() == Some(true)
    }

    pub(super) fn is_overflow(self, node: u32) -> bool {
        self.overflow.children().iter().any(|tab| tab.id() == node)
    }

    pub(super) fn wide_choices(self) -> impl Iterator<Item = &'a DesktopNode> + Clone {
        self.strip.children().iter().chain(self.overflow.children())
    }

    pub(super) fn focus_replacement(self, focused: u32, narrow: bool) -> Option<u32> {
        if narrow && !self.is_open() && self.is_overflow(focused) {
            return Some(self.more.id());
        }
        if !narrow && focused == self.more.id() {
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
