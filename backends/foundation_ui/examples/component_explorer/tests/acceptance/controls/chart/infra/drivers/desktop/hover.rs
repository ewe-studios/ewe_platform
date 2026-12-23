//! Measure the moving guides independently from the settled plot samples.
use super::{example_name, plot_name, Example, Pixels, Point, SimulatedChart};
use crate::chart::protocol::hover::{Circle, HoverPanel, HoverTrace, Passage, Snapshot};
use gpui::{point, px};
use num_traits::ToPrimitive;
use std::time::Duration;

use crate::chart::protocol::hover::RadarTip;
type Location = Point<Pixels>;

fn passage(position: Location, from: Location, to: Location) -> Passage {
    let travelled = position - from;
    let remaining = position - to;
    let delta = to - from;
    let (dx, dy) = (f32::from(delta.x), f32::from(delta.y));
    let (x, y) = (f32::from(travelled.x), f32::from(travelled.y));
    let span = dx.hypot(dy);
    Passage {
        from: x.hypot(y),
        to: f32::from(remaining.x).hypot(f32::from(remaining.y)),
        progress: (x * dx + y * dy) / (span * span),
        deviation: (x * dy - y * dx).abs() / span,
    }
}

fn rgb(color: gpui::Hsla) -> u32 {
    let c = color.to_rgb();
    u32::from_be_bytes(
        [0., c.r, c.g, c.b].map(|v| (v * 255.).round().to_u8().expect("Read color channel")),
    )
}

struct Path {
    plot: String,
    bounds: gpui::Bounds<Pixels>,
    start: Vec<Location>,
    end: Vec<Location>,
}

impl SimulatedChart {
    fn capture_markers(&mut self, path: &Path, elapsed: u64) -> Snapshot {
        if elapsed > 0 {
            self.host.advance_animation(Duration::from_millis(elapsed));
        }
        let scale = self.host.scale_factor();
        // The renderer splits one rounded rectangle into masked strips.
        let mut seen = Vec::new();
        let circles = self
            .host
            .painted_quads()
            .into_iter()
            .filter_map(|q| {
                let b = q.bounds;
                let color = q.background.as_solid()?;
                let center = point(px(b.center().x.0 / scale), px(b.center().y.0 / scale));
                if !path.bounds.contains(&center)
                    || q.content_mask.bounds.is_empty()
                    || q.corner_radii.top_left.0 <= 0.
                    || color.a <= 0.
                {
                    return None;
                }
                let shape = (q.bounds, q.background, q.border_widths, q.border_color);
                if seen.contains(&shape) {
                    return None;
                }
                seen.push(shape);
                Some(Circle {
                    size: [b.size.width.0 / scale, b.size.height.0 / scale],
                    radius: q.corner_radii.top_left.0 / scale,
                    pixel: scale.recip(),
                    ink: rgb(color),
                    alpha: color.a,
                    border: q.border_widths.top.0 / scale,
                    stroke: rgb(q.border_color),
                    passage: path
                        .start
                        .iter()
                        .zip(&path.end)
                        .map(|(&a, &z)| passage(center, a, z))
                        .collect(),
                })
            })
            .collect();
        Snapshot {
            circles,
            tooltip: self.host.painted_plot_tooltip(&path.plot),
        }
    }
    fn permanent_dots(&self, chart: Example, key: &str, plot: &str) -> Vec<[f32; 2]> {
        let names: Vec<_> = match chart {
            Example::RadarWithDots => (0..6).map(|i| format!("{key}-alpha-{i}")).collect(),
            Example::LineWithDots => [
                "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
            ]
            .map(|m| format!("{key}-series-{m}"))
            .into(),
            _ => Vec::new(),
        };
        names
            .iter()
            .filter_map(|name| {
                let points = self.host.plot_mark_points(plot, name)?;
                let left = points
                    .iter()
                    .map(|p| f32::from(p.x))
                    .min_by(f32::total_cmp)?;
                let right = points
                    .iter()
                    .map(|p| f32::from(p.x))
                    .max_by(f32::total_cmp)?;
                let low = points
                    .iter()
                    .map(|p| f32::from(p.y))
                    .min_by(f32::total_cmp)?;
                let high = points
                    .iter()
                    .map(|p| f32::from(p.y))
                    .max_by(f32::total_cmp)?;
                Some([right - left, high - low])
            })
            .collect()
    }

