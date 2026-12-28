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
    retained_control(node, name).filter(|control| control.is_enabled())
}

/// Keep the current button when a replacement view temporarily disables it.
pub(super) fn retained_control<'a>(node: &'a DesktopNode, name: &str) -> Option<&'a DesktopNode> {
    if node.is_hidden() {
        return None;
    }
    if node.name() == Some(name) && node.kind() == foundation_ui_wire::NodeKind::BUTTON {
        return Some(node);
    }
    if !node.is_enabled() {
        return None;
    }
    if node.name() == Some(name) {
        return Some(node);
    }
    node.children()
        .iter()
        .find_map(|child| retained_control(child, name))
}

type ControlBounds = std::rc::Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>;

/// Measure individual controls inside a scroll row that can exceed the viewport.
#[derive(Default)]
pub(super) struct Reveal {
    buttons: BTreeMap<u32, ControlBounds>,
}

impl Reveal {
    pub(super) fn collect(&mut self, node: &DesktopNode) {
        if node.is_hidden() || node.popup_anchor().is_some() {
            return;
        }
        if node.kind() == foundation_ui_wire::NodeKind::BUTTON || node.is_text_field() {
            self.buttons.entry(node.id()).or_default();
        }
        for child in node.children() {
            self.collect(child);
        }
    }

    pub(super) fn track(
        &self,
        id: u32,
        mut view: gpui::Stateful<gpui::Div>,
    ) -> gpui::Stateful<gpui::Div> {
        use gpui::{ParentElement, Styled};
        let Some(bounds) = self.buttons.get(&id).cloned() else {
            return view;
        };
        let top = view.style().border_widths.top.unwrap_or_default();
        let bottom = view.style().border_widths.bottom.unwrap_or_default();
        view.child(
            gpui::canvas(
                move |mut rect, window, _| {
                    let top = top.to_pixels(window.rem_size());
                    rect.origin.y -= top;
                    rect.size.height += top + bottom.to_pixels(window.rem_size());
                    bounds.set(Some(rect));
                },
                |_, (), _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
    }

    pub(super) fn show_within(
        &self,
        handle: &gpui::ScrollHandle,
        row: usize,
        focused: u32,
        nested_viewport: Option<gpui::Bounds<gpui::Pixels>>,
    ) {
        let viewport = handle.bounds();
        let Some(mut button) = self
            .buttons
            .get(&focused)
            .and_then(|value| value.get())
            .filter(|_| {
                nested_viewport.is_some()
                    || handle
                        .bounds_for_item(row)
                        .is_some_and(|r| r.size.height > viewport.size.height)
            })
        else {
            handle.scroll_to_item(row);
            return;
        };
        if let Some(nested) = nested_viewport {
            let top = button.origin.y.max(nested.top());
            let bottom = button.bottom().min(nested.bottom());
            if bottom >= top {
                button.origin.y = top;
                button.size.height = bottom - top;
            }
        }
        let delta = if button.top() < viewport.top() {
            viewport.top() - button.top()
        } else if button.bottom() > viewport.bottom() {
            viewport.bottom() - button.bottom()
        } else {
            return;
        };
        let mut offset = handle.offset();
        offset.y = (offset.y + delta).clamp(-handle.max_offset().y, gpui::px(0.));
        handle.set_offset(offset);
    }
}
