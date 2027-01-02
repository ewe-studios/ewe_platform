//! Place deferred desktop overlays against the actual bounds of their named trigger.

use gpui::{
    Anchor, AnyElement, App, AvailableSpace, Bounds, Edges, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, Styled, Window, anchored,
    point, px,
};

use super::{DesktopDirection, DesktopNode, Surface, find_node_id};
use crate::desktop::keyboard::has_class;
use foundation_ui_wire::NodeKind;
use std::{cell::Cell, rc::Rc, sync::Arc, time::Duration};

/// Report whether a native operating system picker owns the popup for `anchor`.
pub(super) fn is_native_active(surface: &Surface, anchor: &str) -> bool {
    surface.active_native_popup.as_deref() == Some(anchor)
        || surface.native_popup_closing.contains(anchor)
}

/// Resolve the dismiss action and event input for an open native popup anchor.
pub(super) fn native_dismiss_action(
    surface: &Surface,
    anchor: &str,
) -> Option<(String, crate::EventInput)> {
    let root = surface.view.root();
    if let Some(popup_ids) = surface.popups.get(anchor) {
        for &id in popup_ids {
            if let Some(pane) = find_node_id(root, id) {
                if let Some((action, event)) = find_cancel_tap(pane) {
                    return Some((action.to_owned(), event));
                }
            }
        }
    }
    let trigger = super::tabs_focus::find_control(root, anchor)?;
    let (action, event) = trigger.tap_action()?;
    Some((action.to_owned(), event))
}

fn find_cancel_tap(node: &DesktopNode) -> Option<(&str, crate::EventInput)> {
    if node.is_hidden() {
        return None;
    }
    if node.kind() == NodeKind::CANCEL_BUTTON {
        return node.tap_action();
    }
    node.children().iter().find_map(find_cancel_tap)
}

pub(super) struct Placement {
    element: AnyElement,
    edge: Option<Anchor>,
    bounded: bool,
    offset: gpui::Point<Pixels>,
    menu: Option<MenuAnchor>,
    trigger_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
}

enum MenuAnchor {
    Trigger,
    Branch,
    Context(gpui::Point<Pixels>),
}

impl Placement {
    pub(super) fn new(
        node: &DesktopNode,
        element: AnyElement,
        origin: Option<&super::menu_input::Origin>,
        trigger_bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    ) -> Self {
        let edge = edge(node);
        let gap = node.classes().split_whitespace().find_map(|class| {
            class
                .strip_prefix("popup-gap-")
                .and_then(super::style::parse_points)
        });
        let offset = if has_class(node, "popup-dropdown") {
            point(px(0.), gap.unwrap_or(px(6.)))
        } else {
            let gap = gap.unwrap_or(px(4.));
            match edge {
                Some(Anchor::BottomLeft | Anchor::BottomCenter | Anchor::BottomRight) => {
                    point(px(0.), -gap)
                }
                Some(Anchor::LeftCenter) => point(gap, px(0.)),
                Some(Anchor::RightCenter) => point(-gap, px(0.)),
                _ => point(px(0.), gap),
            }
        };
        Self {
            element,
            edge,
            bounded: has_class(node, "popup-bounded"),
            offset,
            menu: if has_class(node, "menu-branch") || has_class(node, "app-menu-subpopup") {
                Some(MenuAnchor::Branch)
            } else if has_class(node, "menu-root") || has_class(node, "app-menu-popup") {
                Some(
                    origin
                        .and_then(|origin| origin.position(node))
                        .map_or(MenuAnchor::Trigger, MenuAnchor::Context),
                )
            } else {
                None
            },
            trigger_bounds,
        }
    }
}

/// Apply the shared popover surface, radius, and hairline ring shadow.
pub(super) fn popover_style<E: Styled>(surface: E, dark: bool) -> E {
    let (bg, fg) = if dark {
        (gpui::rgb(0x000A_0A0A), gpui::rgb(0x00FA_FAFA))
    } else {
        (gpui::rgb(0x00FF_FFFF), gpui::rgb(0x000A_0A0A))
    };
    surface
        .bg(bg)
        .text_color(fg)
        .rounded(px(6.))
        .border_0()
        .shadow(popover_shadow(dark, 1.))
}

