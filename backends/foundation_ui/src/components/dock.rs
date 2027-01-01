//! Keep dock group identities and selections in application state.

use alloc::{
    borrow::{Cow, ToOwned},
    collections::BTreeSet,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use foundation_ui_traits::{Html, HtmlText};

use super::{
    menus::{Menu, MenuCommand, MenuEntry, MenuPopupPlacement},
    navigation::{ResizableAxis, ResizableDividerSpec, ResizableGroup, ResizablePanel},
    Button, Tab,
};
use crate::shared::{
    layout::{DOCK_GROUP_DROP_CLASS, DOCK_PANEL_DRAG_CLASS, DOCK_SPLIT_DROP_CLASS},
    tabs::TAB_SCROLL_CLASS,
};

/// The edge of an existing group where a new split begins.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DockEdge {
    /// Split to the left of the target.
    Left,
    /// Split to the right of the target.
    Right,
    /// Split above the target.
    Top,
    /// Split below the target.
    Bottom,
}

/// A named group of panels with a selection that survives collapse.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DockGroup {
    name: String,
    panels: Vec<String>,
    selected: Option<String>,
    open: bool,
}

impl DockGroup {
    /// Set the group name, its panel order, and an existing selection.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        panels: impl IntoIterator<Item = impl Into<String>>,
        selected: impl Into<String>,
    ) -> Option<Self> {
        let group = Self {
            name: name.into(),
            panels: panels.into_iter().map(Into::into).collect(),
            selected: Some(selected.into()),
            open: true,
        };
        group.valid().then_some(group)
    }

    /// Return the stable group name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Return the stable panel names in presentation order.
    #[must_use]
    pub fn panels(&self) -> &[String] {
        &self.panels
    }

    /// Return the current panel even if the group is closed.
    #[must_use]
    pub fn selected(&self) -> Option<&str> {
        self.selected.as_deref()
    }

    /// Return true when the group is open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open
    }

    fn valid(&self) -> bool {
        let mut seen = BTreeSet::new();
        !self.name.is_empty()
            && self
                .panels
                .iter()
                .all(|name| !name.is_empty() && seen.insert(name))
            && match self.selected() {
                Some(selected) => self.panels.iter().any(|panel| panel == selected),
                None => self.panels.is_empty(),
            }
    }
}

/// The position of one named group relative to another group.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DockSplit {
    /// The name of the new group.
    pub group: String,
    /// The name of the neighboring group.
    pub anchor: String,
    /// The edge of the anchor where the group begins.
    pub edge: DockEdge,
}

/// An application's saved dock groups and their split positions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DockSnapshot {
    /// Groups in presentation order.
    pub groups: Vec<DockGroup>,
    /// Split placements in the order the application created them.
    pub splits: Vec<DockSplit>,
}

/// The committed dock layout, independent of the current drag.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DockLayout(DockSnapshot);

impl DockLayout {
    /// Build a layout and reject repeated group or panel names.
    #[must_use]
    pub fn new(groups: impl IntoIterator<Item = DockGroup>) -> Option<Self> {
        Self::restore(DockSnapshot {
            groups: groups.into_iter().collect(),
            splits: Vec::new(),
        })
    }

    /// Restore a saved layout. Each split must follow an existing anchor.
    #[must_use]
    pub fn restore(snapshot: DockSnapshot) -> Option<Self> {
        let mut groups = BTreeSet::new();
        let mut panels = BTreeSet::new();
        for group in &snapshot.groups {
            if !group.valid()
                || !groups.insert(group.name())
                || !group.panels().iter().all(|panel| panels.insert(panel))
            {
                return None;
            }
        }
        for split in &snapshot.splits {
            if !groups.remove(split.group.as_str()) {
                return None;
            }
        }
        for split in &snapshot.splits {
            if !groups.contains(split.anchor.as_str()) {
                return None;
            }
            groups.insert(split.group.as_str());
        }
        Some(Self(snapshot))
    }

    /// Save the current layout by name.
    #[must_use]
    pub fn snapshot(&self) -> DockSnapshot {
        self.0.clone()
    }

    /// Return a group by its stable name.
    #[must_use]
    pub fn group(&self, name: &str) -> Option<&DockGroup> {
        self.0.groups.iter().find(|group| group.name == name)
    }

    /// Return the group and edge used to position this split.
    #[must_use]
    pub fn split_at(&self, group: &str) -> Option<(&str, DockEdge)> {
        let split = self.0.splits.iter().find(|split| split.group == group)?;
        Some((&split.anchor, split.edge))
    }

    /// Change visibility and keep the selected panel.
    pub fn set_open(&mut self, group: &str, open: bool) -> bool {
        let Some(group) = self.0.groups.iter_mut().find(|entry| entry.name == group) else {
            return false;
        };
        let changed = group.open != open;
        group.open = open;
        changed
    }

    /// Render a named handle for an available panel.
    #[must_use]
    pub fn panel_handle(&self, panel: &str, button: Button) -> Html {
        let available = self
            .0
            .groups
            .iter()
            .any(|group| group.open && group.panels.iter().any(|name| name == panel));
        button
            .append_class(DOCK_PANEL_DRAG_CLASS)
            .with_value(panel.to_string())
            .render(available)
    }

    /// Render a named split target. Keyboard activation moves the supplied panel.
    #[must_use]
    pub fn split_target(&self, anchor: &str, keyboard_panel: &str, button: Button) -> Html {
        let available = self.group(anchor).is_some_and(DockGroup::is_open);
        button
            .append_class(DOCK_SPLIT_DROP_CLASS)
            .with_value(keyboard_panel.to_string())
            .render(available)
    }

