//! Route visible tree navigation through named row and expansion controls.

use super::{find_node_id, DesktopControlKey, DesktopNode};
use crate::{desktop::keyboard::has_class, EventInput};

pub(super) enum TreeKey<'a> {
    Focus(u32),
    Activate(&'a str, EventInput),
}

pub(super) fn tree_key(root: &DesktopNode, id: u32, key: DesktopControlKey) -> Option<TreeKey<'_>> {
    let node = find_node_id(root, id).filter(|node| has_class(node, "tree-item"))?;
    let tree = tree_root(root, node)?;
    let parent = find_node_id(root, node.parent())?;
    let own_branch = parent
        .children()
        .first()
        .filter(|first| first.id() == id && has_class(parent, "tree-branch"))
        .map(|_| parent);
    match key {
        DesktopControlKey::Down | DesktopControlKey::Up => {
            let mut rows = Vec::new();
            visible_rows(tree, &mut rows);
            let current = rows.iter().position(|row| row.id() == id)?;
            let next = if key == DesktopControlKey::Down {
                current.checked_add(1)?
            } else {
                current.checked_sub(1)?
            };
            rows.get(next).map(|row| TreeKey::Focus(row.id()))
        }
        DesktopControlKey::Right if node.is_expanded() => {
            let mut rows = Vec::new();
            for child in own_branch?.children().iter().skip(2) {
                visible_rows(child, &mut rows);
            }
            rows.first().map(|row| TreeKey::Focus(row.id()))
        }
        DesktopControlKey::Right => expansion_action(own_branch?),
        DesktopControlKey::Left if node.is_expanded() => expansion_action(own_branch?),
        DesktopControlKey::Left => {
            let ancestor = match own_branch {
                Some(branch) => find_node_id(root, branch.parent())?,
                None => parent,
            };
            if has_class(ancestor, "tree-branch") {
                let row = ancestor.children().first().filter(|row| row.is_enabled())?;
                Some(TreeKey::Focus(row.id()))
            } else {
                None
            }
        }
        DesktopControlKey::Escape => None,
    }
}

pub(super) fn tree_tab_stop(root: &DesktopNode, node: &DesktopNode) -> Option<bool> {
    if has_class(node, "tree-toggle") {
        return Some(false);
    }
    if !has_class(node, "tree-item") {
        return None;
    }
    let tree = tree_root(root, node)?;
    let mut rows = Vec::new();
    visible_rows(tree, &mut rows);
    let selected = rows
        .iter()
        .find(|row| row.tab_selected() == Some(true))
        .or_else(|| rows.first())?;
    Some(selected.id() == node.id())
}

fn expansion_action(branch: &DesktopNode) -> Option<TreeKey<'_>> {
    let toggle = branch
        .children()
        .iter()
        .find(|node| has_class(node, "tree-toggle"))?;
    let (action, event) = toggle.tap_action()?;
    Some(TreeKey::Activate(action, event))
}

fn tree_root<'a>(root: &'a DesktopNode, node: &DesktopNode) -> Option<&'a DesktopNode> {
    let mut cursor = find_node_id(root, node.parent());
    while let Some(parent) = cursor {
        if has_class(parent, "collection-tree") {
            return Some(parent);
        }
        if parent.id() == root.id() {
            return None;
        }
        cursor = find_node_id(root, parent.parent());
    }
    None
}

fn visible_rows<'a>(node: &'a DesktopNode, rows: &mut Vec<&'a DesktopNode>) {
    if node.is_hidden() || !node.is_enabled() {
        return;
    }
    if has_class(node, "tree-item") {
        rows.push(node);
    }
    for child in node.children() {
        visible_rows(child, rows);
    }
}
