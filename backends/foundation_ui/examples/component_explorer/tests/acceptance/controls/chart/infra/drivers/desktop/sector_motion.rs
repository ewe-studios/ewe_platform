//! Follow painted arcs in the visible gallery.
use super::{example_name, plot_name, Example, Pixels, Point, SimulatedChart};
use crate::chart::protocol::sector_motion::{Frame, SectorPanel, SectorVisit, Slice};
use gpui::{point, px};
use std::time::Duration;

struct Disk {
    origin: Point<Pixels>,
    key: String,
    plot: String,
}
impl Disk {
    fn at(&self, s: &Slice, angle: f32) -> Point<Pixels> {
        let radius = s.outer.midpoint(s.inner);
        self.origin + point(px(radius * angle.sin()), px(-radius * angle.cos()))
    }
    fn sample(&self, host: &mut SimulatedChart, ms: u64) -> Result<Frame, String> {
        if ms > 0 {
            host.host.advance_animation(Duration::from_millis(ms));
        }
        let slices = (0..)
            .map_while(|i| host.round_wedge(&self.plot, &format!("{}-{i}", self.key), self.origin))
            .map(|w| {
                let color = w.fill.ok_or("Missing sector fill")?;
                Ok(Slice {
                    outer: w.outer,
                    inner: w.inner,
                    start: w.start,
                    sweep: w.sweep,
                    rgb: color >> 8,
                    alpha: color.to_be_bytes()[3],
                })
            })
            .collect::<Result<_, String>>()?;
        Ok(Frame {
            slices,
            tooltip: host.host.painted_plot_tooltip(&self.plot),
        })
    }
}
impl SectorPanel for SimulatedChart {
    fn visit_sectors(&mut self, chart: Example) -> Result<SectorVisit, String> {
        self.host.set_reduce_motion(true);
        if !self.reveal_plot(chart)? {
            return Err(format!("Cannot reveal {chart:?}"));
        }
        let plot = plot_name(chart);
        let bounds = self.host.named_bounds(&plot).ok_or("Missing disk")?;
        let disk = Disk {
            plot,
            key: format!("chart-{}", example_name(chart)),
            origin: bounds.center(),
        };
        let away = point(disk.origin.x, bounds.top() - px(2.));
        self.host.pointer_hover(away);
        self.host.set_reduce_motion(false);
        // Finish the opening sweep before moving the pointer.
        let rest = disk.sample(self, 1000)?;
        let [first, second, ..] = rest.slices.as_slice() else {
            return Err("Need two painted sectors".into());
        };
        let a = disk.at(second, second.start + second.sweep / 2.);
        let b = disk.at(first, first.start + first.sweep / 2.);
        self.host.pointer_hover(a);
        let entry = disk.sample(self, 0)?;
        let rising = disk.sample(self, 60)?;
        let selected = disk.sample(self, 360)?;
        self.host.pointer_hover(b);
        let crossing = disk.sample(self, 60)?;
        self.host.pointer_hover(a);
        let reversal = disk.sample(self, 0)?;
        let returning = disk.sample(self, 60)?;
        let restored = disk.sample(self, 360)?;
        self.host.pointer_hover(away);
        let leaving = disk.sample(self, 60)?;
        let outside = disk.sample(self, 360)?;
        self.host.set_reduce_motion(true);
        self.host.pointer_hover(a);
        let reduced = disk.sample(self, 0)?;
        self.host.pointer_hover(b);
        let switched = disk.sample(self, 0)?;
        self.host.pointer_hover(away);
        let released = disk.sample(self, 0)?;
        let hole = if chart == Example::Pie {
            None
        } else {
            self.host.pointer_hover(a);
            self.host.pointer_hover(disk.origin);
            Some(disk.sample(self, 0)?)
        };
        let mut gaps = Vec::new();
        if chart == Example::PaddedDonut {
            let last = rest.slices.last().ok_or("Missing final sector")?;
            let mut prior = last.start + last.sweep - std::f32::consts::TAU;
            for sector in &rest.slices {
                self.host.pointer_hover(a);
                self.host
                    .pointer_hover(disk.at(sector, prior.midpoint(sector.start)));
                gaps.push(disk.sample(self, 0)?);
                prior = sector.start + sector.sweep;
            }
        }
        self.host.pointer_hover(away);
        Ok(SectorVisit {
            chart,
            dark: self.host.is_dark(),
            rest,
            entry,
            rising,
            selected,
            crossing,
            reversal,
            returning,
            restored,
            leaving,
            outside,
            reduced,
            switched,
            released,
            hole,
            gaps,
        })
    }
}
