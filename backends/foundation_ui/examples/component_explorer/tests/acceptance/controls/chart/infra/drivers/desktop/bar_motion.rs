//! Read category bands from painted quads and bar ink from the displayed marks.
use super::{example_name, plot_name, Example, Pixels, Point, SimulatedChart};
use crate::chart::protocol::bar_motion::{Band, BarMotion, BarTrace, Frame, Ink, Stop};
use gpui::{point, px, Bounds};
use num_traits::ToPrimitive;
use std::time::Duration;

struct Mark {
    id: String,
    bounds: Bounds<Pixels>,
}
#[derive(serde::Deserialize)]
struct Ramp {
    gradient_angle_or_pattern_height: f32,
    colors: [gpui::LinearColorStop; 2],
}
fn decode(c: u32) -> Stop {
    Stop {
        rgb: c >> 8,
        alpha: f32::from(c.to_be_bytes()[3]) / 255.,
    }
}
struct Strip {
    plot: String,
    marks: Vec<Mark>,
    rows: bool,
    bounds: Bounds<Pixels>,
}
fn channels(c: gpui::Hsla) -> u32 {
    let c = c.to_rgb();
    u32::from_be_bytes(
        [c.r, c.g, c.b, c.a].map(|v| (v * 255.).round().to_u8().expect("Read a channel")),
    )
}
impl Strip {
    fn axes(&self, p: Point<Pixels>) -> (f32, f32) {
        if self.rows {
            (p.y.into(), p.x.into())
        } else {
            (p.x.into(), p.y.into())
        }
    }
    fn target(&self, index: usize, shift: f32) -> Point<Pixels> {
        let mark = self.marks[index].bounds;
        if self.rows {
            let x = if mark.center().x < self.bounds.center().x {
                self.bounds.right() - px(3.)
            } else {
                self.bounds.left() + px(3.)
            };
            point(x, mark.center().y + px(shift))
        } else {
            let y = if mark.center().y < self.bounds.center().y {
                self.bounds.bottom() - self.bounds.size.height * 0.2
            } else {
                self.bounds.top() + self.bounds.size.height * 0.2
            };
            point(mark.center().x + px(shift), y)
        }
    }
}
impl SimulatedChart {
    fn bar_strip(&mut self, chart: Example) -> Result<Strip, String> {
        let plot = plot_name(chart);
        let bounds = self.host.named_bounds(&plot).ok_or("Missing plot")?;
        let ids = if chart == Example::StackedBar {
            (1..=8)
                .map(|i| format!("chart-stacked-desktop-Apr-{i}"))
                .collect::<Vec<_>>()
        } else {
            self.host
                .displayed_descendants(&format!("chart-{}", example_name(chart)))
                .into_iter()
                .map(|(id, _)| id)
                .collect()
        };
        let mut marks = Vec::new();
        for id in ids {
            let Some(points) = self.host.plot_mark_points(&plot, &id) else {
                continue;
            };
            let start = *points.first().ok_or("Missing bar corner")?;
            let (mut a, mut b) = (start, start);
            for p in points {
                a.x = a.x.min(p.x);
                a.y = a.y.min(p.y);
                b.x = b.x.max(p.x);
                b.y = b.y.max(p.y);
            }
            marks.push(Mark {
                id,
                bounds: Bounds::from_corners(a, b),
            });
        }
        if marks.len() < 2 {
            return Err(format!("Cannot locate two bars on {chart:?}"));
        }
        let rows = matches!(
            chart,
            Example::BarFromLeft
                | Example::BarFromRight
                | Example::GradientBarFromLeft
                | Example::GradientBarFromRight
        );
        Ok(Strip {
            plot,
            marks,
            rows,
            bounds,
        })
    }

