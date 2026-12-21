//! Keep a continuous gesture on its original axis and consume one wheel burst per position.

use std::time::Instant;

use gpui::{
    canvas, px, App, Context, DispatchPhase, Div, InteractiveElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Point, ScrollDelta, ScrollEvent,
    ScrollSource, Stateful, Styled, TouchPhase, Window,
};

use super::{coordinate, DesktopDirection, DesktopNode, Surface, Track};
use crate::desktop::DesktopCarouselKey;

#[derive(Default)]
pub(super) struct Input {
    pub(super) released: bool,
    drag: Option<Drag>,
    scroll: Option<Scroll>,
    burst: Option<(Instant, bool)>,
}

struct Drag {
    origin: Point<Pixels>,
    position: f32,
    locked: Option<bool>,
}

struct Scroll {
    source: ScrollSource,
    delta: Point<Pixels>,
    owned: Option<bool>,
}

impl Input {
    pub(super) fn tracking(&self) -> bool {
        self.drag.is_some() || self.scroll.as_ref().is_some_and(|s| s.owned == Some(true))
    }
}

impl Track {
    fn primary(&self, delta: Point<Pixels>, rtl: bool) -> (Pixels, Pixels) {
        if self.vertical {
            (delta.y, delta.x)
        } else if rtl {
            (-delta.x, delta.y)
        } else {
            (delta.x, delta.y)
        }
    }

    fn step(&self, forward: bool, rtl: bool) -> Option<DesktopCarouselKey> {
        if !self.looping
            && (if forward {
                self.target >= self.count.saturating_sub(self.visible)
            } else {
                self.target == 0
            })
        {
            return None;
        }
        Some(match (self.vertical, forward, rtl) {
            (true, true, _) => DesktopCarouselKey::Down,
            (true, false, _) => DesktopCarouselKey::Up,
            (false, true, false) | (false, false, true) => DesktopCarouselKey::Right,
            _ => DesktopCarouselKey::Left,
        })
    }

    fn move_by(&mut self, start: f32, delta: Pixels) {
        let pitch = (self.span.get() + px(self.gap)) / coordinate(self.visible);
        if pitch <= px(0.) {
            return;
        }
        let position = start - delta / pitch;
        self.spring.position = if self.looping {
            position
        } else {
            position.clamp(0., coordinate(self.count.saturating_sub(self.visible)))
        };
        self.spring.velocity = 0.;
    }

    fn release(&self, rtl: bool) -> Option<DesktopCarouselKey> {
        let delta = self.spring.position - coordinate(self.target);
        let wrap = self.looping
            && ((self.target == 0 && delta < 0.)
                || (self.target >= self.count.saturating_sub(self.visible) && delta > 0.));
        let threshold = if wrap { 0.25 } else { 0.5 };
        if delta.abs() < threshold {
            return None;
        }
        self.step(delta > 0., rtl)
    }

    fn drag(&mut self, position: Point<Pixels>, rtl: bool) -> bool {
        let Some(drag) = self.input.drag.as_ref() else {
            return false;
        };
        let start = drag.position;
        let (primary, cross) = self.primary(position - drag.origin, rtl);
        if drag.locked.is_none()
            && primary.abs().max(cross.abs()) <= px(f32::from(self.settings.drag_lock))
        {
            return false;
        }
        let drag = self
            .input
            .drag
            .as_mut()
            .expect("A pointer press starts the drag");
        if !*drag.locked.get_or_insert(primary.abs() >= cross.abs()) {
            return false;
        }
        self.move_by(start, primary);
        true
    }

