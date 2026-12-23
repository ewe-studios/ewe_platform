//! Host-managed open state, keyboard navigation, and system menu sync for `AppMenuBar`.

use std::collections::BTreeMap;

use gpui::{
    Context, Div, InteractiveElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    Stateful, Window,
};

use super::{find_node_id, DesktopNode, Surface};
use crate::desktop::keyboard::has_class;

#[derive(Default)]
pub(super) struct State {
    open_menu: Option<String>,
    open_submenu: Option<String>,
    previous_focus: Option<u32>,
    initialized: bool,
    menus_synced: bool,
}

impl State {
    pub(super) fn invalidate_menus(&mut self) {
        self.menus_synced = false;
    }

    pub(super) fn sync_from_view(&mut self, view: &super::DesktopView, cx: &mut gpui::App) {
        let root = view.root();
        if !self.initialized {
            self.open_menu = first_initially_open_group(root).map(str::to_owned);
            self.initialized = true;
        }
        if let Some(open) = &self.open_menu {
            if find_group_by_name(root, open).is_none() {
                self.open_menu = None;
                self.open_submenu = None;
            }
        }
        if let Some(sub) = &self.open_submenu {
            let valid = self
                .open_menu
                .as_deref()
                .and_then(|menu| find_group_by_name(root, menu))
                .and_then(|group| find_submenu_by_name(group, sub))
                .is_some();
            if !valid {
                self.open_submenu = None;
            }
        }
        if !self.menus_synced {
            if let Some(menus) = view.app_menu_bar_menus() {
                cx.set_menus(menus);
            }
            self.menus_synced = true;
        }
    }

    pub(super) fn is_open(&self) -> bool {
        self.open_menu.is_some()
    }

    pub(super) fn is_trigger_open(&self, root: &DesktopNode, trigger: &DesktopNode) -> bool {
        if !has_class(trigger, "app-menu-trigger") {
            return false;
        }
        if !self.initialized {
            return trigger.tab_selected().unwrap_or(false);
        }
        let Some(open) = self.open_menu.as_deref() else {
            return false;
        };
        find_node_id(root, trigger.parent())
            .filter(|parent| has_class(parent, "app-menu-group"))
            .and_then(DesktopNode::name)
            == Some(open)
    }

    pub(super) fn is_node_open(&self, root: &DesktopNode, node: &DesktopNode) -> bool {
        if has_class(node, "app-menu-popup") {
            let Some(open) = self.open_menu.as_deref() else {
                return false;
            };
            return find_node_id(root, node.parent())
                .filter(|parent| has_class(parent, "app-menu-group"))
                .and_then(DesktopNode::name)
                == Some(open);
        }
        if has_class(node, "app-menu-subpopup") {
            let (Some(open_menu), Some(open_sub)) =
                (self.open_menu.as_deref(), self.open_submenu.as_deref())
            else {
                return false;
            };
            let Some(sub) = find_node_id(root, node.parent())
                .filter(|parent| has_class(parent, "app-menu-submenu"))
            else {
                return false;
            };
            if sub.name() != Some(open_sub) {
                return false;
            }
            return find_group_by_name(root, open_menu)
                .is_some_and(|group| find_node_id(group, sub.id()).is_some());
        }
        false
    }

    pub(super) fn is_hidden(&self, root: &DesktopNode, node: &DesktopNode) -> bool {
        if has_class(node, "app-menu-popup") || has_class(node, "app-menu-subpopup") {
            !self.is_node_open(root, node)
        } else {
            node.is_hidden()
        }
    }