    fn marker_positions(&self, plot: &str) -> Result<Vec<Location>, String> {
        self.host
            .plot_mark_points(plot, "$guide")
            .ok_or_else(|| format!("No sample at {plot}"))
    }
    fn score_targets<const N: usize>(
        &self,
        key: &str,
        plot: &str,
        center: Location,
    ) -> Result<[Location; N], String> {
        let target = |i| {
            let spoke = self
                .host
                .plot_mark_points(plot, &format!("{key}-axis-{i}"))?;
            let delta = *spoke.last()? - center;
            Some(center + point(delta.x * 0.35, delta.y * 0.35))
        };
        let mut targets = [center; N];
        for (i, position) in targets.iter_mut().enumerate() {
            *position = target(i).ok_or_else(|| format!("Missing {key} spoke {i}"))?;
        }
        Ok(targets)
    }
}
impl HoverPanel for SimulatedChart {
    fn inspect_radar_scores(&mut self, chart: Example) -> Result<Vec<RadarTip>, String> {
        self.host.set_reduce_motion(true);
        if !self.reveal_plot(chart)? {
            return Err(format!("Cannot reveal {chart:?}"));
        }
        let key = format!("chart-{}", example_name(chart));
        let plot = plot_name(chart);
        let bounds = self.host.named_bounds(&plot).ok_or("Missing radar")?;
        let away = point(bounds.center().x, bounds.top() - px(2.));
        self.host.pointer_hover(away);
        let initial = self.host.painted_quads();
        let dark = self.host.is_dark();
        let ink = if dark { 0x001c_2030 } else { 0x00ff_ffff };
        let scale = self.host.scale_factor();
        let mut tips = Vec::new();
        let targets = if chart == Example::RadarWithDots {
            self.score_targets::<6>(&key, &plot, bounds.center())?
                .to_vec()
        } else {
            self.score_targets::<2>(&key, &plot, bounds.center())?
                .to_vec()
        };
        let panel_width = self
            .host
            .named_bounds("panel-detail-main")
            .ok_or("Missing panel")?
            .size
            .width
            .into();
        for target in targets {
            self.host.pointer_hover(target);
            let mut shapes = Vec::new();
            for q in self.host.painted_quads() {
                let Some(fill) = q.background.as_solid() else {
                    continue;
                };
                if q.content_mask.bounds.is_empty()
                    || q.corner_radii.top_left.0 <= 0.
                    || initial
                        .iter()
                        .any(|old| old.bounds == q.bounds && old.background == q.background)
                {
                    continue;
                }
                let shape = (q.bounds, fill, q.corner_radii.top_left.0);
                if !shapes.contains(&shape) {
                    shapes.push(shape);
                }
            }
            let (panel, _, _) = shapes
                .iter()
                .find(|(_, color, _)| rgb(*color) == ink)
                .ok_or_else(|| format!("No tooltip background on {chart:?}"))?;
            let rings = shapes
                .iter()
                .filter(|(_, fill, _)| fill.a > 0. && fill.a < 1.)
                .map(|(b, _, r)| {
                    let p = b.center();
                    let dx = p.x.0 - p.x.0.clamp(panel.left().0, panel.right().0);
                    let dy = p.y.0 - p.y.0.clamp(panel.top().0, panel.bottom().0);
                    (r / scale, (dx.hypot(dy) - r) / scale)
                })
                .collect();
            let gaps = |part: &str| {
                (0..6)
                    .filter_map(|i| {
                        let item = self.host.named_bounds(&format!("{key}-{part}-{i}"))?;
                        if item.is_empty() {
                            return None;
                        }
                        Some(
                            (panel.left().0 / scale - f32::from(item.right()))
                                .max(f32::from(item.left()) - panel.right().0 / scale)
                                .max(panel.top().0 / scale - f32::from(item.bottom()))
                                .max(f32::from(item.top()) - panel.bottom().0 / scale),
                        )
                    })
                    .collect()
            };
            let label_gaps = gaps("label");
            let badge_gaps = gaps("badge");
            tips.push(RadarTip {
                panel_width,
                label_gaps,
                badge_gaps,
                chart,
                dark,
                label: self.host.painted_plot_tooltip(&plot),
                rings,
            });
        }
        self.host.pointer_hover(away);
        Ok(tips)
    }
    fn cross_midpoint(&mut self) -> Result<[Option<String>; 3], String> {
        let chart = Example::StraightLine;
        if !self.reveal_plot(chart)? {
            return Err("Cannot reveal Conversion Rate".into());
        }
        let plot = plot_name(chart);
        let center = self
            .host
            .named_bounds(&plot)
            .ok_or("Missing Conversion plot")?
            .center();
        Ok([-0.5, 0., 0.5].map(|offset| {
            self.host
                .pointer_hover(point(center.x + px(offset), center.y));
            self.host.painted_plot_tooltip(&plot)
        }))
    }
    fn switch_marker_theme(&mut self) -> Result<(), String> {
        if !self.host.enter_named("catalog-theme") {
            return Err("Cannot switch appearance".into());
        }
        self.host.redraw();
        Ok(())
    }
    fn follow_markers(&mut self, chart: Example) -> Result<HoverTrace, String> {
        self.host.set_reduce_motion(true);
        if !self.reveal_plot(chart)? {
            return Err(format!("Cannot reveal {chart:?}"));
        }
        let key = format!("chart-{}", example_name(chart));
        let plot = plot_name(chart);
        let bounds = self.host.named_bounds(&plot).ok_or("Missing plot")?;
        let [a, b] = match chart {
            Example::Radar
            | Example::TwoWeekRadar
            | Example::RadarWithDots
            | Example::RadarWithLines => self.score_targets(&key, &plot, bounds.center())?,
            _ => [0.25, 0.75]
                .map(|x| point(bounds.left() + bounds.size.width * x, bounds.center().y)),
        };
        let away = point(bounds.center().x, bounds.top() - px(2.));
        self.host.pointer_hover(away);
        let fixed_before = self.permanent_dots(chart, &key, &plot);
        self.host.pointer_hover(a);
        let start = self.marker_positions(&plot)?;
        self.host.pointer_hover(b);
        let end = self.marker_positions(&plot)?;
        let path = Path {
            plot,
            bounds,
            start,
            end,
        };
        self.host.pointer_hover(away);
        self.host.set_reduce_motion(false);
        self.host.pointer_hover(a);
        let entry = self.capture_markers(&path, 0);
        let growing = self.capture_markers(&path, 60);
        let first = self.capture_markers(&path, 60);
        self.host.pointer_hover(b);
        let moving = self.capture_markers(&path, 60);
        self.host.pointer_hover(a);
        let reverse = self.capture_markers(&path, 0);
        let returned = self.capture_markers(&path, 300);
        self.host.pointer_hover(b);
        let second = self.capture_markers(&path, 300);
        self.host.pointer_hover(away);
        let shrinking = self.capture_markers(&path, 60);
        self.host.pointer_hover(a);
        let returning = self.capture_markers(&path, 0);
        let restored = self.capture_markers(&path, 300);
        self.host.pointer_hover(away);
        let outside = self.capture_markers(&path, 120);
        self.host.set_reduce_motion(true);
        self.host.pointer_hover(a);
        let reduced_start = self.capture_markers(&path, 0);
        self.host.pointer_hover(b);
        let reduced_end = self.capture_markers(&path, 0);
        self.host.pointer_hover(away);
        let reduced_exit = self.capture_markers(&path, 0);
        let fixed = (0..6)
            .filter_map(|i| {
                self.host
                    .plot_mark_points(&path.plot, &format!("{key}-alpha-{i}"))?;
                self.round_label(&format!("{key}-grade-{i}"))
            })
            .collect();
        Ok(HoverTrace {
            chart,
            dark: self.host.is_dark(),
            entry,
            growing,
            first,
            moving,
            reverse,
            returned,
            fixed_before,
            fixed_after: self.permanent_dots(chart, &key, &path.plot),
            second,
            shrinking,
            returning,
            restored,
            outside,
            reduced_start,
            reduced_end,
            reduced_exit,
            fixed,
        })
    }
}