    /// Move a named panel to a new group on the target edge.
    pub fn move_to_split(
        &mut self,
        panel: &str,
        anchor: &str,
        split: &str,
        edge: DockEdge,
    ) -> bool {
        if split.is_empty()
            || self.group(split).is_some()
            || !self.group(anchor).is_some_and(DockGroup::is_open)
        {
            return false;
        }
        let Some((source, index)) = self.0.groups.iter_mut().find_map(|group| {
            let index = group.panels.iter().position(|name| name == panel)?;
            Some((group, index))
        }) else {
            return false;
        };
        if !source.open || (source.name == anchor && source.panels.len() == 1) {
            return false;
        }
        let panel = source.panels.remove(index);
        if source.selected() == Some(panel.as_str()) {
            source.selected = source
                .panels
                .get(index)
                .or_else(|| source.panels.last())
                .cloned();
        }
        self.0.groups.push(DockGroup {
            name: split.to_string(),
            panels: vec![panel.clone()],
            selected: Some(panel),
            open: true,
        });
        self.0.splits.push(DockSplit {
            group: split.to_string(),
            anchor: anchor.to_string(),
            edge,
        });
        true
    }
}

/// Presentation style for dock group headers.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DockPanelStyle {
    /// Single panels render a compact title row; multi-tab groups render a tab strip.
    #[default]
    Auto,
    /// Every group renders a tab strip.
    TabBar,
}

/// User-configurable dock workspace options.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Matches the five independent boolean toggle options in Dock"
)]
pub struct DockOptions {
    /// Header presentation for single-tab vs multi-tab groups.
    pub panel_style: DockPanelStyle,
    /// Prevent dragging panels between groups or splits.
    pub lock_layout: bool,
    /// Show close buttons on closable tabs.
    pub tab_close_buttons: bool,
    /// Keep the bottom tab strip visible when the bottom dock is collapsed.
    pub collapsed_bottom_tab_bar: bool,
    /// Paint 1-pixel split divider lines between groups.
    pub split_divider_lines: bool,
    /// Show edge dock toggle buttons.
    pub dock_toggle_buttons: bool,
}

impl Default for DockOptions {
    fn default() -> Self {
        Self {
            panel_style: DockPanelStyle::Auto,
            lock_layout: false,
            tab_close_buttons: false,
            collapsed_bottom_tab_bar: true,
            split_divider_lines: true,
            dock_toggle_buttons: true,
        }
    }
}

/// A dock group holding ordered panel keys and one active panel.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DockTabGroup {
    /// Stable group identifier.
    pub id: String,
    /// Ordered panel identifiers inside this group.
    pub tabs: Vec<String>,
    /// Currently active panel identifier.
    pub active: String,
    /// Optional explicit width in pixels (used for center groups).
    pub width: Option<u32>,
}

impl DockTabGroup {
    /// Create a new group with ordered tabs and the initial active tab.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        tabs: impl IntoIterator<Item = impl Into<String>>,
        active: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            tabs: tabs.into_iter().map(Into::into).collect(),
            active: active.into(),
            width: None,
        }
    }

    /// Set an explicit requested width in pixels.
    #[must_use]
    pub const fn with_width(mut self, width: u32) -> Self {
        self.width = Some(width);
        self
    }
}

/// Saved snapshot of dock workspace groups, active tabs, sizes, and open states.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DockWorkspaceSnapshot {
    /// Left dock group.
    pub left: DockTabGroup,
    /// Whether the left dock is open.
    pub left_open: bool,
    /// Left dock width in pixels.
    pub left_width: u32,
    /// Center split groups in horizontal order.
    pub center: Vec<DockTabGroup>,
    /// Optional explicit width for the first center group after a split drag.
    pub center_split_width: Option<u32>,
    /// Bottom dock group.
    pub bottom: DockTabGroup,
    /// Whether the bottom dock is open.
    pub bottom_open: bool,
    /// Bottom dock height in pixels.
    pub bottom_height: u32,
    /// Right dock group.
    pub right: DockTabGroup,
    /// Whether the right dock is open.
    pub right_open: bool,
    /// Right dock width in pixels.
    pub right_width: u32,
}

/// Icon asset sources used by dock workspace headers and controls.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DockIcons {
    /// Icon shown when the left dock is open.
    pub left_open: Cow<'static, str>,
    /// Icon shown when the left dock is closed.
    pub left_closed: Cow<'static, str>,
    /// Icon shown when the right dock is open.
    pub right_open: Cow<'static, str>,
    /// Icon shown when the right dock is closed.
    pub right_closed: Cow<'static, str>,
    /// Icon shown when the bottom dock is open.
    pub bottom_open: Cow<'static, str>,
    /// Icon shown when the bottom dock is closed.
    pub bottom_closed: Cow<'static, str>,
    /// Icon shown on each group ellipsis menu button.
    pub ellipsis: Cow<'static, str>,
    /// Icon shown on tab and header close buttons.
    pub close: Cow<'static, str>,
}

impl DockIcons {
    /// Build standard dock icon paths under the given asset directory prefix.
    #[must_use]
    pub fn from_root(root: &str) -> Self {
        let root = root.trim_end_matches('/');
        Self {
            left_open: format!("{root}/panel-left.svg").into(),
            left_closed: format!("{root}/panel-left-open.svg").into(),
            right_open: format!("{root}/panel-right.svg").into(),
            right_closed: format!("{root}/panel-right-open.svg").into(),
            bottom_open: format!("{root}/panel-bottom.svg").into(),
            bottom_closed: format!("{root}/panel-bottom-open.svg").into(),
            ellipsis: format!("{root}/ellipsis.svg").into(),
            close: format!("{root}/close.svg").into(),
        }
    }
}

impl Default for DockIcons {
    fn default() -> Self {
        Self {
            left_open: Cow::Borrowed("/explorer-media/panel-left.svg"),
            left_closed: Cow::Borrowed("/explorer-media/panel-left-open.svg"),
            right_open: Cow::Borrowed("/explorer-media/panel-right.svg"),
            right_closed: Cow::Borrowed("/explorer-media/panel-right-open.svg"),
            bottom_open: Cow::Borrowed("/explorer-media/panel-bottom.svg"),
            bottom_closed: Cow::Borrowed("/explorer-media/panel-bottom-open.svg"),
            ellipsis: Cow::Borrowed("/explorer-media/ellipsis.svg"),
            close: Cow::Borrowed("/explorer-media/close.svg"),
        }
    }
}