    pub(super) fn merge_popups(&self, root: &DesktopNode, popups: &mut BTreeMap<String, Vec<u32>>) {
        for ids in popups.values_mut() {
            ids.retain(|id| {
                find_node_id(root, *id).is_none_or(|node| {
                    !has_class(node, "app-menu-popup") && !has_class(node, "app-menu-subpopup")
                })
            });
        }
        popups.retain(|_, ids| !ids.is_empty());
        let Some(open_menu) = self.open_menu.as_deref() else {
            return;
        };
        let Some(group) = find_group_by_name(root, open_menu) else {
            return;
        };
        if let Some(popup) = group
            .children()
            .iter()
            .find(|child| has_class(child, "app-menu-popup"))
        {
            if let Some(anchor) = popup.popup_anchor() {
                let ids = popups.entry(anchor.to_owned()).or_default();
                if !ids.contains(&popup.id()) {
                    ids.push(popup.id());
                }
            }
        }
        if let Some(open_sub) = self.open_submenu.as_deref() {
            if let Some(sub) = find_submenu_by_name(group, open_sub) {
                if let Some(subpopup) = sub
                    .children()
                    .iter()
                    .find(|child| has_class(child, "app-menu-subpopup"))
                {
                    if let Some(anchor) = subpopup.popup_anchor() {
                        let ids = popups.entry(anchor.to_owned()).or_default();
                        if !ids.contains(&subpopup.id()) {
                            ids.push(subpopup.id());
                        }
                    }
                }
            }
        }
    }

    pub(super) fn close(&mut self) -> Option<u32> {
        self.open_menu = None;
        self.open_submenu = None;
        self.previous_focus.take()
    }

    fn toggle_group(
        &mut self,
        group: &DesktopNode,
        current_focus: Option<u32>,
    ) -> Option<u32> {
        let name = group.name()?;
        if self.open_menu.as_deref() == Some(name) {
            self.open_menu = None;
            self.open_submenu = None;
            self.previous_focus = None;
            return group_trigger(group).map(DesktopNode::id);
        }
        if self.open_menu.is_none() {
            self.previous_focus = current_focus;
        }
        self.open_menu = Some(name.to_owned());
        self.open_submenu = None;
        group_trigger(group).map(DesktopNode::id)
    }

    fn switch_group(&mut self, root: &DesktopNode, forward: bool) -> Option<u32> {
        let open = self.open_menu.as_deref()?;
        let groups = enabled_groups(root);
        if groups.is_empty() {
            self.open_menu = None;
            self.open_submenu = None;
            return None;
        }
        let current = groups.iter().position(|group| group.name() == Some(open))?;
        let next = if forward {
            (current + 1) % groups.len()
        } else {
            (current + groups.len() - 1) % groups.len()
        };
        let target = groups[next];
        self.open_menu = target.name().map(str::to_owned);
        self.open_submenu = None;
        group_trigger(target).map(DesktopNode::id)
    }

    fn hover_group(&mut self, group: &DesktopNode) -> bool {
        if self.open_menu.is_none() {
            return false;
        }
        let Some(name) = group.name() else {
            return false;
        };
        if self.open_menu.as_deref() == Some(name) {
            return false;
        }
        self.open_menu = Some(name.to_owned());
        self.open_submenu = None;
        true
    }

    fn open_submenu(&mut self, sub: &DesktopNode) -> bool {
        let Some(name) = sub.name() else {
            return false;
        };
        if self.open_submenu.as_deref() == Some(name) {
            return false;
        }
        self.open_submenu = Some(name.to_owned());
        true
    }
}

