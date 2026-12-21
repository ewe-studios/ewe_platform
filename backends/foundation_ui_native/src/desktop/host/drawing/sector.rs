//! Resolve pointer positions against the arc and hole of a circular chart.
use super::{DrawingCommand, DrawingMark};
use gpui::{Bounds, Pixels, Point};
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
pub(super) struct Sector {
    start: f32,
    sweep: f32,
    inner: f32,
    outer: f32,
}
fn polar([x, y]: [f32; 2]) -> (f32, f32) {
    ((x - 0.5).atan2(0.5 - y), (x - 0.5).hypot(y - 0.5))
}
impl Sector {
    pub(super) fn read(commands: &[DrawingCommand]) -> Option<Self> {
        let DrawingCommand::Move(first) = *commands.first()? else {
            return None;
        };
        let (start, outer) = polar(first);
        let mut sweep = 0.;
        let mut last = start;
        for command in &commands[1..] {
            match *command {
                DrawingCommand::Cubic(_, _, p) => {
                    let angle = polar(p).0;
                    sweep += (angle - last).rem_euclid(TAU);
                    last = angle;
                }
                DrawingCommand::Line(p) if sweep > 0. => {
                    return Some(Self {
                        start,
                        sweep,
                        inner: polar(p).1,
                        outer,
                    })
                }
                _ => return None,
            }
        }
        None
    }
    pub(super) fn middle(self) -> [f32; 2] {
        let angle = self.start + self.sweep / 2.;
        let radius = self.inner.midpoint(self.outer);
        [0.5 + radius * angle.sin(), 0.5 - radius * angle.cos()]
    }
    pub(super) fn includes(self, b: Bounds<Pixels>, pos: Point<Pixels>) -> bool {
        let (angle, radius) = polar([
            f32::from(pos.x - b.left()) / f32::from(b.size.width),
            f32::from(pos.y - b.top()) / f32::from(b.size.height),
        ]);
        (self.inner..=self.outer).contains(&radius)
            && (angle - self.start).rem_euclid(TAU) <= self.sweep
    }
    pub(super) fn emphasize(
        self,
        source: &DrawingMark,
        width: Pixels,
        active: bool,
    ) -> DrawingMark {
        let mut mark = source.clone();
        if !active {
            let alpha = (mark.color & 0xff) * 65 / 100;
            mark.color = (mark.color & 0xffff_ff00) | alpha;
            return mark;
        }
        let grow = 1. + 6. / (self.outer * f32::from(width).max(1.));
        let expand = |v: &mut [f32; 2]| {
            for n in v {
                *n = 0.5 + (*n - 0.5) * grow;
            }
        };
        for command in &mut mark.commands {
            match command {
                DrawingCommand::Move(p) => expand(p),
                DrawingCommand::Cubic(a, b, p) => {
                    expand(a);
                    expand(b);
                    expand(p);
                }
                _ => break,
            }
        }
        mark
    }
}

pub(super) fn highlight<'a>(
    mark: &'a DrawingMark,
    selected: Option<&super::guide::Datum>,
    width: Pixels,
) -> std::borrow::Cow<'a, DrawingMark> {
    let Some(datum) = selected.filter(|d| d.sector.is_some()) else {
        return std::borrow::Cow::Borrowed(mark);
    };
    let Some(sector) = Sector::read(&mark.commands) else {
        return std::borrow::Cow::Borrowed(mark);
    };
    std::borrow::Cow::Owned(sector.emphasize(mark, width, datum.name == mark.name))
}
