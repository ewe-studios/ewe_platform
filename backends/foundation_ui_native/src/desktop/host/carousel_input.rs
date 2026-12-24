//! Route a phased swipe to a carousel navigation button.

use std::{cell::Cell, rc::Rc};

use foundation_ui::shared::carousel::{CAROUSEL_HORIZONTAL_CLASS, CAROUSEL_VERTICAL_CLASS};
use gpui::{
    canvas, px, Context, Div, InteractiveElement, ParentElement, Pixels, Point, ScrollDelta,
    ScrollEvent, ScrollSource, Stateful, Styled, TouchPhase,
};

use super::{DesktopCarouselKey, DesktopNode, Surface};

pub(super) struct Swipe {
    owner: u32,
    source: ScrollSource,
    delta: Point<Pixels>,
}

pub(super) fn attach(
    view: Stateful<Div>,
    node: &DesktopNode,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    let axis = node
        .classes()
        .split_whitespace()
        .find_map(|class| match class {
            CAROUSEL_HORIZONTAL_CLASS => Some(Axis::Horizontal),
            CAROUSEL_VERTICAL_CLASS => Some(Axis::Vertical),
            _ => None,
        });
    let Some(axis) = axis else {
        return view;
    };
    if super::super::carousel::has_viewport(node) {
        return view;
    }
    let owner = node.id();
    let span = Rc::new(Cell::new(px(0.)));
    let measured = Rc::clone(&span);
    let measure = canvas(
        move |bounds, _, _| {
            measured.set(match axis {
                Axis::Horizontal => bounds.size.width,
                Axis::Vertical => bounds.size.height,
            });
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_full();
    let mut view = view.relative().child(measure);
    view.interactivity().on_scroll(
        cx.listener(move |surface, event: &ScrollEvent, window, cx| {
            let Some(key) = swipe_key(&mut surface.carousel_swipe, owner, axis, span.get(), event)
            else {
                return;
            };
            if let Some((action, event)) = surface.view.carousel_key_action(owner, key) {
                surface.activate(action.to_owned(), event, window, cx);
                cx.stop_propagation();
            }
        }),
    );
    view
}

#[derive(Clone, Copy)]
enum Axis {
    Horizontal,
    Vertical,
}

fn swipe_key(
    active: &mut Option<Swipe>,
    owner: u32,
    axis: Axis,
    span: Pixels,
    event: &ScrollEvent,
) -> Option<DesktopCarouselKey> {
    let ScrollDelta::Pixels(delta) = event.delta else {
        return None;
    };
    if event.touch_phase == TouchPhase::Started && !event.modifiers.modified() {
        *active = Some(Swipe {
            owner,
            source: event.source,
            delta,
        });
        return None;
    }
    let swipe = active
        .as_mut()
        .filter(|swipe| swipe.owner == owner && swipe.source == event.source)?;
    if event.touch_phase == TouchPhase::Cancelled || event.modifiers.modified() {
        *active = None;
        return None;
    }
    swipe.delta += delta;
    if event.touch_phase != TouchPhase::Ended {
        return None;
    }
    let delta = swipe.delta;
    *active = None;
    let (primary, cross) = match axis {
        Axis::Horizontal => (delta.x, delta.y),
        Axis::Vertical => (delta.y, delta.x),
    };
    // Move to the adjacent page when the swipe passes the nearest-page midpoint.
    if span <= px(0.) || primary.abs() < span * 0.5 || primary.abs() <= cross.abs() {
        return None;
    }
    Some(match (axis, primary < px(0.)) {
        (Axis::Horizontal, true) => DesktopCarouselKey::Right,
        (Axis::Horizontal, false) => DesktopCarouselKey::Left,
        (Axis::Vertical, true) => DesktopCarouselKey::Down,
        (Axis::Vertical, false) => DesktopCarouselKey::Up,
    })
}