    fn scroll(
        &mut self,
        event: &ScrollEvent,
        rtl: bool,
        cx: &App,
    ) -> (bool, Option<DesktopCarouselKey>) {
        if event.modifiers.modified() || event.touch_phase == TouchPhase::Cancelled {
            let consumed = self
                .input
                .scroll
                .take()
                .is_some_and(|s| s.owned == Some(true));
            self.input.released = consumed;
            return (consumed, None);
        }
        let delta = match event.delta {
            ScrollDelta::Lines(lines) => {
                let (primary, cross) = self.primary(lines.map(px), rtl);
                if primary == px(0.)
                    || (primary.abs() <= cross.abs()
                        && !(self.vertical && primary.abs() == cross.abs()))
                {
                    return (false, None);
                }
                let now = cx.background_executor().now();
                if let Some((last, consumed)) = self.input.burst {
                    if now.saturating_duration_since(last) < self.settings.quiet {
                        self.input.burst = Some((now, consumed));
                        return (consumed, None);
                    }
                }
                let key = self.step(primary < px(0.), rtl);
                self.input.burst = Some((now, key.is_some()));
                return (key.is_some(), key);
            }
            ScrollDelta::Pixels(delta) => delta,
        };
        if event.touch_phase == TouchPhase::Started {
            self.input.scroll = Some(Scroll {
                source: event.source,
                delta: Point::default(),
                owned: None,
            });
        }
        let Some(mut scroll) = self
            .input
            .scroll
            .take()
            .filter(|s| s.source == event.source)
        else {
            return (false, None);
        };
        scroll.delta += delta;
        let (primary, cross) = self.primary(scroll.delta, rtl);
        if scroll.owned.is_none() && (primary != px(0.) || cross != px(0.)) {
            let winner =
                primary.abs() > cross.abs() || (self.vertical && primary.abs() == cross.abs());
            scroll.owned = Some(winner && self.step(primary < px(0.), rtl).is_some());
        }
        let consumed = scroll.owned == Some(true);
        if consumed {
            self.move_by(coordinate(self.target), primary);
        }
        if event.touch_phase == TouchPhase::Ended {
            self.input.released = consumed;
            return (consumed, self.release(rtl).filter(|_| consumed));
        }
        self.input.scroll = Some(scroll);
        (consumed, None)
    }
}

fn invoke(
    surface: &mut Surface,
    id: u32,
    key: Option<DesktopCarouselKey>,
    window: &mut Window,
    cx: &mut Context<Surface>,
) {
    if let Some((action, event)) = key.and_then(|key| surface.view.carousel_key_action(id, key)) {
        surface.activate(action.to_owned(), event, window, cx);
    }
    cx.notify();
}

pub(super) fn attach(
    view: Stateful<Div>,
    node: &DesktopNode,
    track: &Track,
    direction: DesktopDirection,
    cx: &Context<Surface>,
) -> Stateful<Div> {
    let id = node.id();
    let name = node.name().expect("Track has a name").to_owned();
    let press = name.clone();
    let scroll = name.clone();
    let rtl = direction == DesktopDirection::RightToLeft;
    let weak = cx.entity().downgrade();
    let vertical = track.vertical;
    let span = track.span.clone();
    let overlay = canvas(
        move |bounds, _, _| {
            span.set(if vertical {
                bounds.size.height
            } else {
                bounds.size.width
            });
        },
        move |_, (), window, _| {
            let movement = weak.clone();
            let moved = name.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                if phase != DispatchPhase::Capture
                    || event.pressed_button != Some(MouseButton::Left)
                {
                    return;
                }
                if let Some(surface) = movement.upgrade() {
                    surface.update(cx, |surface, cx| {
                        if surface
                            .carousel_tracks
                            .tracks
                            .get_mut(&moved)
                            .is_some_and(|track| track.drag(event.position, rtl))
                        {
                            cx.stop_propagation();
                            cx.notify();
                        }
                    });
                }
            });
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                    return;
                }
                if let Some(surface) = weak.upgrade() {
                    surface.update(cx, |surface, cx| {
                        let Some(track) = surface.carousel_tracks.tracks.get_mut(&name) else {
                            return;
                        };
                        let Some(drag) = track.input.drag.take() else {
                            return;
                        };
                        if drag.locked.is_some() {
                            cx.stop_propagation();
                        }
                        track.input.released = drag.locked == Some(true);
                        let key = track.release(rtl).filter(|_| drag.locked == Some(true));
                        invoke(surface, id, key, window, cx);
                    });
                }
            });
        },
    )
    .absolute()
    .size_full();
    view.child(overlay)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |surface, event: &MouseDownEvent, window, cx| {
                if let Some(track) = surface.carousel_tracks.tracks.get_mut(&press) {
                    track.input.drag = Some(Drag {
                        origin: event.position,
                        position: track.spring.position,
                        locked: None,
                    });
                    surface.focus_node(id, window, cx);
                }
            }),
        )
        .on_scroll(
            cx.listener(move |surface, event: &ScrollEvent, window, cx| {
                if let Some(track) = surface.carousel_tracks.tracks.get_mut(&scroll) {
                    let (consume, key) = track.scroll(event, rtl, cx);
                    if consume {
                        cx.stop_propagation();
                        invoke(surface, id, key, window, cx);
                    }
                }
            }),
        )
}