pub(super) fn button(
    mut view: Stateful<Div>,
    node: &DesktopNode,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    if !node.is_enabled() {
        return view;
    }
    let id = node.id();
    if has_class(node, "app-menu-trigger") {
        view = view
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |surface, _: &MouseDownEvent, window, cx| {
                    let current_focus = surface.focused_node(window);
                    let focus_target = find_node_id(surface.view.root(), id)
                        .and_then(|trigger| find_node_id(surface.view.root(), trigger.parent()))
                        .filter(|group| has_class(group, "app-menu-group"))
                        .and_then(|group| {
                            surface
                                .app_menu_bar
                                .toggle_group(group, current_focus)
                        });
                    if let Some(target) = focus_target {
                        surface.focus_node(target, window, cx);
                    }
                    cx.notify();
                    cx.stop_propagation();
                }),
            )
            .on_mouse_move(
                cx.listener(move |surface, _: &MouseMoveEvent, window, cx| {
                    let switched = find_node_id(surface.view.root(), id)
                        .and_then(|trigger| find_node_id(surface.view.root(), trigger.parent()))
                        .filter(|group| has_class(group, "app-menu-group"))
                        .and_then(|group| {
                            surface
                                .app_menu_bar
                                .hover_group(group)
                                .then(|| group_trigger(group).map(DesktopNode::id))
                                .flatten()
                        });
                    if let Some(target) = switched {
                        surface.focus_node(target, window, cx);
                        cx.notify();
                    }
                }),
            );
        return view;
    }
    if has_class(node, "menu-submenu") {
        view = view
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |surface, _: &MouseDownEvent, _, cx| {
                    let opened = find_node_id(surface.view.root(), id)
                        .and_then(|trigger| find_node_id(surface.view.root(), trigger.parent()))
                        .filter(|sub| has_class(sub, "app-menu-submenu"))
                        .is_some_and(|sub| surface.app_menu_bar.open_submenu(sub));
                    if opened {
                        cx.notify();
                    }
                    cx.stop_propagation();
                }),
            )
            .on_mouse_move(
                cx.listener(move |surface, _: &MouseMoveEvent, _, cx| {
                    let opened = find_node_id(surface.view.root(), id)
                        .and_then(|trigger| find_node_id(surface.view.root(), trigger.parent()))
                        .filter(|sub| has_class(sub, "app-menu-submenu"))
                        .is_some_and(|sub| surface.app_menu_bar.open_submenu(sub));
                    if opened {
                        cx.notify();
                    }
                }),
            );
        return view;
    }
    view
}

pub(super) fn outside(surface: &mut Surface, cx: &mut Context<Surface>) -> bool {
    if surface.app_menu_bar.is_open() {
        surface.app_menu_bar.close();
        cx.notify();
        return true;
    }
    false
}

pub(super) fn key(
    surface: &mut Surface,
    key: &KeyDownEvent,
    window: &mut Window,
    cx: &mut Context<Surface>,
) -> bool {
    let stroke = &key.keystroke;
    let mods = stroke.modifiers;
    let primary = if cfg!(target_os = "macos") {
        mods.platform
    } else {
        mods.control
    };
    let in_text_field = surface
        .focused_node(window)
        .and_then(|id| find_node_id(surface.view.root(), id))
        .is_some_and(DesktopNode::is_text_field);

    // Primary shortcut (e.g. Command-O on macOS, Ctrl-O on Linux/Windows).
    if surface.modal_focus.current().is_none()
        && !in_text_field
        && primary
        && mods.number_of_modifiers() == 1
        && stroke.key.len() == 1
    {
        let token = format!("primary-{}", stroke.key);
        if let Some((action, event)) = surface.view.app_menu_shortcut_action(&token) {
            surface.app_menu_bar.close();
            surface.activate(action.to_owned(), event, window, cx);
            cx.stop_propagation();
            return true;
        }
    }

    if mods.number_of_modifiers() != 0 {
        return false;
    }

    if surface.app_menu_bar.is_open() {
        return handle_open_key(surface, stroke.key.as_str(), window, cx);
    }

    // Closed app menu bar: keyboard activation when a top-level trigger has focus.
    let Some(focused) = surface.focused_node(window) else {
        return false;
    };
    let Some(trigger) = find_node_id(surface.view.root(), focused)
        .filter(|node| has_class(node, "app-menu-trigger") && node.is_enabled())
    else {
        return false;
    };
    match stroke.key.as_str() {
        "enter" | "space" | "down" => {
            if let Some(group) = find_node_id(surface.view.root(), trigger.parent())
                .filter(|node| has_class(node, "app-menu-group"))
            {
                surface
                    .app_menu_bar
                    .toggle_group(group, Some(focused));
                cx.notify();
                cx.stop_propagation();
                return true;
            }
            false
        }
        "right" | "left" => {
            let forward = stroke.key == "right";
            let groups = enabled_groups(surface.view.root());
            if let Some(current) = groups
                .iter()
                .position(|group| group_trigger(group).is_some_and(|node| node.id() == focused))
            {
                let next = if forward {
                    (current + 1) % groups.len()
                } else {
                    (current + groups.len() - 1) % groups.len()
                };
                if let Some(target) = group_trigger(groups[next]).map(DesktopNode::id) {
                    surface.focus_node(target, window, cx);
                    cx.stop_propagation();
                    return true;
                }
            }
            false
        }
        _ => false,
    }
}

