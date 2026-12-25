//! Carry inherited ancestor context and frame caches during desktop rendering.

use std::{cell::OnceCell, collections::BTreeMap};

use foundation_ui::components::fields::{
    CALENDAR_CLASS, CALENDAR_DAY_CLASS, TIME_FIELD_CLASS, TIME_SEGMENT_CLASS,
};
use foundation_ui_wire::NodeKind;

use super::{
    collection_input, content_button, form_input, style, DesktopDirection, DesktopNode,
    ResponsiveTabs,
};
use crate::desktop::{
    keyboard::{
        enabled_tabs, has_class, is_radio_group, is_tabs_strip, radio_group_tab_stop_id,
        tab_choice, tabs_strip_tab_stop_id,
    },
    responsive_tabs::preferred,
};

/// Lazily built frame-wide lookup tables shared across one surface render pass.
#[derive(Default)]
pub(super) struct RenderCache<'a> {
    plot_labels: OnceCell<BTreeMap<&'a str, &'a str>>,
}

impl<'a> RenderCache<'a> {
    /// Build the named text map once per render pass when a drawing requests it.
    pub(super) fn plot_labels(&self, root: &'a DesktopNode) -> &BTreeMap<&'a str, &'a str> {
        self.plot_labels.get_or_init(|| {
            let mut labels = BTreeMap::new();
            super::drawing::collect_text(root, &mut labels);
            labels
        })
    }
}

/// Inherited layout, direction, ancestor state, and frame cache for element rendering.
#[derive(Clone, Copy)]
pub(super) struct RenderScope<'a> {
    pub(super) viewport: style::Viewport,
    pub(super) direction: DesktopDirection,
    pub(super) ancestors: RenderAncestors<'a>,
    pub(super) cache: &'a RenderCache<'a>,
}

impl<'a> RenderScope<'a> {
    /// Start a render scope at a root or overlay boundary.
    pub(super) fn root(
        viewport: style::Viewport,
        direction: DesktopDirection,
        cache: &'a RenderCache<'a>,
    ) -> Self {
        Self {
            viewport,
            direction,
            ancestors: RenderAncestors::root(style::is_narrow(viewport.width)),
            cache,
        }
    }

    /// Update the inherited reading direction without changing ancestors.
    pub(super) fn with_direction(mut self, direction: DesktopDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Descend into a child of `node` with updated ancestor context.
    pub(super) fn enter(self, node: &'a DesktopNode, direction: DesktopDirection) -> Self {
        Self {
            viewport: self.viewport,
            direction,
            ancestors: self.ancestors.enter(node),
            cache: self.cache,
        }
    }
}

#[derive(Clone, Copy)]
struct ResponsiveTabAncestor {
    more_id: u32,
    overflow_id: u32,
    menu_id: Option<u32>,
    in_overflow: bool,
    in_menu: bool,
    wide_selected: Option<u32>,
    strip_selected: Option<u32>,
    overflow_selected: Option<u32>,
}

/// Optional tab-stop winner inside an enclosing composite widget.
#[derive(Clone, Copy)]
enum TabStopScope {
    Absent,
    Present(Option<u32>),
}

impl TabStopScope {
    fn winner(self) -> Option<u32> {
        match self {
            Self::Absent | Self::Present(None) => None,
            Self::Present(Some(id)) => Some(id),
        }
    }

    fn matches_optional(self, id: u32) -> Option<bool> {
        match self {
            Self::Absent => None,
            Self::Present(selected) => Some(selected == Some(id)),
        }
    }
}

/// Lightweight inherited ancestor facts that replace per-node tree scans.
#[derive(Clone, Copy)]
pub(super) struct RenderAncestors<'a> {
    parent: Option<&'a DesktopNode>,
    grandparent: Option<&'a DesktopNode>,
    route_scope: Option<&'a str>,
    responsive_tabs: Option<ResponsiveTabAncestor>,
    tabs_strip: TabStopScope,
    time_field: Option<(u32, Option<u32>)>,
    calendar_tab_stop: TabStopScope,
    tree_tab_stop: TabStopScope,
    radio_group_tab_stop: TabStopScope,
    narrow: bool,
}

impl<'a> RenderAncestors<'a> {
    fn root(narrow: bool) -> Self {
        Self {
            parent: None,
            grandparent: None,
            route_scope: None,
            responsive_tabs: None,
            tabs_strip: TabStopScope::Absent,
            time_field: None,
            calendar_tab_stop: TabStopScope::Absent,
            tree_tab_stop: TabStopScope::Absent,
            radio_group_tab_stop: TabStopScope::Absent,
            narrow,
        }
    }

