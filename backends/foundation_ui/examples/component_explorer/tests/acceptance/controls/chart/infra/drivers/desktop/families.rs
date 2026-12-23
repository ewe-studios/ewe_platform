//! Record a Replay from the visible toolbar through its final frame.
use super::{example_name, node_name, plot_name, Example, IncomeItem, Motion, SimulatedChart};
use crate::chart::protocol::{FamilyDrawing, FamilyFrame, FamilyPlayback};
use gpui::{point, px, Bounds, Pixels};
use std::time::Duration;

fn opacity(ink: u32) -> f32 {
    f32::from(ink.to_be_bytes()[3]) / 255.
}

impl SimulatedChart {
    pub(super) fn play_visible(
        &mut self,
        example: Example,
        motion: Motion,
    ) -> Result<FamilyPlayback, String> {
        let original = self.toolbar().ok_or("No toolbar before scrolling")?;
        self.host
            .set_reduce_motion(matches!(motion, Motion::Reduced));
        if !self.reveal_plot(example)? {
            return Err(format!("Cannot see {example:?}"));
        }
        self.host.advance_animation(Duration::from_secs(1));
        self.host.redraw();
        let settled = self.motion_frame(example)?;
        let away = matches!(motion, Motion::ReturnToChart);
        if away {
            self.leave_example(example)?;
        }
        let button = self.toolbar().ok_or("Cannot see Replay")?;
        let at = point(px(button.center.0), px(button.center.1));
        self.host.pointer_press(at);
        self.host.pointer_release(at);
        self.host.redraw();
        if away {
            self.host.advance_animation(Duration::from_secs(1));
            if !self.reveal_plot(example)? {
                return Err("Cannot return to chart".into());
            }
        }
        let mut frames = vec![self.motion_frame(example)?];
        if !matches!(motion, Motion::Reduced) {
            for (step, millis) in [250, 250, 500].into_iter().enumerate() {
                if away && step == 1 {
                    self.leave_example(example)?;
                }
                self.host.advance_animation(Duration::from_millis(millis));
                if away && step == 1 && !self.reveal_plot(example)? {
                    return Err("Cannot return to moving chart".into());
                }
                self.host.redraw();
                frames.push(self.motion_frame(example)?);
            }
        }
        Ok(FamilyPlayback {
            original,
            settled,
            frames,
        })
    }

    fn leave_example(&mut self, example: Example) -> Result<(), String> {
        if !self.reveal_plot(Example::StackedArea)? {
            return Err("Cannot return to Visitors".into());
        }
        let viewport = self
            .host
            .named_bounds("panel-detail-scroll")
            .ok_or("Missing scroll view")?;
        let plot = self
            .host
            .named_bounds(&plot_name(example))
            .ok_or("Missing plot")?;
        if viewport.intersects(&plot) {
            return Err("Target still in view".into());
        }
        Ok(())
    }
    fn motion_frame(&mut self, example: Example) -> Result<FamilyFrame, String> {
        if let Some(error) = self.host.surface_error() {
            return Err(error);
        }
        let plot = plot_name(example);
        let key = format!("chart-{}", example_name(example));
        let bounds = self.host.named_bounds(&plot).ok_or("No visible chart")?;
        let viewport = self
            .host
            .named_bounds("panel-detail-scroll")
            .ok_or("No viewport")?;
        if !viewport.contains(&bounds.center()) {
            return Err(format!("Hidden {example:?} after Replay"));
        }
        let offset = self
            .host
            .vertical_scroll_offset("panel-detail-scroll")
            .ok_or("No scroll position")?;
        let mut labels = Vec::new();
        let drawing = match example {
            Example::PieWithLabels => {
                let mut starts = Vec::new();
                let mut leaders = Vec::new();
                for i in 0.. {
                    let name = format!("{key}-{i}");
                    let Some(wedge) = self.round_wedge(&plot, &name, bounds.center()) else {
                        break;
                    };
                    starts.push(wedge.start / std::f32::consts::TAU);
                    labels.push(self.text_opacity(&format!("{name}-label"))?);
                    let line = self
                        .host
                        .plot_mark_color(&plot, &format!("{name}-leader"))
                        .ok_or("Missing leader")?;
                    leaders.push(line.to_be_bytes());
                }
                FamilyDrawing::Sweep { starts, leaders }
            }
            Example::Radar => self.radar_motion(&plot, &key, bounds)?,
            Example::BarFromLeft => {
                let mut lengths = Vec::new();
                for i in 0.. {
                    let name = format!("{key}-{i}");
                    let Some(path) = self.host.plot_mark_points(&plot, &name) else {
                        break;
                    };
                    let positions = path.iter().map(|p| f32::from(p.x));
                    let start = positions.clone().reduce(f32::min).ok_or("No bar start")?;
                    let end = positions.reduce(f32::max).ok_or("No bar end")?;
                    lengths.push(end - start);
                    labels.push(self.text_opacity(&format!("{name}-value"))?);
                }
                FamilyDrawing::Columns { lengths }
            }
            _ => self.reveal_motion(example, &plot, &key, bounds, &mut labels)?,
        };
        Ok(FamilyFrame {
            control: self.toolbar().ok_or("No Replay button")?,
            summary: self
                .summary(example)
                .ok_or_else(|| format!("No summary for {example:?}"))?,
            position: (offset.into(), bounds.left().into(), bounds.top().into()),
            drawing,
            opacity: labels,
        })
    }