/// Action and asset settings for default dock workspace panel chrome.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DockChrome {
    /// Action used for dividers, drop targets, and tab selections.
    pub gesture_action: Cow<'static, str>,
    /// Action used for edge toggles, close buttons, and group ellipsis menus.
    pub command_action: Cow<'static, str>,
    /// Optional prefix prepended to command button values.
    pub command_value_prefix: Cow<'static, str>,
    /// Whether generated interactive controls attach serialized server state.
    pub attach_state: bool,
    /// Icon asset paths for edge toggles, close buttons, and group menus.
    pub icons: DockIcons,
}

impl DockChrome {
    /// Create default dock chrome settings for gesture and command actions.
    #[must_use]
    pub fn new(
        gesture_action: impl Into<Cow<'static, str>>,
        command_action: impl Into<Cow<'static, str>>,
    ) -> Self {
        Self {
            gesture_action: gesture_action.into(),
            command_action: command_action.into(),
            command_value_prefix: Cow::Borrowed(""),
            attach_state: false,
            icons: DockIcons::default(),
        }
    }

    /// Prepend a prefix to command button values.
    #[must_use]
    pub fn with_command_value_prefix(mut self, prefix: impl Into<Cow<'static, str>>) -> Self {
        self.command_value_prefix = prefix.into();
        self
    }

    /// Attach serialized server state to interactive controls when true.
    #[must_use]
    pub const fn with_attach_state(mut self, attach_state: bool) -> Self {
        self.attach_state = attach_state;
        self
    }

    /// Replace the icon asset set used by dock headers and controls.
    #[must_use]
    pub fn with_icons(mut self, icons: DockIcons) -> Self {
        self.icons = icons;
        self
    }

    fn command_button(&self, command: &str, label: impl Into<HtmlText>) -> Button {
        let btn = Button::new(
            format!("dock-{command}"),
            label,
            self.command_action.clone(),
        )
        .with_value(self.command_value(command));
        if self.attach_state {
            btn.with_action_state()
        } else {
            btn
        }
    }

    fn command_value(&self, command: &str) -> String {
        format!("{}{command}", self.command_value_prefix)
    }
}

/// Stateful multi-dock workspace supporting split, join, collapse, resize, close, save, and restore.
#[derive(Clone, Debug)]
pub struct DockWorkspace {
    state: DockWorkspaceSnapshot,
    saved: Option<DockWorkspaceSnapshot>,
    /// Independent workspace options.
    pub options: DockOptions,
    open_group_menu: Option<String>,
    mobile_active: Option<String>,
    split_seq: usize,
}

impl DockWorkspace {
    /// Create a workspace from the given initial snapshot.
    #[must_use]
    pub const fn new(initial: DockWorkspaceSnapshot) -> Self {
        Self {
            state: initial,
            saved: None,
            options: DockOptions {
                panel_style: DockPanelStyle::Auto,
                lock_layout: false,
                tab_close_buttons: false,
                collapsed_bottom_tab_bar: true,
                split_divider_lines: true,
                dock_toggle_buttons: true,
            },
            open_group_menu: None,
            mobile_active: None,
            split_seq: 0,
        }
    }

    /// Return the current live workspace snapshot.
    #[must_use]
    pub const fn state(&self) -> &DockWorkspaceSnapshot {
        &self.state
    }

    /// Return the identifier of the group whose ellipsis menu is open, if any.
    #[must_use]
    pub fn open_group_menu(&self) -> Option<&str> {
        self.open_group_menu.as_deref()
    }

    /// Toggle the ellipsis menu for the named group.
    pub fn toggle_group_menu(&mut self, group_id: &str) {
        self.open_group_menu =
            (self.open_group_menu.as_deref() != Some(group_id)).then(|| group_id.to_owned());
    }

    /// Close any open group ellipsis menu.
    pub fn close_group_menu(&mut self) {
        self.open_group_menu = None;
    }

    /// Return true when the named panel can be closed.
    #[must_use]
    pub fn is_panel_closable(&self, panel: &str) -> bool {
        panel != "editor"
    }

    /// Return true when a saved layout is available to restore.
    #[must_use]
    pub const fn has_saved_layout(&self) -> bool {
        self.saved.is_some()
    }

    /// Save the current groups, active tabs, sizes, and open states.
    pub fn save_layout(&mut self) {
        self.open_group_menu = None;
        self.saved = Some(self.state.clone());
    }

    /// Restore the previously saved layout snapshot if one exists.
    pub fn restore_layout(&mut self) -> bool {
        self.open_group_menu = None;
        let Some(snapshot) = self.saved.clone() else {
            return false;
        };
        self.state = snapshot;
        self.mobile_active = None;
        true
    }

    /// Select a panel tab inside whichever group currently owns it.
    pub fn select_tab(&mut self, panel: &str) -> bool {
        self.open_group_menu = None;
        if self.state.bottom.tabs.iter().any(|t| t == panel) {
            if self.state.bottom.active != panel {
                panel.clone_into(&mut self.state.bottom.active);
                return true;
            }
            return false;
        }
        let prev_mobile = self.active_mobile_panel().map(ToOwned::to_owned);
        let mut group_changed = false;
        let mut found = false;
        for group in [&mut self.state.left, &mut self.state.right]
            .into_iter()
            .chain(self.state.center.iter_mut())
        {
            if group.tabs.iter().any(|t| t == panel) {
                found = true;
                if group.active != panel {
                    panel.clone_into(&mut group.active);
                    group_changed = true;
                }
                break;
            }
        }
        if !found {
            return false;
        }
        let mobile_changed = prev_mobile.as_deref() != Some(panel);
        if mobile_changed {
            self.mobile_active = Some(panel.to_owned());
        }
        group_changed || mobile_changed
    }

    /// Toggle visibility of the left, right, or bottom outer dock.
    pub fn toggle_edge(&mut self, edge: DockEdge) -> bool {
        self.open_group_menu = None;
        match edge {
            DockEdge::Left => {
                self.state.left_open = !self.state.left_open;
                true
            }
            DockEdge::Right => {
                self.state.right_open = !self.state.right_open;
                true
            }
            DockEdge::Bottom => {
                self.state.bottom_open = !self.state.bottom_open;
                true
            }
            DockEdge::Top => false,
        }
    }

