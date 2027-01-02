//! Route menu commands to the live trigger and keep the context point local to the surface.

use gpui::{
    Context, Div, InteractiveElement, KeyDownEvent, MouseButton, MouseDownEvent, Pixels, Point,
    Stateful, Window,
};

use super::{find_node_id, DesktopNode, Surface};
use crate::desktop::keyboard::has_class;

pub(super) struct Origin {
    anchor: String,
    point: Point<Pixels>,
}

impl Origin {
    pub(super) fn new(anchor: &str, point: Point<Pixels>) -> Self {
        Self {
            anchor: anchor.to_owned(),
            point,
        }
    }

    pub(super) fn position(&self, pane: &DesktopNode) -> Option<Point<Pixels>> {
        (pane.popup_anchor() == Some(self.anchor.as_str())).then_some(self.point)
    }
}

fn shortcuts(node: &DesktopNode) -> Option<&DesktopNode> {
    if node.is_hidden() {
        return None;
    }
    if has_class(node, "menu-shortcuts") && node.is_enabled() {
        return Some(node);
    }
    node.children().iter().find_map(shortcuts)
}

fn open(surface: &Surface) -> bool {
    surface.popups.values().flatten().any(|id| {
        find_node_id(surface.view.root(), *id).is_some_and(|node| has_class(node, "menu-root"))
    })
}

// Resolve the trigger before a leaf command removes its focused popup.
pub(super) fn return_target(surface: &Surface, origin: u32) -> Option<String> {
    let root = surface.view.root();
    let item = find_node_id(root, origin)?;
    if has_class(item, "menu-shortcuts") {
        return item.name().map(str::to_owned);
    }
    if !has_class(item, "menu-item") || has_class(item, "menu-submenu") {
        return None;
    }
    surface.popups.values().flatten().find_map(|id| {
        let pane = find_node_id(root, *id)?;
        has_class(pane, "menu-root").then(|| pane.popup_anchor().map(str::to_owned))?
    })
}

fn dispatch(
    surface: &mut Surface,
    command: &str,
    window: &mut Window,
    cx: &mut Context<Surface>,
) -> bool {
    let Some((action, mut event)) =
        shortcuts(surface.view.root()).and_then(DesktopNode::tap_action)
    else {
        return false;
    };
    event.value.push(':');
    event.value.push_str(command);
    surface.activate(action.to_owned(), event, window, cx);
    cx.stop_propagation();
    true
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
    let command = match (stroke.key.as_str(), mods.number_of_modifiers()) {
        ("escape", 0) if open(surface) => "escape",
        ("c", 1) if primary => "copy",
        ("v", 1) if primary => "paste",
        ("x", 1) if primary => "cut",
        ("f", 2) if primary && mods.shift => "search",
        ("t", 3) if mods.control && mods.shift && mods.alt => "check",
        _ => return false,
    };
    if surface.modal_focus.current().is_some()
        || surface
            .focused_node(window)
            .and_then(|id| find_node_id(surface.view.root(), id))
            .is_some_and(DesktopNode::is_text_field)
    {
        return false;
    }
    dispatch(surface, command, window, cx)
}

pub(super) fn outside(
    surface: &mut Surface,
    _: &MouseDownEvent,
    window: &mut Window,
    cx: &mut Context<Surface>,
) {
    let _ = super::app_menu_bar::outside(surface, cx);
    if open(surface) {
        dispatch(surface, "outside", window, cx);
    }
}

pub(super) fn keep_open(view: Stateful<Div>, cx: &Context<Surface>) -> Stateful<Div> {
    view.on_mouse_down(
        MouseButton::Left,
        cx.listener(|_, _, _, cx| cx.stop_propagation()),
    )
}

pub(super) fn button(
    view: Stateful<Div>,
    node: &DesktopNode,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    if has_class(node, "app-menu-trigger")
        || has_class(node, "popup-load-trigger")
        || (has_class(node, "menu-submenu") && node.tap_action().is_none())
    {
        return view;
    }
    if has_class(node, "menu-trigger") {
        return keep_open(view, cx);
    }
    if !has_class(node, "menu-submenu") {
        return view;
    }
    let id = node.id();
    // Restoring a scrolled popup can place another row below a stationary pointer.
    // Only pointer motion can request a new branch.
    view.on_mouse_move(
        cx.listener(move |surface, _: &gpui::MouseMoveEvent, window, cx| {
            let Some(button) = find_node_id(surface.view.root(), id) else {
                return;
            };
            if button
                .name()
                .is_some_and(|name| surface.popups.contains_key(name))
            {
                return;
            }
            if let Some((action, event)) = button.tap_action() {
                surface.activate(action.to_owned(), event, window, cx);
            }
        }),
    )
}

pub(super) fn pane(node: &DesktopNode) -> bool {
    has_class(node, "menu-root")
        || has_class(node, "menu-branch")
        || has_class(node, "app-menu-popup")
        || has_class(node, "app-menu-subpopup")
}

// Build leaf panes first. Each menu then consumes its prepared children without
// adding a full desktop element frame to the stack for each submenu level.
pub(super) fn prepare<'a>(
    surface: &'a Surface,
    viewport: super::style::Viewport,
    cache: &'a super::render_context::RenderCache<'a>,
    cx: &Context<Surface>,
) {
    surface.menu_panes.borrow_mut().clear();
    let root = surface.view.root();
    let mut pending = surface
        .popups
        .iter()
        .flat_map(|(anchor, ids)| {
            ids.iter().filter_map(move |id| {
                let node = find_node_id(root, *id)?;
                if !pane(node) {
                    return None;
                }
                let trigger = super::tabs_focus::find_control(root, anchor)
                    .or_else(|| find_open_control(root, root, anchor, &surface.app_menu_bar))?;
                let (_, direction) = super::match_node_direction(
                    root,
                    trigger.id(),
                    super::DesktopDirection::default(),
                )?;
                Some((node, trigger.id(), direction))
            })
        })
        .collect::<Vec<_>>();
    while let Some(index) = pending.iter().position(|(node, _, _)| {
        pending
            .iter()
            .all(|(_, trigger, _)| find_node_id(node, *trigger).is_none())
    }) {
        let (node, _, direction) = pending.swap_remove(index);
        let scope = super::render_context::RenderScope::root(viewport, direction, cache);
        if let Some(view) = super::element_content(node, surface, scope, cx) {
            surface.menu_panes.borrow_mut().insert(node.id(), view);
        }
    }
}
fn find_open_control<'a>(
    root: &'a DesktopNode,
    node: &'a DesktopNode,
    name: &str,
    app_menu_bar: &super::app_menu_bar::State,
) -> Option<&'a DesktopNode> {
    if app_menu_bar.is_hidden(root, node) {
        return None;
    }
    if node.name() == Some(name) && node.is_enabled() {
        return Some(node);
    }
    node.children()
        .iter()
        .find_map(|child| find_open_control(root, child, name, app_menu_bar))
}