/// Build the hairline ring and halved Gaussian shadow for a popup surface.
pub(super) fn popover_shadow(dark: bool, strength: f32) -> Vec<gpui::BoxShadow> {
    let strength = strength.clamp(0., 1.);
    let ring = gpui::hsla(0., 0., if dark { 1. } else { 0. }, 0.1 * strength);
    let ink = gpui::hsla(0., 0., 0., 0.1 * strength);
    vec![
        gpui::BoxShadow::new(px(0.), px(0.), ring)
            .blur_radius(px(0.))
            .spread_radius(px(1.)),
        gpui::BoxShadow::new(px(0.), px(4.), ink)
            .blur_radius(px(3.))
            .spread_radius(px(-1.)),
        gpui::BoxShadow::new(px(0.), px(2.), ink)
            .blur_radius(px(2.))
            .spread_radius(px(-2.)),
    ]
}

/// Slide the menu into place. The shadow appears after the surface.
///
/// Key the entrance on the anchor and popup name inside `MotionRuntime` so
/// server-driven subtree replacements keep the open popup at full opacity
/// instead of restarting the slide-in animation.
pub(super) fn dropdown(
    surface: gpui::Stateful<gpui::Div>,
    node: &DesktopNode,
    anchor: &str,
    motion: &super::motion::MotionRuntime,
    dark: bool,
) -> AnyElement {
    let enter_key = format!(
        "popup-dropdown:{anchor}:{}",
        node.name()
            .map_or_else(|| node.id().to_string(), str::to_owned)
    );
    let progress = motion.enter_progress(
        enter_key,
        Duration::from_millis(150),
        super::motion::Easing::EaseOutCubic,
    );
    popover_style(surface, dark)
        .relative()
        .top(px(-8. * (1. - progress)))
        .opacity(progress)
        .shadow(popover_shadow(dark, progress.powi(3)))
        .into_any_element()
}

fn edge(node: &DesktopNode) -> Option<Anchor> {
    node.classes()
        .split_ascii_whitespace()
        .find_map(|class| match class {
            "popup-top-left" => Some(Anchor::TopLeft),
            "popup-top-center" => Some(Anchor::TopCenter),
            "popup-top-right" => Some(Anchor::TopRight),
            "popup-bottom-left" => Some(Anchor::BottomLeft),
            "popup-bottom-center" => Some(Anchor::BottomCenter),
            "popup-bottom-right" => Some(Anchor::BottomRight),
            "popup-left-center" => Some(Anchor::LeftCenter),
            "popup-right-center" => Some(Anchor::RightCenter),
            _ => None,
        })
}

pub(super) fn arrow<E: Styled>(view: E, node: &DesktopNode) -> E {
    let tip = view.absolute().size(px(16.));
    let outside = px(-17.);
    match edge(node) {
        Some(Anchor::TopLeft) => tip.top(outside).left_0(),
        Some(Anchor::TopCenter) => tip.top(outside).left(gpui::relative(0.5)).ml(px(-8.)),
        Some(Anchor::TopRight) => tip.top(outside).right_0(),
        Some(Anchor::BottomLeft) => tip.bottom(outside).left_0(),
        Some(Anchor::BottomCenter) => tip.bottom(outside).left(gpui::relative(0.5)).ml(px(-8.)),
        Some(Anchor::BottomRight) => tip.bottom(outside).right_0(),
        Some(Anchor::LeftCenter) => tip.left(outside).top(gpui::relative(0.5)).mt(px(-8.)),
        Some(Anchor::RightCenter) => tip.right(outside).top(gpui::relative(0.5)).mt(px(-8.)),
        None => tip,
    }
}

pub(super) fn loading(surface: &Surface) -> Option<(String, Arc<()>)> {
    surface.popups.values().flatten().find_map(|id| {
        let node = find_node_id(surface.view.root(), *id)?;
        if !has_class(node, "popup-loading") {
            return None;
        }
        let name = node.name()?;
        Some((name.to_owned(), surface.view.region_instance(name)?))
    })
}