    /// Set the width of the left dock within bounds.
    pub fn resize_left(&mut self, width: u32) -> bool {
        let next = width.clamp(120, 400);
        let changed = self.state.left_width != next;
        self.state.left_width = next;
        changed
    }

    /// Set the width of the right dock within bounds.
    pub fn resize_right(&mut self, width: u32) -> bool {
        let next = width.clamp(120, 400);
        let changed = self.state.right_width != next;
        self.state.right_width = next;
        changed
    }

    /// Set the height of the bottom dock within bounds.
    pub fn resize_bottom(&mut self, height: u32) -> bool {
        let next = height.clamp(80, 400);
        let changed = self.state.bottom_height != next;
        self.state.bottom_height = next;
        changed
    }

    /// Set the explicit split width of the primary center group.
    pub fn resize_center_primary(&mut self, width: u32) -> bool {
        let next = width.clamp(120, 900);
        let changed = self.state.center_split_width != Some(next);
        self.state.center_split_width = Some(next);
        changed
    }

    /// Close a panel tab unless it is non-closable.
    pub fn close_panel(&mut self, panel: &str) -> bool {
        self.open_group_menu = None;
        if !self.is_panel_closable(panel) {
            return false;
        }
        if let Some(removed) = self.remove_panel_from_outer(panel) {
            return removed;
        }
        let Some(pos) = self
            .state
            .center
            .iter()
            .position(|g| g.tabs.iter().any(|t| t == panel))
        else {
            return false;
        };
        Self::remove_tab(&mut self.state.center[pos], panel);
        if self.state.center[pos].tabs.is_empty() && self.state.center.len() > 1 {
            self.state.center.remove(pos);
        }
        true
    }

    /// Move `panel` into the center of `target_group_id`, or split at an edge.
    pub fn drop_panel(
        &mut self,
        panel: &str,
        target_group_id: &str,
        zone: Option<DockEdge>,
    ) -> bool {
        if self.options.lock_layout {
            return false;
        }
        if !self.has_panel(panel) {
            return false;
        }
        match zone {
            None => self.join_group(panel, target_group_id),
            Some(edge) => self.split_at_group(panel, target_group_id, edge),
        }
    }

    fn has_panel(&self, panel: &str) -> bool {
        self.state.left.tabs.iter().any(|t| t == panel)
            || self.state.right.tabs.iter().any(|t| t == panel)
            || self.state.bottom.tabs.iter().any(|t| t == panel)
            || self
                .state
                .center
                .iter()
                .any(|g| g.tabs.iter().any(|t| t == panel))
    }

    fn join_group(&mut self, panel: &str, target_group_id: &str) -> bool {
        if self
            .group_by_id(target_group_id)
            .is_none_or(|g| g.tabs.iter().any(|t| t == panel))
        {
            return false;
        }
        self.take_panel(panel);
        let Some(target) = self.group_by_id_mut(target_group_id) else {
            return false;
        };
        target.tabs.push(panel.to_owned());
        panel.clone_into(&mut target.active);
        true
    }

    fn split_at_group(&mut self, panel: &str, target_group_id: &str, edge: DockEdge) -> bool {
        // Check source has >1 tab if splitting relative to itself.
        let same_single = self
            .group_by_id(target_group_id)
            .is_some_and(|g| g.tabs.len() <= 1 && g.tabs.iter().any(|t| t == panel));
        if same_single {
            return false;
        }
        if !self.state.center.iter().any(|g| g.id == target_group_id) {
            return false;
        }
        self.take_panel(panel);
        let Some(pos) = self
            .state
            .center
            .iter()
            .position(|g| g.id == target_group_id)
        else {
            return false;
        };
        self.split_seq += 1;
        let split_id = format!("split-{}", self.split_seq);
        let new_group = DockTabGroup::new(split_id, [panel], panel);
        let insert_at = match edge {
            DockEdge::Left | DockEdge::Top => pos,
            DockEdge::Right | DockEdge::Bottom => pos + 1,
        };
        self.state.center.insert(insert_at, new_group);
        self.state.center_split_width = None;
        true
    }

    fn take_panel(&mut self, panel: &str) {
        let _ = self.remove_panel_from_outer(panel);
        if let Some(pos) = self
            .state
            .center
            .iter()
            .position(|g| g.tabs.iter().any(|t| t == panel))
        {
            Self::remove_tab(&mut self.state.center[pos], panel);
            if self.state.center[pos].tabs.is_empty() && self.state.center.len() > 1 {
                self.state.center.remove(pos);
                self.state.center_split_width = None;
            }
        }
    }

    fn remove_panel_from_outer(&mut self, panel: &str) -> Option<bool> {
        for (group, open) in [
            (&mut self.state.left, &mut self.state.left_open),
            (&mut self.state.right, &mut self.state.right_open),
            (&mut self.state.bottom, &mut self.state.bottom_open),
        ] {
            if group.tabs.iter().any(|t| t == panel) {
                Self::remove_tab(group, panel);
                if group.tabs.is_empty() {
                    *open = false;
                }
                return Some(true);
            }
        }
        None
    }

    fn remove_tab(group: &mut DockTabGroup, panel: &str) {
        if let Some(index) = group.tabs.iter().position(|t| t == panel) {
            group.tabs.remove(index);
            if group.active == panel {
                group.active = group
                    .tabs
                    .get(index)
                    .or_else(|| group.tabs.last())
                    .cloned()
                    .unwrap_or_default();
            }
        }
    }

    fn group_by_id(&self, id: &str) -> Option<&DockTabGroup> {
        if self.state.left.id == id {
            Some(&self.state.left)
        } else if self.state.right.id == id {
            Some(&self.state.right)
        } else if self.state.bottom.id == id {
            Some(&self.state.bottom)
        } else {
            self.state.center.iter().find(|g| g.id == id)
        }
    }

