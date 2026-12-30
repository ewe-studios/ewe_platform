//! Route desktop input for existing named overlay placements.

use std::{cell::Cell, collections::BTreeMap, rc::Rc, sync::Arc, time::Duration};

use foundation_ui::components::overlays::DESKTOP_OVERLAY_TRIGGER_CLASS;
use foundation_ui_wire::NodeKind;
use gpui::{Bounds, Context, Div, InteractiveElement, Pixels, Stateful, StatefulInteractiveElement};

use crate::desktop::keyboard::has_class;
use crate::EventInput;

use super::{find_node_id, tabs_focus, DesktopNode, Surface};

#[derive(Default)]
struct Pointer {
    trigger: bool,
    pane: bool,
    pending: Option<Arc<()>>,
    close_pending: Option<Arc<()>>,
}

#[derive(Default)]
pub(super) struct State {
    pointer: BTreeMap<String, Pointer>,
    switching: Option<String>,
    focused: Option<String>,
    suppressed: Option<String>,
    restore: Option<(String, String)>,
}

impl State {
    fn pointing(&self, anchor: &str) -> bool {
        self.pointer
            .get(anchor)
            .is_some_and(|pointer| pointer.trigger || pointer.pane || pointer.close_pending.is_some())
    }

    pub(super) fn shows(&self, anchor: &str) -> bool {
        self.suppressed.as_deref() != Some(anchor)
            && (self.focused.as_deref() == Some(anchor)
                || self.pointer.get(anchor).is_some_and(|p| {
                    p.pending.is_none() && (p.trigger || p.pane || p.close_pending.is_some())
                }))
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
        if self
            .switching
            .as_ref()
            .is_some_and(|name| !popups.contains_key(name))
        {
            self.switching = None;
        }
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

    pub(super) fn take_restored_focus(&mut self, root: &DesktopNode, pending: bool) -> Option<u32> {
        let (_, pane) = self.restore.as_ref()?;
        if tabs_focus::find_control(root, pane).is_some() {
            if !pending {
                self.restore = None;
            }
            return None;
        }
        let (anchor, _) = self.restore.take()?;
        Some(tabs_focus::find_control(root, &anchor)?.id())
    }

    fn set_hover(&mut self, anchor: &str, on_pane: bool, hover: bool, keep_closing: bool) {
        let pointer = self.pointer.entry(anchor.to_owned()).or_default();
        if on_pane {
            pointer.pane = hover;
        } else {
            pointer.trigger = hover;
        }
        if hover {
            pointer.close_pending = None;
        } else if !pointer.trigger
            && !pointer.pane
            && (pointer.pending.is_some() || !keep_closing)
        {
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
    let Some(anchor) = node.name() else {
        return view;
    };
    let Some(pane) = surface
        .popups
        .get(anchor)
        .into_iter()
        .flatten()
        .filter_map(|id| find_node_id(surface.view.root(), *id))
        .find(|pane| is_local(pane))
    else {
        return view;
    };
    let delay = delay_token(pane, "tooltip-delay-");
    let close_delay = delay_token(pane, "hover-close-delay-");
    watch_hover(view, anchor, false, delay, close_delay, cx)
}

fn delay_token(pane: &DesktopNode, prefix: &str) -> Option<Duration> {
    pane.classes().split_ascii_whitespace().find_map(|token| {
        token
            .strip_prefix(prefix)?
            .parse::<u64>()
            .ok()
            .map(Duration::from_millis)
    })
}

pub(super) fn pane(
    view: Stateful<Div>,
    node: &DesktopNode,
    trigger_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    if super::menu_input::pane(node) {
        use gpui::Styled;
        // The menu supplies its own border and padding.
        let frame = view
            .border(gpui::px(0.))
            .p_0()
            .bg(gpui::transparent_black());
        return super::menu_input::keep_open(frame, cx);
    }
    if is_local(node) {
        return match node.popup_anchor() {
            Some(anchor) => {
                let close_delay = delay_token(node, "hover-close-delay-");
                watch_hover(view, anchor, true, None, close_delay, cx)
            }
            None => view,
        };
    }
    if has_class(node, "popup-persistent") {
        return view;
    }
    let id = node.id();
    view.on_mouse_down_out(cx.listener(move |surface, event: &gpui::MouseDownEvent, window, cx| {
        if surface.pending || !surface.is_mounted() {
            return;
        }
        if trigger_bounds
            .get()
            .is_some_and(|bounds| bounds.contains(&event.position))
        {
            return;
        }
        if let Some((anchor, pane, action, ev)) =
            dismiss_action(surface.view.root(), &surface.popups, id)
        {
            if !pane.is_empty() {
                surface.overlay_input.wait_for_close(anchor, pane);
            }
            surface.activate(action, ev, window, cx);
            cx.stop_propagation();
        }
    }))
}

fn watch_hover(
    view: Stateful<Div>,
    anchor: &str,
    on_pane: bool,
    delay: Option<Duration>,
    close_delay: Option<Duration>,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    let anchor = anchor.to_owned();
    view.on_hover(cx.listener(move |surface, hovered: &bool, window, cx| {
        let input = &mut surface.overlay_input;
        let visible = input.shows(&anchor);
        let keep_closing = visible
            && close_delay.is_some_and(|duration| !duration.is_zero());
        input.set_hover(&anchor, on_pane, *hovered, keep_closing);
        cx.notify();
        if !hovered {
            if visible {
                if let Some(close_delay) = close_delay.filter(|d| !d.is_zero()) {
                    if let Some(pointer) = input.pointer.get_mut(&anchor) {
                        if !pointer.trigger && !pointer.pane {
                            let ticket = Arc::new(());
                            pointer.close_pending = Some(ticket.clone());
                            let name = anchor.clone();
                            let timer = cx.background_executor().timer(close_delay);
                            cx.spawn_in(window, async move |surface, cx| {
                                timer.await;
                                let _closed_surface = surface.update_in(cx, |surface, _, cx| {
                                    if !surface.is_mounted() {
                                        return;
                                    }
                                    let should_close = surface
                                        .overlay_input
                                        .pointer
                                        .get(&name)
                                        .is_some_and(|pointer| {
                                            !pointer.trigger
                                                && !pointer.pane
                                                && pointer
                                                    .close_pending
                                                    .as_ref()
                                                    .is_some_and(|current| {
                                                        Arc::ptr_eq(current, &ticket)
                                                    })
                                        });
                                    if should_close {
                                        surface.overlay_input.pointer.remove(&name);
                                        cx.notify();
                                    }
                                });
                            })
                            .detach();
                        }
                    }
                    return;
                }
                input.switching = Some(anchor.clone());
                // The next trigger can take over during this pointer transition.
                cx.on_next_frame(window, |surface, _, _| {
                    surface.overlay_input.switching = None;
                });
            }
            return;
        }
        let Some(delay) = delay else {
            return;
        };
        if visible
            || delay.is_zero()
            || input.switching.take().is_some_and(|other| other != anchor)
            || input
                .pointer
                .keys()
                .any(|name| name != &anchor && input.shows(name))
        {
            return;
        }
        let Some(pointer) = input.pointer.get_mut(&anchor) else {
            return;
        };
        let ticket = Arc::new(());
        pointer.pending = Some(ticket.clone());
        let name = anchor.clone();
        let timer = cx.background_executor().timer(delay);
        cx.spawn_in(window, async move |surface, cx| {
            timer.await;
            let _closed_surface = surface.update_in(cx, |surface, _, cx| {
                if !surface.is_mounted() {
                    return;
                }
                let Some(pointer) = surface.overlay_input.pointer.get_mut(&name) else {
                    return;
                };
                if pointer
                    .pending
                    .as_ref()
                    .is_some_and(|current| Arc::ptr_eq(current, &ticket))
                {
                    pointer.pending = None;
                    cx.notify();
                }
            });
        })
        .detach();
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
                    && !super::menu_input::pane(pane)
                    && !has_class(pane, "popup-persistent")
                    && (focus.name() == Some(anchor) || find_node_id(pane, focused).is_some())
            })?;
        let (action, event) =
            cancel(pane).or_else(|| tabs_focus::find_control(root, anchor)?.tap_action())?;
        Some((
            anchor.clone(),
            pane.name().unwrap_or_default().to_owned(),
            action.to_owned(),
            event,
        ))
    })
}

fn cancel(node: &DesktopNode) -> Option<(&str, EventInput)> {
    if node.kind() == NodeKind::MODAL {
        return None;
    }
    if node.kind() == NodeKind::CANCEL_BUTTON
        && (!node.is_hidden() || has_class(node, "popup-escape-dismiss"))
    {
        return node.tap_action();
    }
    if node.is_hidden() {
        return None;
    }
    node.children().iter().find_map(cancel)
}
