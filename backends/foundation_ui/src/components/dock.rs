//! Keep dock group identities and selections in application state.

use alloc::{
    collections::BTreeSet,
    string::{String, ToString},
    vec,
    vec::Vec,
};

use foundation_ui_traits::Html;

use super::Button;
use crate::shared::layout::{DOCK_PANEL_DRAG_CLASS, DOCK_SPLIT_DROP_CLASS};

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