    fn group_by_id_mut(&mut self, id: &str) -> Option<&mut DockTabGroup> {
        if self.state.left.id == id {
            Some(&mut self.state.left)
        } else if self.state.right.id == id {
            Some(&mut self.state.right)
        } else if self.state.bottom.id == id {
            Some(&mut self.state.bottom)
        } else {
            self.state.center.iter_mut().find(|g| g.id == id)
        }
    }

    /// Render the full dock workspace with default panel chrome and caller-supplied panel bodies.
    #[must_use]
    pub fn render_workspace(
        &self,
        chrome: &DockChrome,
        panel_title: &dyn Fn(&str) -> Cow<'static, str>,
        render_body: &dyn Fn(&str) -> Html,
    ) -> Html {
        self.render_workspace_groups(
            &chrome.gesture_action,
            chrome.attach_state,
            &|group, placement| {
                self.render_group(chrome, group, placement, panel_title, render_body)
            },
        )
    }

    /// Render the dock workspace, adapting to a single active pane with a scrollable tab bar on mobile.
    #[must_use]
    pub fn render_workspace_for_mobile(
        &self,
        mobile: bool,
        chrome: &DockChrome,
        panel_title: &dyn Fn(&str) -> Cow<'static, str>,
        render_body: &dyn Fn(&str) -> Html,
    ) -> Html {
        if !mobile {
            return self.render_workspace(chrome, panel_title, render_body);
        }
        self.render_mobile_workspace(chrome, panel_title, render_body)
    }

    fn primary_panels(&self) -> Vec<&str> {
        let mut panels = Vec::new();
        for group in &self.state.center {
            panels.extend(group.tabs.iter().map(String::as_str));
        }
        panels.extend(self.state.left.tabs.iter().map(String::as_str));
        panels.extend(self.state.right.tabs.iter().map(String::as_str));
        panels
    }

    fn active_mobile_panel(&self) -> Option<&str> {
        let panels = self.primary_panels();
        if let Some(active) = self.mobile_active.as_deref() {
            if panels.contains(&active) {
                return Some(active);
            }
        }
        for group in &self.state.center {
            if !group.active.is_empty() && panels.contains(&group.active.as_str()) {
                return Some(group.active.as_str());
            }
        }
        panels.first().copied()
    }

    fn render_mobile_workspace(
        &self,
        chrome: &DockChrome,
        panel_title: &dyn Fn(&str) -> Cow<'static, str>,
        render_body: &dyn Fn(&str) -> Html,
    ) -> Html {
        let panels = self.primary_panels();
        let active_panel = self.active_mobile_panel().unwrap_or_default();
        let show_close = self.options.tab_close_buttons;
        let tabs: Vec<Html> = panels
            .iter()
            .map(|panel| {
                let title = panel_title(panel);
                self.render_tab_button(chrome, panel, &title, *panel == active_panel, show_close)
            })
            .collect();
        let strip = Tab::render_strip(
            "dock-mobile-tabs",
            format!("kit-dock-tabs-row {TAB_SCROLL_CLASS}"),
            "0",
            tabs,
        );
        let mut tab_scroll = Html::view_element(
            "Scroll",
            vec![
                ("id".into(), "dock-mobile-tab-scroll".into()),
                (
                    "class".into(),
                    format!("{TAB_SCROLL_CLASS} kit-dock-mobile-tab-scroll").into(),
                ),
                ("axis".into(), "horizontal".into()),
            ],
            false,
        );
        tab_scroll.children.push(strip);

        let mut active_pane = Html::view_element(
            "Stack",
            vec![
                ("id".into(), "dock-mobile-active-pane".into()),
                ("class".into(), "kit-dock-group kit-dock-mobile-pane".into()),
                ("spacing".into(), "0".into()),
            ],
            false,
        );
        if !active_panel.is_empty() {
            active_pane.children.push(render_body(active_panel));
        }

        let mut root = Html::view_element(
            "Stack",
            vec![
                ("id".into(), "dock-workspace".into()),
                ("class".into(), "kit-dock-workspace kit-dock-mobile".into()),
                ("axis".into(), "vertical".into()),
                ("spacing".into(), "0".into()),
            ],
            false,
        );
        root.children.push(tab_scroll);
        root.children.push(active_pane);

        let show_bottom = (self.state.bottom_open || self.options.collapsed_bottom_tab_bar)
            && !self.state.bottom.tabs.is_empty();
        if show_bottom {
            let bottom_placement = DockGroupPlacement {
                is_first_center: false,
                is_last_center: false,
                collapsed_bottom: !self.state.bottom_open,
            };
            let bottom_group = self.render_group(
                chrome,
                &self.state.bottom,
                bottom_placement,
                panel_title,
                render_body,
            );
            let mut bottom_wrap = Html::view_element(
                "Stack",
                vec![
                    ("id".into(), "dock-mobile-bottom".into()),
                    ("class".into(), "kit-dock-mobile-bottom".into()),
                    ("spacing".into(), "0".into()),
                ],
                false,
            );
            bottom_wrap.children.push(bottom_group);
            root.children.push(bottom_wrap);
        }

        root
    }

