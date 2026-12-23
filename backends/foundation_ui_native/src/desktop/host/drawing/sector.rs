//! Resolve pointer positions against the arc and hole of a circular chart.
use super::{DrawingCommand, DrawingMark};
use gpui::{Bounds, Pixels, Point};
use std::{
    cell::{Ref, RefCell},
    collections::BTreeMap,
    f32::consts::TAU,
    rc::Rc,
    time::Instant,
};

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
    fn emphasize(self, source: &DrawingMark, width: Pixels, lift: f32, focus: f32) -> DrawingMark {
        let mut mark = source.clone();
        let opacity = 1. - 0.35 * focus * (1. - lift);
        mark.color = gpui::rgba(mark.color).opacity(opacity).into();
        if lift <= 0. {
            return mark;
        }
        let grow = 1. + 6. * lift / (self.outer * f32::from(width).max(1.));
        for command in &mut mark.commands {
            match command {
                DrawingCommand::Move(p) => expand(p, grow),
                DrawingCommand::Cubic(a, b, p) => {
                    expand(a, grow);
                    expand(b, grow);
                    expand(p, grow);
                }
                _ => break,
            }
        }
        mark
    }
}

fn expand(point: &mut [f32; 2], grow: f32) {
    for n in point {
        *n = 0.5 + (*n - 0.5) * grow;
    }
}

#[derive(Default)]
struct Spring {
    position: f32,
    velocity: f32,
    target: f32,
}

impl Spring {
    // Integrate the previous target first. Reversals keep position and velocity.
    fn advance(&mut self, elapsed: f32, selected: bool, reduced: bool) -> bool {
        let omega = TAU / 0.180;
        let decay = (-omega * elapsed).exp();
        let offset = self.position - self.target;
        let travel = (self.velocity + omega * offset) * elapsed;
        self.position = self.target + (offset + travel) * decay;
        self.velocity = (self.velocity - omega * travel) * decay;
        self.target = if selected { 1. } else { 0. };
        if reduced || ((self.position - self.target).abs() < 0.001 && self.velocity.abs() < 0.001) {
            self.position = self.target;
            self.velocity = 0.;
            return false;
        }
        true
    }
}

#[derive(Default)]
pub(super) struct Frame {
    lifts: BTreeMap<String, Spring>,
    sampled: Option<Instant>,
    changed: Option<Instant>,
    visible: bool,
    initial: f32,
    focus: f32,
}

impl Frame {
    fn update_focus(&mut self, now: Instant, visible: bool, reduced: bool) {
        let elapsed = self.changed.map_or(0., |start| {
            now.saturating_duration_since(start).as_secs_f32()
        });
        let fraction = (elapsed / 0.120).min(1.);
        self.focus = if self.visible {
            self.initial + (1. - self.initial) * super::highlight::ease(fraction, 0.16, 0.3, 1.)
        } else {
            self.initial * (1. - super::highlight::ease(fraction, 0.4, 1., 0.))
        };
        if reduced {
            self.focus = if visible { 1. } else { 0. };
        }
        if self.visible != visible || reduced {
            self.initial = self.focus;
            self.changed = Some(now);
            self.visible = visible;
        }
    }

    fn update(&mut self, now: Instant, selected: Option<&str>, reduced: bool) -> bool {
        self.update_focus(now, selected.is_some(), reduced);
        if !self.visible && self.focus <= 0. {
            self.lifts.clear();
            self.sampled = None;
            return false;
        }
        let elapsed = self
            .sampled
            .replace(now)
            .map_or(0., |last| now.saturating_duration_since(last).as_secs_f32());
        if let Some(name) = selected {
            if !self.lifts.contains_key(name) {
                self.lifts.insert(name.to_owned(), Spring::default());
            }
        }
        let mut moving = !self.visible || self.focus < 1.;
        self.lifts.retain(|name, spring| {
            let active = Some(name.as_str()) == selected;
            let traveling = spring.advance(elapsed, active, reduced);
            moving |= traveling;
            active || traveling
        });
        moving
    }
}

#[derive(Clone, Default)]
pub(super) struct Motion(Rc<RefCell<Frame>>);

impl Motion {
    pub(super) fn frame(
        &self,
        selected: Option<&super::guide::Datum>,
        window: &mut gpui::Window,
        cx: &gpui::App,
    ) -> Option<Ref<'_, Frame>> {
        let target = selected
            .filter(|d| d.sector.is_some())
            .map(|d| d.name.as_str());
        let mut frame = self.0.borrow_mut();
        if target.is_none() && frame.lifts.is_empty() {
            return None;
        }
        if frame.update(cx.background_executor().now(), target, cx.reduce_motion()) {
            window.request_animation_frame();
        }
        drop(frame);
        Some(self.0.borrow())
    }
}

pub(super) fn highlight<'a>(
    mark: &'a DrawingMark,
    frame: Option<&Frame>,
    width: Pixels,
) -> std::borrow::Cow<'a, DrawingMark> {
    let Some(frame) = frame.filter(|f| f.focus > 0.) else {
        return std::borrow::Cow::Borrowed(mark);
    };
    if let Some(name) = mark.name.strip_suffix("-leader") {
        if let (Some(spring), [DrawingCommand::Move(start), DrawingCommand::Line(elbow), ..]) =
            (frame.lifts.get(name), mark.commands.as_slice())
        {
            let radius = polar(*start).1;
            let travel = 6. * spring.position * frame.focus / f32::from(width).max(1.);
            if radius > 0. {
                let mut line = mark.clone();
                let mut end = *start;
                expand(&mut end, (radius + travel).min(polar(*elbow).1) / radius);
                line.commands[0] = DrawingCommand::Move(end);
                return std::borrow::Cow::Owned(line);
            }
        }
    }
    let Some(sector) = Sector::read(&mark.commands) else {
        return std::borrow::Cow::Borrowed(mark);
    };
    let lift = frame
        .lifts
        .get(&mark.name)
        .map_or(0., |spring| spring.position * frame.focus);
    std::borrow::Cow::Owned(sector.emphasize(mark, width, lift, frame.focus))
}