    fn enter(self, node: &'a DesktopNode) -> Self {
        let route_scope = if super::route_history::is_scope(node) {
            node.name()
        } else {
            self.route_scope
        };
        if node.is_hidden() || !node.is_enabled() {
            return Self {
                parent: Some(node),
                grandparent: self.parent,
                route_scope,
                responsive_tabs: None,
                tabs_strip: TabStopScope::Absent,
                time_field: None,
                calendar_tab_stop: TabStopScope::Absent,
                tree_tab_stop: TabStopScope::Absent,
                radio_group_tab_stop: TabStopScope::Absent,
                narrow: self.narrow,
            };
        }

        let responsive_tabs = if let Some(tabs) = ResponsiveTabs::from_node(node) {
            Some(ResponsiveTabAncestor {
                more_id: tabs.more.id(),
                overflow_id: tabs.overflow.id(),
                menu_id: tabs.menu.map(DesktopNode::id),
                in_overflow: false,
                in_menu: false,
                wide_selected: preferred(tabs.wide_choices()).map(DesktopNode::id),
                strip_selected: preferred(enabled_tabs(tabs.strip)).map(DesktopNode::id),
                overflow_selected: preferred(enabled_tabs(tabs.overflow)).map(DesktopNode::id),
            })
        } else {
            self.responsive_tabs.map(|mut rt| {
                if node.id() == rt.overflow_id {
                    rt.in_overflow = true;
                }
                if Some(node.id()) == rt.menu_id {
                    rt.in_menu = true;
                }
                rt
            })
        };

        let tabs_strip = if is_tabs_strip(node) {
            TabStopScope::Present(tabs_strip_tab_stop_id(node))
        } else {
            self.tabs_strip
        };

        let time_field = if has_class(node, TIME_FIELD_CLASS) {
            Some((node.id(), form_input::time_tab_stop_id(node)))
        } else {
            self.time_field
        };

        let calendar_tab_stop = if has_class(node, CALENDAR_CLASS) {
            TabStopScope::Present(form_input::calendar_tab_stop_id(node))
        } else {
            self.calendar_tab_stop
        };

        let tree_tab_stop = if has_class(node, "collection-tree") {
            TabStopScope::Present(collection_input::tree_tab_stop_id(node))
        } else {
            self.tree_tab_stop
        };

        let radio_group_tab_stop = if is_radio_group(node) {
            TabStopScope::Present(radio_group_tab_stop_id(node))
        } else {
            self.radio_group_tab_stop
        };

        Self {
            parent: Some(node),
            grandparent: self.parent,
            route_scope,
            responsive_tabs,
            tabs_strip,
            time_field,
            calendar_tab_stop,
            tree_tab_stop,
            radio_group_tab_stop,
            narrow: self.narrow,
        }
    }

    /// Build the route-scoped scroll key for `node`.
    pub(super) fn scroll_key(self, node: &DesktopNode) -> super::viewport::ScrollKey {
        super::viewport::ScrollKey::for_node(node, self.route_scope)
    }

    /// Return whether `node` is the tab stop in its enclosing tab group.
    pub(super) fn tab_group_tab_stop(self, node: &DesktopNode) -> Option<bool> {
        if node.is_hidden() || !node.is_enabled() {
            return None;
        }
        if let Some(rt) = self.responsive_tabs {
            if node.id() == rt.more_id || rt.in_menu {
                return None;
            }
            let selected = if !self.narrow {
                rt.wide_selected
            } else if rt.in_overflow {
                rt.overflow_selected
            } else {
                rt.strip_selected
            };
            return Some(selected == Some(node.id()));
        }
        let matches = self.tabs_strip.matches_optional(node.id())?;
        tab_choice(node)?;
        Some(matches)
    }

    /// Return whether `node` is the tab stop in its enclosing time field.
    pub(super) fn time_tab_stop(self, node: &DesktopNode) -> Option<bool> {
        if node.is_hidden() || !node.is_enabled() || !has_class(node, TIME_SEGMENT_CLASS) {
            return None;
        }
        let (group_id, first) = self.time_field?;
        if self.parent.map(DesktopNode::id) != Some(group_id) {
            return None;
        }
        Some(first? == node.id())
    }

    /// Return whether `node` is the tab stop in its enclosing calendar.
    pub(super) fn calendar_tab_stop(self, node: &DesktopNode) -> Option<bool> {
        if node.is_hidden() || !node.is_enabled() || !has_class(node, CALENDAR_DAY_CLASS) {
            return None;
        }
        let first = self.calendar_tab_stop.winner()?;
        Some(first == node.id())
    }

    /// Return whether `node` is the tab stop in its enclosing tree.
    pub(super) fn tree_tab_stop(self, node: &DesktopNode) -> Option<bool> {
        if has_class(node, "tree-toggle") {
            return Some(false);
        }
        if !has_class(node, "tree-item") {
            return None;
        }
        let selected = self.tree_tab_stop.winner()?;
        Some(selected == node.id())
    }

    /// Return whether `node` is the tab stop in its enclosing radio group.
    pub(super) fn radio_group_tab_stop(self, node: &DesktopNode) -> Option<bool> {
        if node.is_hidden() || !node.is_enabled() || node.kind() != NodeKind::RADIO {
            return None;
        }
        let selected = self.radio_group_tab_stop.winner()?;
        Some(selected == node.id())
    }

    /// Resolve static table cell metadata from the immediate parent and grandparent.
    pub(super) fn table_cell(self, node: &DesktopNode) -> Option<collection_input::TableCell<'a>> {
        collection_input::table_cell_in_ancestors(self.parent, self.grandparent, node)
    }

    /// Find the sibling text input that shares the submit button's parent.
    pub(super) fn submit_input(self) -> Option<&'a DesktopNode> {
        self.parent?
            .children()
            .iter()
            .find(|child| child.is_text_field() && child.submit_action().is_some())
    }

    /// Return the trigger and content when the parent wraps a button with content.
    pub(super) fn content_button_parent(self) -> Option<(&'a DesktopNode, &'a DesktopNode)> {
        self.parent.and_then(content_button)
    }

    /// Check whether the immediate parent is a picture with a description.
    pub(super) fn in_picture_with_description(self) -> bool {
        self.parent
            .is_some_and(|parent| has_class(parent, "picture-with-description"))
    }
}