    /// Render a single dock tab button with optional close button and drag handle class.
    #[must_use]
    pub fn render_tab_button(
        &self,
        chrome: &DockChrome,
        panel: &str,
        title: &str,
        active: bool,
        show_close: bool,
    ) -> Html {
        let state_class = if active {
            "kit-dock-tab kit-dock-tab-active"
        } else {
            "kit-dock-tab kit-dock-tab-inactive"
        };
        let btn_classes = if self.options.lock_layout {
            format!("{state_class} selected-face")
        } else {
            format!("{state_class} selected-face {DOCK_PANEL_DRAG_CLASS}")
        };
        let tab = Tab::new(
            format!("dock-tab-{panel}"),
            title.to_owned(),
            chrome.gesture_action.clone(),
        );
        let tab = if chrome.attach_state {
            tab.with_action_state()
        } else {
            tab
        };
        let tab_btn = with_added_classes(tab.render(panel.to_owned(), active), &btn_classes);
        let close_btn = (show_close && self.is_panel_closable(panel))
            .then(|| Self::render_close_button(chrome, panel, title));
        let mut wrap = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("dock-tab-wrap-{panel}").into()),
                ("class".into(), state_class.into()),
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), "0".into()),
            ],
            false,
        );
        wrap.children.push(tab_btn);
        if let Some(close) = close_btn {
            wrap.children.push(close);
        }
        wrap
    }

    /// Render the full dock workspace (left, center groups + bottom, right) with custom group views.
    #[must_use]
    pub fn render_workspace_groups(
        &self,
        action: &str,
        attach_state: bool,
        render_group: &dyn Fn(&DockTabGroup, DockGroupPlacement) -> Html,
    ) -> Html {
        let center_row = self.render_center_row(action, attach_state, render_group);
        let center_column =
            self.render_center_column(center_row, action, attach_state, render_group);

        let left_visible = self.state.left_open && !self.state.left.tabs.is_empty();
        let right_visible = self.state.right_open && !self.state.right.tabs.is_empty();
        let mut left_body = render_group(&self.state.left, DockGroupPlacement::default());
        Self::attach_drop_target(&mut left_body, &self.state.left.id, action, attach_state);
        let mut right_body = render_group(&self.state.right, DockGroupPlacement::default());
        Self::attach_drop_target(&mut right_body, &self.state.right.id, action, attach_state);

        let mut outer_dividers = Vec::new();
        if left_visible {
            outer_dividers.push(ResizableDividerSpec {
                id: Cow::Borrowed("dock-divider-left"),
                label: Cow::Borrowed("Resize left dock"),
                target_pane: Cow::Borrowed("dock-pane-left"),
                action: Cow::Owned(action.to_owned()),
                attach_state,
                min: 120,
                max: 400,
                value: self.state.left_width,
                reverse: false,
            });
        }
        if right_visible {
            outer_dividers.push(ResizableDividerSpec {
                id: Cow::Borrowed("dock-divider-right"),
                label: Cow::Borrowed("Resize right dock"),
                target_pane: Cow::Borrowed("dock-pane-right"),
                action: Cow::Owned(action.to_owned()),
                attach_state,
                min: 120,
                max: 400,
                value: self.state.right_width,
                reverse: true,
            });
        }

        ResizableGroup::new("dock-workspace", ResizableAxis::Horizontal)
            .with_classes("kit-dock-workspace")
            .with_hidden_dividers(!self.options.split_divider_lines)
            .render_with_dividers(
                vec![
                    (
                        ResizablePanel::bounded("dock-pane-left", 120, 400, self.state.left_width)
                            .with_visible(left_visible),
                        left_body,
                    ),
                    (
                        ResizablePanel::grow("dock-center-area")
                            .with_classes("kit-dock-center-area"),
                        center_column,
                    ),
                    (
                        ResizablePanel::bounded(
                            "dock-pane-right",
                            120,
                            400,
                            self.state.right_width,
                        )
                        .with_visible(right_visible),
                        right_body,
                    ),
                ],
                outer_dividers,
            )
    }

    fn render_center_row(
        &self,
        action: &str,
        attach_state: bool,
        render_group: &dyn Fn(&DockTabGroup, DockGroupPlacement) -> Html,
    ) -> Html {
        let center_count = self.state.center.len();
        let center_panels: Vec<(ResizablePanel, Html)> = self
            .state
            .center
            .iter()
            .enumerate()
            .map(|(index, group)| {
                let placement = DockGroupPlacement {
                    is_first_center: index == 0,
                    is_last_center: index + 1 == center_count,
                    collapsed_bottom: false,
                };
                let mut panel = if center_count == 2 && index == 0 {
                    if let Some(width) = self.state.center_split_width {
                        ResizablePanel::bounded(format!("dock-pane-{}", group.id), 120, 900, width)
                    } else {
                        ResizablePanel::grow(format!("dock-pane-{}", group.id))
                            .with_classes("kit-dock-center-primary")
                    }
                } else if center_count == 2 && index == 1 {
                    let class = if self.state.center_split_width.is_none() {
                        "kit-dock-center-preview"
                    } else {
                        "kit-dock-center-grow"
                    };
                    ResizablePanel::grow(format!("dock-pane-{}", group.id)).with_classes(class)
                } else if let Some(width) = group.width {
                    ResizablePanel::bounded(format!("dock-pane-{}", group.id), 100, 800, width)
                } else {
                    ResizablePanel::grow(format!("dock-pane-{}", group.id))
                        .with_classes("kit-dock-center-grow")
                };
                panel = panel.with_visible(!group.tabs.is_empty());
                let mut body = render_group(group, placement);
                Self::attach_drop_target(&mut body, &group.id, action, attach_state);
                (panel, body)
            })
            .collect();

        let mut center_dividers = Vec::new();
        if center_count == 2 {
            let primary_id = format!("dock-pane-{}", self.state.center[0].id);
            let value = self.state.center_split_width.unwrap_or(217);
            let mut spec = ResizableDividerSpec {
                id: Cow::Borrowed("dock-divider-center"),
                label: Cow::Borrowed("Resize center split"),
                target_pane: Cow::Owned(primary_id),
                action: Cow::Owned(action.to_owned()),
                attach_state,
                min: 120,
                max: 900,
                value,
                reverse: false,
            };
            if self.state.center_split_width.is_none() {
                spec.target_pane =
                    Cow::Owned(format!("{} layout-splitter-measured", spec.target_pane));
            }
            center_dividers.push(spec);
        }

        ResizableGroup::new("dock-center-row", ResizableAxis::Horizontal)
            .with_classes("kit-dock-center-row")
            .with_hidden_dividers(!self.options.split_divider_lines)
            .render_with_dividers(center_panels, center_dividers)
    }

    fn render_center_column(
        &self,
        center_row: Html,
        action: &str,
        attach_state: bool,
        render_group: &dyn Fn(&DockTabGroup, DockGroupPlacement) -> Html,
    ) -> Html {
        let show_bottom_strip = self.state.bottom_open || self.options.collapsed_bottom_tab_bar;
        if !show_bottom_strip || self.state.bottom.tabs.is_empty() {
            return center_row;
        }
        let bottom_placement = DockGroupPlacement {
            is_first_center: false,
            is_last_center: false,
            collapsed_bottom: !self.state.bottom_open,
        };
        let mut bottom_body = render_group(&self.state.bottom, bottom_placement);
        Self::attach_drop_target(
            &mut bottom_body,
            &self.state.bottom.id,
            action,
            attach_state,
        );
        let bottom_panel = if self.state.bottom_open {
            ResizablePanel::bounded("dock-pane-bottom", 80, 400, self.state.bottom_height)
        } else {
            ResizablePanel::bounded("dock-pane-bottom", 30, 30, 30)
                .with_classes("kit-dock-bottom-collapsed")
        };
        let dividers = if self.state.bottom_open {
            vec![ResizableDividerSpec {
                id: Cow::Borrowed("dock-divider-bottom"),
                label: Cow::Borrowed("Resize bottom dock"),
                target_pane: Cow::Borrowed("dock-pane-bottom"),
                action: Cow::Owned(action.to_owned()),
                attach_state,
                min: 80,
                max: 400,
                value: self.state.bottom_height,
                reverse: true,
            }]
        } else {
            Vec::new()
        };
        ResizableGroup::new("dock-center-column", ResizableAxis::Vertical)
            .with_classes("kit-dock-center-column")
            .with_hidden_dividers(!self.options.split_divider_lines)
            .render_with_dividers(
                vec![
                    (
                        ResizablePanel::grow("dock-center-top").with_classes("kit-dock-center-top"),
                        center_row,
                    ),
                    (bottom_panel, bottom_body),
                ],
                dividers,
            )
    }

    fn render_group(
        &self,
        chrome: &DockChrome,
        group: &DockTabGroup,
        placement: DockGroupPlacement,
        panel_title: &dyn Fn(&str) -> Cow<'static, str>,
        render_body: &dyn Fn(&str) -> Html,
    ) -> Html {
        let is_tab_bar = group.tabs.len() > 1 || self.options.panel_style == DockPanelStyle::TabBar;

        let left_toggle =
            (placement.is_first_center && self.options.dock_toggle_buttons).then(|| {
                let (asset, label) = if self.state.left_open {
                    (chrome.icons.left_open.as_ref(), "Collapse left dock")
                } else {
                    (chrome.icons.left_closed.as_ref(), "Expand left dock")
                };
                Self::render_edge_toggle(chrome, "left", label, asset, is_tab_bar)
            });
        let right_toggle =
            (placement.is_last_center && self.options.dock_toggle_buttons).then(|| {
                let (asset, label) = if self.state.right_open {
                    (chrome.icons.right_open.as_ref(), "Collapse right dock")
                } else {
                    (chrome.icons.right_closed.as_ref(), "Expand right dock")
                };
                Self::render_edge_toggle(chrome, "right", label, asset, false)
            });
        let bottom_toggle = (group.id == "bottom" && self.options.dock_toggle_buttons).then(|| {
            let (asset, label) = if self.state.bottom_open {
                (chrome.icons.bottom_open.as_ref(), "Collapse bottom dock")
            } else {
                (chrome.icons.bottom_closed.as_ref(), "Expand bottom dock")
            };
            Self::render_edge_toggle(chrome, "bottom", label, asset, true)
        });

        let ellipsis_wrap = self.render_group_ellipsis(chrome, group);
        let leading = left_toggle.or(bottom_toggle);
        let header = if is_tab_bar {
            self.render_tab_bar_header(
                chrome,
                group,
                panel_title,
                leading,
                right_toggle,
                ellipsis_wrap,
            )
        } else {
            self.render_single_title_header(
                chrome,
                group,
                panel_title,
                leading,
                right_toggle,
                ellipsis_wrap,
            )
        };

        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("dock-group-{}", group.id).into()),
                ("class".into(), "kit-dock-group".into()),
                ("spacing".into(), "0".into()),
            ],
            false,
        );
        container.children.push(header);
        if !placement.collapsed_bottom {
            container.children.push(render_body(group.active.as_str()));
        }
        container
    }

    fn render_group_ellipsis(&self, chrome: &DockChrome, group: &DockTabGroup) -> Html {
        let menu_cmd = format!("menu-{}", group.id);
        let menu_icon = Button::icon_asset(
            format!("dock-menu-{}-icon", group.id),
            chrome.icons.ellipsis.clone(),
            14,
            "icon-tint kit-dock-icon",
        );
        let active_panel = group.active.as_str();
        let entries = if self.is_panel_closable(active_panel) {
            let cmd = format!("close-{active_panel}");
            let close = MenuCommand::new(
                format!("dock-{cmd}"),
                "Close",
                chrome.command_action.clone(),
                chrome.command_value(&cmd),
            )
            .with_utility_classes("kit-dock-menu-row selected-face");
            vec![MenuEntry::Command(if chrome.attach_state {
                close.with_action_state()
            } else {
                close
            })]
        } else {
            Vec::new()
        };
        Menu::new(
            format!("dock-menu-wrap-{}", group.id),
            "Panel menu",
            chrome
                .command_button(&menu_cmd, "Panel menu")
                .with_utility_classes("kit-dock-icon-btn selected-face"),
            entries,
        )
        .with_container_spacing("0")
        .with_trigger_content(menu_icon)
        .with_popup_id(format!("dock-group-menu-{}", group.id))
        .with_popup_anchor(format!("dock-menu-{}", group.id))
        .with_popup_placement(MenuPopupPlacement::TopRight)
        .with_popup_classes("kit-dock-group-menu")
        .render(self.open_group_menu.as_deref() == Some(group.id.as_str()))
    }

    fn render_tab_bar_header(
        &self,
        chrome: &DockChrome,
        group: &DockTabGroup,
        panel_title: &dyn Fn(&str) -> Cow<'static, str>,
        leading: Option<Html>,
        right_toggle: Option<Html>,
        ellipsis_wrap: Html,
    ) -> Html {
        let show_close = self.options.tab_close_buttons;
        let tabs: Vec<Html> = group
            .tabs
            .iter()
            .map(|panel| {
                let title = panel_title(panel);
                let active = panel == &group.active;
                self.render_tab_button(chrome, panel, &title, active, show_close)
            })
            .collect();
        let strip = Tab::render_strip(
            format!("dock-tabs-{}", group.id),
            "kit-dock-tabs-row",
            "0",
            tabs,
        );
        let mut header = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("dock-header-{}", group.id).into()),
                ("class".into(), "kit-dock-tab-bar".into()),
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), "0".into()),
            ],
            false,
        );
        if let Some(btn) = leading {
            let mut leading_cell = Html::view_element(
                "Stack",
                vec![
                    ("class".into(), "kit-dock-strip-leading".into()),
                    ("axis".into(), "horizontal".into()),
                ],
                false,
            );
            leading_cell.children.push(btn);
            header.children.push(leading_cell);
        }
        header.children.push(strip);
        header.children.push(Html::view_element(
            "Stack",
            vec![("class".into(), "kit-dock-grow".into())],
            false,
        ));
        let mut trailing_cell = Html::view_element(
            "Stack",
            vec![
                ("class".into(), "kit-dock-strip-trailing".into()),
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), "2".into()),
            ],
            false,
        );
        trailing_cell.children.push(ellipsis_wrap);
        if let Some(toggle) = right_toggle {
            trailing_cell.children.push(toggle);
        }
        header.children.push(trailing_cell);
        header
    }

    fn render_single_title_header(
        &self,
        chrome: &DockChrome,
        group: &DockTabGroup,
        panel_title: &dyn Fn(&str) -> Cow<'static, str>,
        leading: Option<Html>,
        right_toggle: Option<Html>,
        ellipsis_wrap: Html,
    ) -> Html {
        let panel = group.active.as_str();
        let title = panel_title(panel);
        let title_tab = Tab::new(
            format!("dock-tab-{panel}"),
            title.as_ref().to_owned(),
            chrome.gesture_action.clone(),
        );
        let title_tab = if chrome.attach_state {
            title_tab.with_action_state()
        } else {
            title_tab
        };
        let title_classes = if self.options.lock_layout {
            Cow::Borrowed("kit-dock-single-title selected-face")
        } else {
            Cow::Owned(format!(
                "kit-dock-single-title selected-face {DOCK_PANEL_DRAG_CLASS}"
            ))
        };
        let title_btn =
            with_added_classes(title_tab.render(panel.to_owned(), false), &title_classes);
        let close_btn = (self.options.tab_close_buttons && self.is_panel_closable(panel))
            .then(|| Self::render_close_button(chrome, panel, &title));
        let mut title_wrap = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("dock-title-{panel}").into()),
                ("class".into(), "kit-dock-title-wrap".into()),
                ("axis".into(), "horizontal".into()),
            ],
            false,
        );
        title_wrap.children.push(title_btn);

        let mut header = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("dock-header-{}", group.id).into()),
                ("class".into(), "kit-dock-title-row".into()),
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), "4".into()),
            ],
            false,
        );
        if let Some(btn) = leading {
            header.children.push(btn);
        }
        header.children.push(title_wrap);
        header.children.push(Html::view_element(
            "Stack",
            vec![("class".into(), "kit-dock-grow".into())],
            false,
        ));
        if let Some(close) = close_btn {
            header.children.push(close);
        }
        header.children.push(ellipsis_wrap);
        if let Some(toggle) = right_toggle {
            header.children.push(toggle);
        }
        header
    }

    fn render_close_button(chrome: &DockChrome, panel: &str, title: &str) -> Html {
        let icon = Button::icon_asset(
            format!("dock-close-{panel}-icon"),
            chrome.icons.close.clone(),
            12,
            "icon-tint kit-dock-close-icon",
        );
        chrome
            .command_button(&format!("close-{panel}"), format!("Close {title}"))
            .with_utility_classes("kit-dock-close-btn")
            .render_with_content(icon, true)
    }

    fn render_edge_toggle(
        chrome: &DockChrome,
        edge: &str,
        label: &str,
        asset: &str,
        in_strip: bool,
    ) -> Html {
        let icon = Button::icon_asset(
            format!("dock-toggle-{edge}-icon"),
            asset.to_owned(),
            14,
            "icon-tint kit-dock-icon",
        );
        let class = if in_strip {
            "kit-dock-icon-btn kit-dock-strip-toggle"
        } else {
            "kit-dock-icon-btn"
        };
        chrome
            .command_button(&format!("toggle-{edge}"), label.to_owned())
            .with_utility_classes(class)
            .render_with_content(icon, true)
    }

    fn attach_drop_target(view: &mut Html, group_id: &str, action: &str, attach_state: bool) {
        let drop_class = format!("{DOCK_GROUP_DROP_CLASS} dock-target-{group_id}");
        if let Some((_, existing)) = view
            .attributes
            .iter_mut()
            .find(|(key, _)| key.name() == Some("class"))
        {
            *existing = format!("{existing} {drop_class}").into();
        } else {
            view.attributes.push(("class".into(), drop_class.into()));
        }
        view.attributes
            .push(("ewe:on:tap".into(), action.to_owned().into()));
        if attach_state {
            let local = view.attributes.iter().find_map(|(name, value)| {
                (name.name() == Some("primal-id"))
                    .then(|| value.parse::<u32>().ok())
                    .flatten()
            });
            if let Some(local) = local {
                view.parts
                    .push(foundation_ui_traits::Part::state_marker(local));
            }
        }
    }
}

/// Placement flags passed to the dock group renderer.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DockGroupPlacement {
    /// True for the leftmost group in the center split row.
    pub is_first_center: bool,
    /// True for the rightmost group in the center split row.
    pub is_last_center: bool,
    /// True when rendering the collapsed bottom tab strip without its body.
    pub collapsed_bottom: bool,
}

fn with_added_classes(mut node: Html, classes: &str) -> Html {
    if let Some((_, current)) = node
        .attributes
        .iter_mut()
        .find(|(name, _)| name.name() == Some("class"))
    {
        *current = format!("{} {classes}", current.as_ref()).into();
    } else {
        node.attributes
            .push(("class".into(), classes.to_owned().into()));
    }
    node
}
