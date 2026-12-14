//! Remember named focus within each tab while its workspace stays mounted.

use std::collections::BTreeMap;

use super::{find_node_id, DesktopNode};
use crate::desktop::{keyboard::has_class, responsive_tabs::ResponsiveTabs};

#[derive(Default)]
pub(super) struct TabsFocus {
    last_control: BTreeMap<(String, String), String>,
    target: Option<(String, String, String)>,
}

struct Panel<'a> {
    workspace: &'a str,
    tab: &'a str,
    content: &'a DesktopNode,
}

impl TabsFocus {
    pub(super) fn capture(
        &mut self,
        root: &DesktopNode,
        focused: Option<u32>,
    ) -> Vec<(String, String)> {
        let mut panels = Vec::new();
        collect_panels(root, &mut panels);
        panels
            .into_iter()
            .map(|panel| {
                let key = (panel.workspace.to_owned(), panel.tab.to_owned());
                if let Some(control) = focused
                    .and_then(|id| find_node_id(panel.content, id))
                    .and_then(DesktopNode::name)
                {
                    self.last_control.insert(key.clone(), control.to_owned());
                }
                key
            })
            .collect()
    }

    pub(super) fn restore(&mut self, root: &DesktopNode, before: &[(String, String)]) {
        let mut panels = Vec::new();
        collect_panels(root, &mut panels);
        self.last_control
            .retain(|(workspace, _), _| panels.iter().any(|panel| panel.workspace == workspace));
        self.target = panels.into_iter().find_map(|panel| {
            let changed = before
                .iter()
                .any(|(workspace, old)| workspace == panel.workspace && old != panel.tab);
            if !changed {
                return None;
            }
            let key = (panel.workspace.to_owned(), panel.tab.to_owned());
            let control = self.last_control.get(&key)?.clone();
            let (workspace, tab) = key;
            Some((workspace, tab, control))
        });
    }

    pub(super) fn take_target(&mut self, root: &DesktopNode) -> Option<u32> {
        let (workspace, tab, control) = self.target.take()?;
        let mut panels = Vec::new();
        collect_panels(root, &mut panels);
        let panel = panels
            .into_iter()
            .find(|panel| panel.workspace == workspace && panel.tab == tab)?;
        find_control(panel.content, &control).map(DesktopNode::id)
    }
}

fn collect_panels<'a>(node: &'a DesktopNode, result: &mut Vec<Panel<'a>>) {
    if node.is_hidden() {
        return;
    }
    if has_class(node, "shell") {
        if let (Some(workspace), [tabs, content, ..]) = (node.name(), node.children()) {
            if let Some(tab) = selected_tab(tabs) {
                result.push(Panel {
                    workspace,
                    tab,
                    content,
                });
            }
        }
    }
    for child in node.children() {
        collect_panels(child, result);
    }
}

fn selected_tab(tabs: &DesktopNode) -> Option<&str> {
    if let Some(responsive) = ResponsiveTabs::from_node(tabs) {
        return responsive
            .wide_choices()
            .find(|tab| tab.tab_selected() == Some(true))
            .and_then(DesktopNode::value);
    }
    tabs.children()
        .first()
        .filter(|strip| has_class(strip, "tabs-strip"))?
        .children()
        .iter()
        .find(|tab| tab.tab_selected() == Some(true))
        .and_then(DesktopNode::value)
}

pub(super) fn find_control<'a>(node: &'a DesktopNode, name: &str) -> Option<&'a DesktopNode> {
    if node.is_hidden() || !node.is_enabled() {
        return None;
    }
    if node.name() == Some(name) {
        return Some(node);
    }
    node.children()
        .iter()
        .find_map(|child| find_control(child, name))
}