// A replacement can reuse a name. Dispatch only for the original mounted pane.
pub(super) fn schedule_load(
    surface: &Surface,
    previous: Option<(String, Arc<()>)>,
    window: &Window,
    cx: &gpui::Context<Surface>,
) {
    let Some((name, instance)) = loading(surface) else {
        return;
    };
    if previous.is_some_and(|(_, old)| Arc::ptr_eq(&old, &instance)) {
        return;
    }
    let Some(pane) = super::tabs_focus::find_control(surface.view.root(), &name) else {
        return;
    };
    let Some(delay) = pane
        .classes()
        .split_ascii_whitespace()
        .find_map(|class| class.strip_prefix("popup-delay-ms-")?.parse::<u64>().ok())
    else {
        return;
    };
    let timer = cx.background_executor().timer(Duration::from_millis(delay));
    cx.spawn_in(window, async move |surface, cx| {
        timer.await;
        let _closed_surface = surface.update_in(cx, |surface, window, cx| {
            if !surface.is_mounted()
                || !surface
                    .view
                    .region_instance(&name)
                    .is_some_and(|current| Arc::ptr_eq(&instance, &current))
            {
                return;
            }
            let Some((action, mut event)) =
                super::tabs_focus::find_control(surface.view.root(), &name)
                    .and_then(|pane| pane.children().iter().find_map(load_action))
            else {
                return;
            };
            event.value = format!("loaded:{}", event.value);
            surface.activate(action.to_owned(), event, window, cx);
        });
    })
    .detach();
}

fn load_action(node: &DesktopNode) -> Option<(&str, crate::EventInput)> {
    if has_class(node, "popup-load-trigger") {
        return node.tap_action();
    }
    node.children().iter().find_map(load_action)
}

pub(super) struct PopupTrigger {
    trigger: AnyElement,
    popups: Vec<Placement>,
    direction: DesktopDirection,
}

pub(super) fn attach(
    trigger: AnyElement,
    popups: Vec<Placement>,
    direction: DesktopDirection,
) -> AnyElement {
    if popups.is_empty() {
        return trigger;
    }
    PopupTrigger {
        trigger,
        popups,
        direction,
    }
    .into_any_element()
}

impl Element for PopupTrigger {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.trigger.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.trigger.prepaint(window, cx);
        let (popup_edge, trigger_edge) = match self.direction {
            DesktopDirection::LeftToRight => (Anchor::TopLeft, Anchor::BottomLeft),
            DesktopDirection::RightToLeft => (Anchor::TopRight, Anchor::BottomRight),
        };
        for mut popup in self.popups.drain(..) {
            popup.trigger_bounds.set(Some(bounds));
            let popup_edge = popup.edge.unwrap_or(popup_edge);
            let trigger_edge = match popup.edge {
                None => trigger_edge,
                Some(edge @ (Anchor::LeftCenter | Anchor::RightCenter)) => edge.opposite(),
                Some(edge) => edge.other_side_along(gpui::Axis::Vertical),
            };
            if popup.bounded {
                let pane = window.content_mask().bounds;
                let size = popup
                    .element
                    .layout_as_root(AvailableSpace::min_size(), window, cx);
                let mut origin =
                    Bounds::from_anchor_and_size(popup_edge, bounds.corner(trigger_edge), size)
                        .origin
                        + popup.offset;
                origin.x = origin.x.min(pane.right() - size.width).max(pane.left());
                origin.y = origin.y.min(pane.bottom() - size.height).max(pane.top());
                window.defer_draw(popup.element, origin, 1, None);
                continue;
            }
            let attachment = match popup.menu {
                Some(MenuAnchor::Context(position)) => {
                    anchored().anchor(popup_edge).position(position)
                }
                Some(MenuAnchor::Branch) => {
                    let (pane, row) = match self.direction {
                        DesktopDirection::LeftToRight => (Anchor::TopLeft, Anchor::TopRight),
                        DesktopDirection::RightToLeft => (Anchor::TopRight, Anchor::TopLeft),
                    };
                    anchored().anchor(pane).attach(bounds, row)
                }
                Some(MenuAnchor::Trigger) => anchored()
                    .anchor(popup_edge)
                    .attach(bounds, trigger_edge)
                    .offset(point(px(0.), px(3.))),
                None => anchored()
                    .anchor(popup_edge)
                    .attach(bounds, trigger_edge)
                    .offset(popup.offset),
            };
            let mut element = attachment
                .snap_to_window_with_margin(Edges::all(px(8.)))
                .child(popup.element)
                .into_any_element();
            element.layout_as_root(AvailableSpace::min_size(), window, cx);
            window.defer_draw(element, point(px(0.), px(0.)), 1, None);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.trigger.paint(window, cx);
    }
}
