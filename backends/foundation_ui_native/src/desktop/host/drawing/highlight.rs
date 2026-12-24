//! Keep one marker per series while a point guide moves between readings.
use gpui::{point, px, rgba, size, App, Bounds, Pixels, Point, Window};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Instant,
};

use super::project;

type Reading = ([f32; 2], u32);

#[derive(Default, Clone)]
pub(super) struct Highlight {
    state: Rc<RefCell<Option<Frame>>>,
    radial: bool,
    sampled: Rc<Cell<Option<Instant>>>,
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
pub(super) fn ease(time: f32, x1: f32, x2: f32, y1: f32) -> f32 {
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
        self.sample(
            live,
            bounds,
            window,
            cx,
            |window, index, center, ink, opacity| {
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
            },
        );
    }

    // Sample the same glide and visibility curves for dots and category bands.
    pub(super) fn sample(
        &self,
        live: &[Reading],
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &App,
        mut paint: impl FnMut(&mut Window, usize, Point<Pixels>, u32, f32),
    ) {
        let now = self
            .sampled
            .take()
            .unwrap_or_else(|| cx.background_executor().now());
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
            paint(window, index, center, ink, opacity);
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

// The tooltip is laid out before the plot paints. Sample the same clock for both.
impl Highlight {
    pub(super) fn panel(
        self,
        panel: gpui::Div,
        live: Vec<Reading>,
        fit: foundation_ui_wire::drawing::DrawingFit,
    ) -> impl gpui::IntoElement {
        use gpui::{AvailableSpace, IntoElement, Styled};
        gpui::canvas(
            move |bounds, window, cx| {
                let now = cx.background_executor().now();
                self.sampled.set(Some(now));
                let plot = super::drawing_bounds(bounds, fit);
                let state = self.state.borrow();
                let active = state.as_ref().filter(|frame| {
                    !cx.reduce_motion()
                        && frame.target.len() == live.len()
                        && (frame.visible || frame.opacity(now) > 0.)
                });
                let mut content = panel.into_any_element();
                let extent = content.layout_as_root(
                    size(AvailableSpace::MaxContent, AvailableSpace::MaxContent),
                    window,
                    cx,
                );
                let markers = live.iter().enumerate().map(|(i, &(target, _))| {
                    let at = active.map_or(target, |frame| frame.position(i, now));
                    let halo = |location| {
                        Bounds::new(project(plot, location), size(px(0.), px(0.))).dilate(px(10.))
                    };
                    (halo(at), halo(target))
                });
                let Some((current, destination)) =
                    markers.reduce(|(a, b), (c, d)| (a.union(&c), b.union(&d)))
                else {
                    return;
                };
                let pane = window.content_mask().bounds;
                // A single radar score fits between the upper and lower
                // rows of axis names and badges. Keep the usual side flip
                // so the box stays clear of the moving marker.
                let preferred = if self.radial && extent.height < window.line_height() * 2. {
                    Bounds::new(
                        point(plot.left(), plot.center().y - extent.height / 2.),
                        size(plot.size.width, extent.height),
                    )
                } else {
                    plot
                };
                let origin = panel_origin(current, destination, extent, preferred, pane);
                window.defer_draw(content, origin, 1, None);
            },
            |_, (), _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

// Prefer the final position throughout a glide. Change sides only if the
// measured panel would cover a marker in the current frame.
fn panel_origin(
    current: Bounds<Pixels>,
    destination: Bounds<Pixels>,
    extent: gpui::Size<Pixels>,
    plot: Bounds<Pixels>,
    pane: Bounds<Pixels>,
) -> Point<Pixels> {
    let positions = |area: Bounds<Pixels>, avoid: Bounds<Pixels>| {
        let center = avoid.center();
        let x = (center.x - extent.width / 2.)
            .min(area.right() - extent.width)
            .max(area.left());
        let y = (center.y - extent.height / 2.)
            .min(area.bottom() - extent.height)
            .max(area.top());
        let gap = px(8.);
        let mut options = [
            point(avoid.right() + gap, y),
            point(avoid.left() - gap - extent.width, y),
            point(x, avoid.bottom() + gap),
            point(x, avoid.top() - gap - extent.height),
        ];
        if center.x > area.center().x {
            options.swap(0, 1);
        }
        if center.y > area.center().y {
            options.swap(2, 3);
        }
        options
    };
    for area in [plot.intersect(&pane), pane] {
        for avoid in [destination, current] {
            for origin in positions(area, avoid) {
                let panel = Bounds::new(origin, extent);
                if panel.left() >= area.left()
                    && panel.top() >= area.top()
                    && panel.right() <= area.right()
                    && panel.bottom() <= area.bottom()
                    && !panel.intersects(&current.dilate(px(1.)))
                {
                    return origin;
                }
            }
        }
    }
    positions(pane, current)[0]
}
