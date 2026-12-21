//! Keep one marker per series while a point guide moves between readings.
use gpui::{point, px, rgba, size, App, Bounds, Pixels, Point, Window};
use std::{cell::RefCell, rc::Rc, time::Instant};

use super::project;

type Reading = ([f32; 2], u32);

#[derive(Default, Clone)]
pub(super) struct Highlight {
    state: Rc<RefCell<Option<Frame>>>,
    radial: bool,
}

struct Frame {
    visible: bool,
    changed: Instant,
    initial: f32,
    moved: Instant,
    origin: Vec<[f32; 2]>,
    target: Vec<Reading>,
}

impl Frame {
    fn new(readings: &[Reading], now: Instant) -> Self {
        Self {
            visible: true,
            changed: now,
            initial: 0.,
            moved: now,
            origin: readings.iter().map(|d| d.0).collect(),
            target: readings.to_vec(),
        }
    }

    fn opacity(&self, now: Instant) -> f32 {
        let elapsed = now.saturating_duration_since(self.changed).as_secs_f32();
        let fraction = (elapsed / 0.120).min(1.);
        if self.visible {
            self.initial + (1. - self.initial) * ease(fraction, 0.16, 0.3, 1.)
        } else {
            self.initial * (1. - ease(fraction, 0.4, 1., 0.))
        }
    }

    // Closed form for a critically damped spring with a 120 ms response.
    // Keep the coordinates relative to the plot when the page scrolls.
    fn position(&self, index: usize, now: Instant) -> [f32; 2] {
        let elapsed = now.saturating_duration_since(self.moved).as_secs_f32();
        let t = std::f32::consts::TAU * elapsed / 0.120;
        let remaining = (1. + t) * (-t).exp();
        let target = self.target[index].0;
        std::array::from_fn(|i| target[i] + (self.origin[index][i] - target[i]) * remaining)
    }

    fn update(&mut self, live: &[Reading], now: Instant) {
        if self.visible == live.is_empty() {
            self.initial = self.opacity(now);
            self.changed = now;
            self.visible = !live.is_empty();
        }
        if !live.is_empty() && self.target != live {
            self.origin = (0..live.len()).map(|i| self.position(i, now)).collect();
            self.target.clear();
            self.target.extend_from_slice(live);
            self.moved = now;
        }
    }
}

// Invert the time coordinate of the entry and exit cubic curves.
fn ease(time: f32, x1: f32, x2: f32, y1: f32) -> f32 {
    if time <= 0. || time >= 1. {
        return time;
    }
    let cubic = |t: f32, a: f32, b: f32| {
        let u = 1. - t;
        3. * u * t * (a * u + b * t) + t * t * t
    };
    let (mut lo, mut hi) = (0_f32, 1_f32);
    for _ in 0..16 {
        let t = lo.midpoint(hi);
        if cubic(t, x1, x2) < time {
            lo = t;
        } else {
            hi = t;
        }
    }
    cubic(lo.midpoint(hi), y1, 1.)
}

impl Highlight {
    pub(super) fn with_radial(mut self, radial: bool) -> Self {
        self.radial = radial;
        self
    }
    pub(super) fn paint(
        &self,
        live: &[Reading],
        bounds: Bounds<Pixels>,
        dark: bool,
        window: &mut Window,
        cx: &App,
    ) {
        let now = cx.background_executor().now();
        let mut state = self.state.borrow_mut();
        if !live.is_empty()
            && state.as_ref().is_none_or(|s| {
                s.target.len() != live.len() || (!s.visible && s.opacity(now) <= 0.)
            })
        {
            *state = Some(Frame::new(live, now));
        }
        let Some(frame) = state.as_mut() else { return };
        frame.update(live, now);
        let reduced = cx.reduce_motion();
        let opacity = if reduced {
            if frame.visible {
                frame.initial = 1.;
                1.
            } else {
                0.
            }
        } else {
            frame.opacity(now)
        };
        if !frame.visible && opacity <= 0. {
            *state = None;
            return;
        }
        let mut moving = !frame.visible || opacity < 1.;
        for (index, &(target, ink)) in frame.target.iter().enumerate() {
            let end = project(bounds, target);
            let at = project(bounds, frame.position(index, now));
            let center = if reduced || (at.x - end.x).abs().max((at.y - end.y).abs()) <= px(0.1) {
                frame.origin[index] = target;
                end
            } else {
                moving = true;
                at
            };
            if opacity <= 0. {
                continue;
            }
            if index == 0 && !self.radial {
                // Kit mixes 80% of the border with 20% of the foreground.
                let color = rgba(if dark { 0x5050_50FF } else { 0xB9B9_B9FF });
                super::plot::rule(
                    window,
                    bounds,
                    (center.x - bounds.left()).min((bounds.size.width - px(1.)).max(px(0.))),
                    true,
                    true,
                    color.opacity(opacity),
                );
            }
            marker(window, center, ink, dark, opacity);
        }
        if moving {
            window.request_animation_frame();
        }
    }
}

fn marker(window: &mut Window, center: Point<Pixels>, ink: u32, dark: bool, opacity: f32) {
    let circle = |radius: Pixels| {
        Bounds::new(
            center - point(radius, radius),
            size(radius * 2., radius * 2.),
        )
    };
    let color = rgba(ink);
    let halo = px(10. * opacity);
    let border = rgba(if dark { 0x0A0A_0AFF } else { 0xFFFF_FFFF });
    window.paint_quad(gpui::fill(circle(halo), color.opacity(0.2 * opacity)).corner_radii(halo));
    window.paint_quad(gpui::quad(
        circle(px(4.)),
        px(4.),
        color.opacity(opacity),
        px(1.),
        border.opacity(opacity),
        gpui::BorderStyle::Solid,
    ));
}
