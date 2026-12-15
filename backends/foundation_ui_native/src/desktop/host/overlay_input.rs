//! Route desktop input for existing named overlay placements.

use std::collections::BTreeMap;

use foundation_ui::components::overlays::DESKTOP_OVERLAY_TRIGGER_CLASS;
use foundation_ui_wire::NodeKind;
use gpui::{Context, Div, Stateful, StatefulInteractiveElement};

use crate::desktop::keyboard::has_class;
use crate::EventInput;

use super::{find_node_id, tabs_focus, DesktopNode, Surface};

#[derive(Default)]
struct Pointer {
    trigger: bool,
    pane: bool,
}

#[derive(Default)]
pub(super) struct State {
    pointer: BTreeMap<String, Pointer>,
    focused: Option<String>,
    suppressed: Option<String>,
    restore: Option<(String, String)>,
}

impl State {
    fn pointing(&self, anchor: &str) -> bool {
        self.pointer
            .get(anchor)
            .is_some_and(|pointer| pointer.trigger || pointer.pane)
    }

    pub(super) fn shows(&self, anchor: &str) -> bool {
        self.suppressed.as_deref() != Some(anchor)
            && (self.focused.as_deref() == Some(anchor) || self.pointing(anchor))
    }

    pub(super) fn update_focus(&mut self, focused: Option<String>) {
        self.focused = focused;
        if self
            .suppressed
            .as_deref()
            .is_some_and(|name| self.focused.as_deref() != Some(name) && !self.pointing(name))
        {
            self.suppressed = None;
        }
    }

    pub(super) fn retain_anchors(&mut self, popups: &BTreeMap<String, Vec<u32>>) {
        self.pointer.retain(|anchor, _| popups.contains_key(anchor));
        if self
            .suppressed
            .as_ref()
            .is_some_and(|anchor| !popups.contains_key(anchor))
        {
            self.suppressed = None;
        }
    }

    pub(super) fn suppress_current(&mut self) -> bool {
        let active = self
            .focused
            .as_ref()
            .filter(|name| self.shows(name))
            .or_else(|| self.pointer.keys().find(|name| self.shows(name)));
        let Some(anchor) = active.cloned() else {
            return false;
        };
        self.suppressed = Some(anchor);
        true
    }

    pub(super) fn wait_for_close(&mut self, anchor: String, popup: String) {
        self.restore = Some((anchor, popup));
    }

    pub(super) fn take_restored_focus(&mut self, root: &DesktopNode) -> Option<u32> {
        let (_, pane) = self.restore.as_ref()?;
        if tabs_focus::find_control(root, pane).is_some() {
            return None;
        }
        let (anchor, _) = self.restore.take()?;
        Some(tabs_focus::find_control(root, &anchor)?.id())
    }

    fn set_hover(&mut self, anchor: &str, on_pane: bool, hover: bool) {
        let pointer = self.pointer.entry(anchor.to_owned()).or_default();
        if on_pane {
            pointer.pane = hover;
        } else {
            pointer.trigger = hover;
        }
        if !pointer.trigger && !pointer.pane {
            self.pointer.remove(anchor);
        }
    }
}

pub(super) fn is_local(pane: &DesktopNode) -> bool {
    has_class(pane, DESKTOP_OVERLAY_TRIGGER_CLASS)
}

pub(super) fn focused_local_anchor(
    root: &DesktopNode,
    popups: &BTreeMap<String, Vec<u32>>,
    focused: u32,
) -> Option<String> {
    let control = find_node_id(root, focused)?;
    popups.iter().find_map(|(anchor, ids)| {
        let pane = ids
            .iter()
            .filter_map(|id| find_node_id(root, *id))
            .find(|pane| {
                is_local(pane)
                    && (control.name() == Some(anchor) || find_node_id(pane, focused).is_some())
            })?;
        pane.popup_anchor().map(str::to_owned)
    })
}

pub(super) fn trigger(
    view: Stateful<Div>,
    node: &DesktopNode,
    surface: &Surface,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    let Some(anchor) = node.name().filter(|name| {
        surface.popups.get(*name).is_some_and(|ids| {
            ids.iter()
                .filter_map(|id| find_node_id(surface.view.root(), *id))
                .any(is_local)
        })
    }) else {
        return view;
    };
    watch_hover(view, anchor, false, cx)
}

pub(super) fn pane(
    view: Stateful<Div>,
    node: &DesktopNode,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    match node.popup_anchor().filter(|_| is_local(node)) {
        Some(anchor) => watch_hover(view, anchor, true, cx),
        None => view,
    }
}

fn watch_hover(
    view: Stateful<Div>,
    anchor: &str,
    on_pane: bool,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    let anchor = anchor.to_owned();
    view.on_hover(cx.listener(move |surface, hovered: &bool, _, cx| {
        surface.overlay_input.set_hover(&anchor, on_pane, *hovered);
        cx.notify();
    }))
}

pub(super) fn dismiss_action(
    root: &DesktopNode,
    popups: &BTreeMap<String, Vec<u32>>,
    focused: u32,
) -> Option<(String, String, String, EventInput)> {
    let focus = find_node_id(root, focused)?;
    popups.iter().find_map(|(anchor, ids)| {
        let pane = ids
            .iter()
            .filter_map(|id| find_node_id(root, *id))
            .find(|pane| {
                !is_local(pane)
                    && has_class(pane, "popover")
                    && (focus.name() == Some(anchor) || find_node_id(pane, focused).is_some())
            })?;
        let (action, event) = cancel(pane)?;
        Some((
            anchor.clone(),
            pane.name()?.to_owned(),
            action.to_owned(),
            event,
        ))
    })
}

fn cancel(node: &DesktopNode) -> Option<(&str, EventInput)> {
    if node.is_hidden() || node.kind() == NodeKind::MODAL {
        return None;
    }
    if node.kind() == NodeKind::CANCEL_BUTTON {
        return node.tap_action();
    }
    node.children().iter().find_map(cancel)
}
