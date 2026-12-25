//! Remember the named control and viewport of a desktop view between visits.

use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    num::NonZeroUsize,
};

use foundation_ui::shared::tabs::REMEMBERED_VIEW_CLASS;
use foundation_ui_wire::NodeKind;
use gpui::ScrollHandle;

use super::{find_node_id, tabs_focus, viewport, DesktopNode};
use crate::desktop::keyboard::has_class;

/// Keep the most recent 32 inactive views by default.
pub(super) const DEFAULT_CAPACITY: NonZeroUsize = NonZeroUsize::new(32).unwrap();

#[derive(Clone)]
struct FocusedControl {
    name: String,
    kind: NodeKind,
}

pub(super) struct Bookmark {
    name: String,
    anchors: Vec<viewport::Anchor>,
}

pub(super) struct RouteHistory {
    capacity: NonZeroUsize,
    focus: BTreeMap<String, FocusedControl>,
    saved: VecDeque<Bookmark>,
    awaiting: Option<String>,
}

impl RouteHistory {
    pub(super) fn new(capacity: NonZeroUsize) -> Self {
        Self {
            capacity,
            focus: BTreeMap::new(),
            saved: VecDeque::new(),
            awaiting: None,
        }
    }

    pub(super) fn observe_focus(&mut self, root: &DesktopNode, focused: Option<u32>) {
        let Some(focused) = focused else { return };
        let Some(scope) = scope_for(root, focused) else {
            return;
        };
        let Some(node) = find_node_id(root, focused) else {
            return;
        };
        if let Some(name) = node.name() {
            self.focus.insert(
                scope.to_owned(),
                FocusedControl {
                    name: name.to_owned(),
                    kind: node.kind(),
                },
            );
        }
    }

    pub(super) fn capture(
        root: &DesktopNode,
        handles: &BTreeMap<viewport::ScrollKey, ScrollHandle>,
    ) -> Vec<Bookmark> {
        let mut scopes = Vec::new();
        collect_scopes(root, &mut scopes);
        scopes
            .into_iter()
            .map(|(scope, node)| Bookmark {
                name: scope.to_owned(),
                anchors: viewport::capture_route(node, handles, scope),
            })
            .collect()
    }

    pub(super) fn restore(
        &mut self,
        root: &DesktopNode,
        before: Vec<Bookmark>,
    ) -> Vec<viewport::Anchor> {
        let mut scopes = Vec::new();
        collect_scopes(root, &mut scopes);
        let mut restored = Vec::new();
        let mut continuing = BTreeSet::new();
        for bookmark in before {
            if scopes.iter().any(|(scope, _)| *scope == bookmark.name) {
                continuing.insert(bookmark.name);
                restored.extend(bookmark.anchors);
            } else if !bookmark.anchors.is_empty() || self.focus.contains_key(&bookmark.name) {
                self.saved.push_back(bookmark);
            }
        }
        for (scope, _) in scopes {
            if continuing.contains(scope) {
                continue;
            }
            if let Some(index) = self.saved.iter().position(|saved| saved.name == scope) {
                let bookmark = self.saved.remove(index).expect("Find the saved view");
                restored.extend(bookmark.anchors);
                if self.focus.contains_key(scope) {
                    self.awaiting = Some(bookmark.name);
                }
            }
        }
        while self.saved.len() > self.capacity.get() {
            if let Some(bookmark) = self.saved.pop_front() {
                self.focus.remove(&bookmark.name);
            }
        }
        self.focus.retain(|name, _| {
            find_scope(root, name).is_some() || self.saved.iter().any(|saved| saved.name == *name)
        });
        restored
    }

    pub(super) fn take_target(&mut self, root: &DesktopNode) -> Option<u32> {
        let scope = self.awaiting.take()?;
        let target = self.focus.get(&scope)?;
        let id = find_scope(root, &scope)
            .and_then(|region| tabs_focus::find_control(region, &target.name))
            .filter(|control| control.kind() == target.kind)
            .map(DesktopNode::id);
        if id.is_none() {
            self.focus.remove(&scope);
        }
        id
    }
}

pub(super) fn is_scope(node: &DesktopNode) -> bool {
    node.name().is_some() && has_class(node, REMEMBERED_VIEW_CLASS)
}

pub(super) fn find_scope<'a>(root: &'a DesktopNode, name: &str) -> Option<&'a DesktopNode> {
    if root.is_hidden() {
        return None;
    }
    if is_scope(root) {
        return (root.name() == Some(name)).then_some(root);
    }
    root.children()
        .iter()
        .find_map(|child| find_scope(child, name))
}

pub(super) fn scope_for(root: &DesktopNode, id: u32) -> Option<&str> {
    if root.is_hidden() {
        return None;
    }
    if is_scope(root) {
        return find_node_id(root, id).and(root.name());
    }
    root.children()
        .iter()
        .find_map(|child| scope_for(child, id))
}

fn collect_scopes<'a>(root: &'a DesktopNode, scopes: &mut Vec<(&'a str, &'a DesktopNode)>) {
    if root.is_hidden() {
        return;
    }
    if let Some(name) = root.name().filter(|_| is_scope(root)) {
        scopes.push((name, root));
    } else {
        for child in root.children() {
            collect_scopes(child, scopes);
        }
    }
}