    fn text_opacity(&self, id: &str) -> Result<f32, String> {
        self.host
            .label_opacity(id)
            .ok_or_else(|| format!("Missing text {id}"))
    }

    fn radar_motion(
        &self,
        plot: &str,
        key: &str,
        bounds: Bounds<Pixels>,
    ) -> Result<FamilyDrawing, String> {
        let center = bounds.center();
        let profile = self
            .host
            .plot_mark_points(plot, &format!("{key}-alpha"))
            .ok_or("Missing Alpha profile")?;
        let distances = profile
            .into_iter()
            .map(|p| f32::from(p.x - center.x).hypot(f32::from(p.y - center.y)))
            .collect();
        let mut grid = Vec::new();
        for part in ["axis", "ring"] {
            for index in 0.. {
                let Some(points) = self
                    .host
                    .plot_mark_points(plot, &format!("{key}-{part}-{index}"))
                else {
                    break;
                };
                grid.push(
                    points
                        .into_iter()
                        .map(|p| (p.x.into(), p.y.into()))
                        .collect(),
                );
            }
        }
        Ok(FamilyDrawing::Radial { distances, grid })
    }

    fn reveal_motion(
        &self,
        example: Example,
        plot: &str,
        key: &str,
        bounds: Bounds<Pixels>,
        labels: &mut Vec<f32>,
    ) -> Result<FamilyDrawing, String> {
        let mut dates = 0;
        let mut future = None;
        if let Example::Annual(report) = example {
            for item in IncomeItem::ALL {
                for part in ["amount", "name", "change"] {
                    if let Some(color) = self
                        .host
                        .plot_mark_color(plot, &format!("{}-{part}", node_name(report, item)))
                    {
                        labels.push(opacity(color));
                    }
                }
            }
        } else if example == Example::Candles {
            while self
                .host
                .plot_mark_points(plot, &format!("{key}-{dates}"))
                .is_some()
                && self
                    .host
                    .plot_mark_points(plot, &format!("{key}-{dates}-wick"))
                    .is_some()
            {
                dates += 1;
            }
        } else if example == Example::PartialArea {
            let path = self
                .host
                .plot_mark_points(plot, &format!("{key}-series-stroke"))
                .ok_or("Missing price line")?;
            dates = path.len();
            future = Some(
                f32::from(bounds.right() - path.last().ok_or("Empty price line")?.x)
                    / f32::from(bounds.size.width),
            );
        }
        let width = self
            .host
            .plot_paint_width(plot)
            .ok_or("Missing reveal mask")?;
        Ok(FamilyDrawing::Reveal {
            fraction: f32::from(width) / f32::from(bounds.size.width),
            dates,
            future,
        })
    }
}