fn handle_open_key(
    surface: &mut Surface,
    key: &str,
    window: &mut Window,
    cx: &mut Context<Surface>,
) -> bool {
    let focused = surface.focused_node(window);
    match key {
        "escape" => {
            let restore = surface.app_menu_bar.close();
            if let Some(prev) = restore.filter(|&id| find_node_id(surface.view.root(), id).is_some())
            {
                surface.focus_node(prev, window, cx);
            }
            cx.notify();
            cx.stop_propagation();
            true
        }
        "right" => {
            // If focused on a submenu trigger, open that submenu first.
            if let Some(sub) = focused
                .and_then(|id| find_node_id(surface.view.root(), id))
                .filter(|node| has_class(node, "menu-submenu"))
                .and_then(|node| find_node_id(surface.view.root(), node.parent()))
                .filter(|node| has_class(node, "app-menu-submenu"))
            {
                surface.app_menu_bar.open_submenu(sub);
                if let Some(first) = first_submenu_item(sub) {
                    surface.focus_node(first, window, cx);
                }
                cx.notify();
                cx.stop_propagation();
                return true;
            }
            if let Some(target) = surface.app_menu_bar.switch_group(surface.view.root(), true) {
                surface.focus_node(target, window, cx);
                cx.notify();
                cx.stop_propagation();
                return true;
            }
            false
        }
        "left" => {
            if let Some(open_sub) = surface.app_menu_bar.open_submenu.clone() {
                let in_sub = focused.is_some_and(|id| {
                    surface
                        .app_menu_bar
                        .open_menu
                        .as_deref()
                        .and_then(|menu| find_group_by_name(surface.view.root(), menu))
                        .and_then(|group| find_submenu_by_name(group, &open_sub))
                        .and_then(|sub| {
                            sub.children()
                                .iter()
                                .find(|child| has_class(child, "app-menu-subpopup"))
                        })
                        .is_some_and(|popup| find_node_id(popup, id).is_some())
                });
                if in_sub {
                    let trigger_id = surface
                        .app_menu_bar
                        .open_menu
                        .as_deref()
                        .and_then(|menu| find_group_by_name(surface.view.root(), menu))
                        .and_then(|group| find_submenu_by_name(group, &open_sub))
                        .and_then(group_trigger)
                        .map(DesktopNode::id);
                    surface.app_menu_bar.open_submenu = None;
                    if let Some(target) = trigger_id {
                        surface.focus_node(target, window, cx);
                    }
                    cx.notify();
                    cx.stop_propagation();
                    return true;
                }
            }
            if let Some(target) = surface
                .app_menu_bar
                .switch_group(surface.view.root(), false)
            {
                surface.focus_node(target, window, cx);
                cx.notify();
                cx.stop_propagation();
                return true;
            }
            false
        }
        "down" | "up" => {
            let forward = key == "down";
            if let Some(target) = next_popup_item(surface, focused, forward) {
                surface.focus_node(target, window, cx);
                cx.notify();
                cx.stop_propagation();
                return true;
            }
            false
        }
        "enter" | "space" => {
            let Some(node) = focused.and_then(|id| find_node_id(surface.view.root(), id)) else {
                return false;
            };
            if has_class(node, "menu-submenu") {
                if let Some(sub) = find_node_id(surface.view.root(), node.parent())
                    .filter(|parent| has_class(parent, "app-menu-submenu"))
                {
                    surface.app_menu_bar.open_submenu(sub);
                    if let Some(first) = first_submenu_item(sub) {
                        surface.focus_node(first, window, cx);
                    }
                    cx.notify();
                    cx.stop_propagation();
                    return true;
                }
            }
            if has_class(node, "menu-item") && is_inside_app_menu_bar(surface.view.root(), node.id())
            {
                if let Some((action, event)) = node.tap_action() {
                    let action = action.to_owned();
                    surface.app_menu_bar.close();
                    surface.activate(action, event, window, cx);
                    cx.stop_propagation();
                    return true;
                }
            }
            false
        }
        _ => false,
    }
}

