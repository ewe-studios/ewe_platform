//! Route phased swipes and wheel bursts to a carousel navigation button.

use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

use foundation_ui::shared::carousel::{CAROUSEL_HORIZONTAL_CLASS, CAROUSEL_VERTICAL_CLASS};
use gpui::{
    canvas, px, Context, Div, InteractiveElement, ParentElement, Pixels, Point, ScrollDelta,
    ScrollEvent, ScrollSource, Stateful, Styled, TouchPhase,
};

use super::{DesktopCarouselKey, DesktopDirection, DesktopNode, Surface};

#[derive(Default)]
pub(super) struct Input {
    swipe: Option<Swipe>,
    burst: Option<(u32, Instant, bool)>,
}

struct Swipe {
    owner: u32,
    source: ScrollSource,
    delta: Point<Pixels>,
}

enum ScrollOutcome {
    Ignore,
    Consume,
    Trigger(DesktopCarouselKey),
}

pub(super) fn attach(
    view: Stateful<Div>,
    node: &DesktopNode,
    direction: DesktopDirection,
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
    let rtl = direction == DesktopDirection::RightToLeft;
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
            let now = cx.background_executor().now();
            let quiet = surface.carousel_tracks.settings.quiet;
            match swipe_key(
                &mut surface.carousel_swipe,
                owner,
                axis,
                rtl,
                span.get(),
                now,
                quiet,
                event,
            ) {
                ScrollOutcome::Ignore => {}
                ScrollOutcome::Consume => cx.stop_propagation(),
                ScrollOutcome::Trigger(key) => {
                    let action = surface.view.carousel_key_action(owner, key);
                    if matches!(event.delta, ScrollDelta::Lines(_)) {
                        surface.carousel_swipe.burst = Some((owner, now, action.is_some()));
                    }
                    if let Some((action, event)) = action {
                        surface.activate(action.to_owned(), event, window, cx);
                        cx.stop_propagation();
                    }
                }
            }
        }),
    );
    view
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Axis {
    Horizontal,
    Vertical,
}

impl Axis {
    fn primary(self, delta: Point<f32>, rtl: bool) -> (f32, f32) {
        match self {
            Self::Vertical => (delta.y, delta.x),
            Self::Horizontal if rtl => (-delta.x, delta.y),
            Self::Horizontal => (delta.x, delta.y),
        }
    }

    fn key(self, forward: bool, rtl: bool) -> DesktopCarouselKey {
        match (self, forward, rtl) {
            (Self::Vertical, true, _) => DesktopCarouselKey::Down,
            (Self::Vertical, false, _) => DesktopCarouselKey::Up,
            (Self::Horizontal, true, false) | (Self::Horizontal, false, true) => {
                DesktopCarouselKey::Right
            }
            (Self::Horizontal, false, false) | (Self::Horizontal, true, true) => {
                DesktopCarouselKey::Left
            }
        }
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Keep scroll recognizer stateless relative to the surface"
)]
fn swipe_key(
    input: &mut Input,
    owner: u32,
    axis: Axis,
    rtl: bool,
    span: Pixels,
    now: Instant,
    quiet: Duration,
    event: &ScrollEvent,
) -> ScrollOutcome {
    if event.modifiers.modified() {
        input.swipe = None;
        return ScrollOutcome::Ignore;
    }
    let delta = match event.delta {
        ScrollDelta::Lines(lines) => {
            let (primary, cross) = axis.primary(lines, rtl);
            if primary == 0.
                || (primary.abs() <= cross.abs()
                    && !(axis == Axis::Vertical && primary.abs() == cross.abs()))
            {
                return ScrollOutcome::Ignore;
            }
            if let Some((last_owner, last, consumed)) = input.burst {
                if last_owner == owner && now.saturating_duration_since(last) < quiet {
                    input.burst = Some((owner, now, consumed));
                    return if consumed {
                        ScrollOutcome::Consume
                    } else {
                        ScrollOutcome::Ignore
                    };
                }
            }
            return ScrollOutcome::Trigger(axis.key(primary < 0., rtl));
        }
        ScrollDelta::Pixels(delta) => delta,
    };
    if event.touch_phase == TouchPhase::Started {
        input.swipe = Some(Swipe {
            owner,
            source: event.source,
            delta,
        });
        return ScrollOutcome::Ignore;
    }
    let Some(swipe) = input
        .swipe
        .as_mut()
        .filter(|swipe| swipe.owner == owner && swipe.source == event.source)
    else {
        return ScrollOutcome::Ignore;
    };
    if event.touch_phase == TouchPhase::Cancelled {
        input.swipe = None;
        return ScrollOutcome::Ignore;
    }
    swipe.delta += delta;
    if event.touch_phase != TouchPhase::Ended {
        return ScrollOutcome::Ignore;
    }
    let delta = swipe.delta;
    input.swipe = None;
    let (primary, cross) = axis.primary(delta.map(f32::from), rtl);
    // Move to the adjacent page when the swipe passes the nearest-page midpoint.
    if span <= px(0.) || primary.abs() < f32::from(span) * 0.5 || primary.abs() <= cross.abs() {
        return ScrollOutcome::Ignore;
    }
    ScrollOutcome::Trigger(axis.key(primary < 0., rtl))
}