    fn category_bands(s: &Strip, quads: &[gpui::Quad], scale: f32) -> Vec<Band> {
        quads
            .iter()
            .filter_map(|q| {
                let c = q.background.as_solid()?;
                if c.a <= 0. || c.a >= 1. || q.content_mask.bounds.is_empty() {
                    return None;
                }
                let b = q.bounds;
                let center = point(px(b.center().x.0 / scale), px(b.center().y.0 / scale));
                if !s.bounds.contains(&center) {
                    return None;
                }
                let (width, length) = s.axes(point(
                    px(b.size.width.0 / scale),
                    px(b.size.height.0 / scale),
                ));
                let (at, across) = s.axes(center - s.bounds.origin);
                let (_, extent) = s.axes(point(s.bounds.size.width, s.bounds.size.height));
                let mark_paint = s.marks.iter().any(|m| {
                    let (mark_width, mark_length) =
                        s.axes(point(m.bounds.size.width, m.bounds.size.height));
                    let offset = m.bounds.center() - center;
                    offset.x.abs() <= px(1.)
                        && offset.y.abs() <= px(1.)
                        && (mark_width - width).abs() <= 1.
                        && (mark_length - length).abs() <= 1.
                });
                if mark_paint || width <= 2. || length < extent / 2. {
                    return None;
                }
                Some(Band {
                    width,
                    length,
                    across,
                    center: at,
                    rgb: channels(c) >> 8,
                    alpha: c.a,
                })
            })
            .collect()
    }
    fn bar_frame(&mut self, s: &Strip, ms: u64) -> Frame {
        if ms != 0 {
            self.host.advance_animation(Duration::from_millis(ms));
        }
        let quads = self.host.painted_quads();
        let scale = self.host.scale_factor();
        let inks = s
            .marks
            .iter()
            .map(|m| {
                let center = m.bounds.center().scale(scale);
                let gradient = quads.iter().find(|q| {
                    q.content_mask.bounds.contains(&center)
                        && q.bounds.contains(&center)
                        && q.background.as_solid().is_none()
                });
                if let Some(q) = gradient {
                    let g: Ramp = serde_json::from_value(
                        serde_json::to_value(q.background).expect("Read bar paint"),
                    )
                    .expect("Read linear stops");
                    Ink {
                        stops: g.colors.map(|c| decode(channels(c.color))).into(),
                        angle: Some(g.gradient_angle_or_pattern_height),
                    }
                } else {
                    Ink {
                        stops: self
                            .host
                            .plot_mark_color(&s.plot, &m.id)
                            .into_iter()
                            .map(decode)
                            .collect(),
                        angle: None,
                    }
                }
            })
            .collect();
        Frame {
            inks,
            bands: Self::category_bands(s, &quads, scale),
            tooltip: self.host.painted_plot_tooltip(&s.plot),
        }
    }
}

impl BarMotion for SimulatedChart {
    fn follow_bars(&mut self, chart: Example) -> Result<BarTrace, String> {
        self.host.set_reduce_motion(true);
        if !self.reveal_plot(chart)? {
            return Err(format!("Cannot reveal {chart:?}"));
        }
        let s = self.bar_strip(chart)?;
        let away = point(s.bounds.center().x, s.bounds.top() - px(2.));
        self.host.pointer_hover(away);
        let centers = s
            .marks
            .iter()
            .map(|m| s.axes(m.bounds.center() - s.bounds.origin).0)
            .collect::<Vec<_>>();
        let pitch = centers[1] - centers[0];
        let destination = if chart == Example::NegativeBar { 5 } else { 1 };
        let shift = if chart == Example::StackedBar {
            0.
        } else {
            pitch * 0.39
        };
        let a = s.target(0, shift);
        let b = s.target(destination, -shift);
        let rest = self.bar_frame(&s, 0);
        self.host.set_reduce_motion(false);
        self.host.advance_animation(Duration::from_secs(1));
        self.host.pointer_hover(a);
        let entering = self.bar_frame(&s, 60);
        let first = self.bar_frame(&s, 240);
        self.host.pointer_hover(b);
        let moving = self.bar_frame(&s, 30);
        self.host.pointer_hover(a);
        let reversal = self.bar_frame(&s, 0);
        let returning = self.bar_frame(&s, 30);
        let returned = self.bar_frame(&s, 270);
        self.host.pointer_hover(b);
        let second = self.bar_frame(&s, 300);
        self.host.pointer_hover(away);
        let leaving = self.bar_frame(&s, 60);
        let outside = self.bar_frame(&s, 240);
        self.host.set_reduce_motion(true);
        self.host.pointer_hover(a);
        let instant = self.bar_frame(&s, 0);
        self.host.pointer_hover(b);
        let jumped = self.bar_frame(&s, 0);
        self.host.pointer_hover(away);
        let cleared = self.bar_frame(&s, 0);
        let (_, length) = s.axes(point(s.bounds.size.width, s.bounds.size.height));
        Ok(BarTrace {
            chart,
            dark: self.host.is_dark(),
            pitch,
            length,
            across: length / 2.,
            centers,
            destination,
            stack_width: s.marks[0].bounds.size.width.into(),
            rest,
            entering,
            first,
            moving,
            reversal,
            returning,
            returned,
            second,
            leaving,
            outside,
            instant,
            jumped,
            cleared,
        })
    }
}