fn first_initially_open_group(root: &DesktopNode) -> Option<&str> {
    enabled_groups(root)
        .into_iter()
        .find(|group| {
            group_trigger(group).is_some_and(|trigger| trigger.tab_selected().unwrap_or(false))
        })
        .and_then(DesktopNode::name)
}

fn find_bar(node: &DesktopNode) -> Option<&DesktopNode> {
    if has_class(node, "app-menu-bar") {
        return Some(node);
    }
    node.children().iter().find_map(find_bar)
}

fn is_inside_app_menu_bar(root: &DesktopNode, id: u32) -> bool {
    find_bar(root).is_some_and(|bar| find_node_id(bar, id).is_some())
}

fn enabled_groups(root: &DesktopNode) -> Vec<&DesktopNode> {
    let mut out = Vec::new();
    let Some(bar) = find_bar(root) else {
        return out;
    };
    collect_groups(bar, &mut out);
    out.retain(|group| group_trigger(group).is_some_and(|trigger| trigger.is_enabled()));
    out
}

fn collect_groups<'a>(node: &'a DesktopNode, out: &mut Vec<&'a DesktopNode>) {
    if has_class(node, "app-menu-group") {
        out.push(node);
        return;
    }
    for child in node.children() {
        collect_groups(child, out);
    }
}

fn find_group_by_name<'a>(root: &'a DesktopNode, name: &str) -> Option<&'a DesktopNode> {
    enabled_groups(root)
        .into_iter()
        .find(|group| group.name() == Some(name))
}

fn find_submenu_by_name<'a>(node: &'a DesktopNode, name: &str) -> Option<&'a DesktopNode> {
    if has_class(node, "app-menu-submenu") && node.name() == Some(name) {
        return Some(node);
    }
    node.children()
        .iter()
        .find_map(|child| find_submenu_by_name(child, name))
}

fn group_trigger(group: &DesktopNode) -> Option<&DesktopNode> {
    group
        .children()
        .first()
        .filter(|child| has_class(child, "menu-trigger"))
}

fn first_submenu_item(sub: &DesktopNode) -> Option<u32> {
    let popup = sub
        .children()
        .iter()
        .find(|child| has_class(child, "app-menu-subpopup"))?;
    popup_items(popup).into_iter().next()
}

fn popup_items(popup: &DesktopNode) -> Vec<u32> {
    popup
        .children()
        .iter()
        .filter_map(|child| {
            if has_class(child, "app-menu-submenu") {
                group_trigger(child)
                    .filter(|trigger| trigger.is_enabled())
                    .map(DesktopNode::id)
            } else if has_class(child, "menu-item") && child.is_enabled() {
                Some(child.id())
            } else {
                None
            }
        })
        .collect()
}

fn next_popup_item(surface: &Surface, focused: Option<u32>, forward: bool) -> Option<u32> {
    let root = surface.view.root();
    let group = find_group_by_name(root, surface.app_menu_bar.open_menu.as_deref()?)?;
    let active_popup = surface
        .app_menu_bar
        .open_submenu
        .as_deref()
        .and_then(|name| find_submenu_by_name(group, name))
        .and_then(|sub| {
            sub.children()
                .iter()
                .find(|child| has_class(child, "app-menu-subpopup"))
        })
        .filter(|popup| focused.is_some_and(|id| find_node_id(popup, id).is_some()))
        .or_else(|| {
            group
                .children()
                .iter()
                .find(|child| has_class(child, "app-menu-popup"))
        })?;
    let items = popup_items(active_popup);
    if items.is_empty() {
        return None;
    }
    let Some(current) = focused.and_then(|id| items.iter().position(|&item| item == id)) else {
        return if forward {
            items.first().copied()
        } else {
            items.last().copied()
        };
    };
    let next = if forward {
        (current + 1) % items.len()
    } else {
        (current + items.len() - 1) % items.len()
    };
    items.get(next).copied()
}
