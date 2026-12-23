//! Geometry for chart styles. Decorative marks have no matching text or input target.

use super::{format, polygon, DrawingCommand, DrawingMark, Vec};

/// The edge where a positive bar starts.
#[derive(Clone, Copy, Debug, Default)]
pub enum BarOrigin {
    /// Grow towards the right.
    #[default]
    Left,
    /// Grow towards the left.
    Right,
    /// Grow downwards.
    Top,
    /// Grow upwards.
    Bottom,
}

/// The paint applied to each bar.
#[derive(Clone, Copy, Debug, Default)]
pub enum BarFill {
    /// Use the sign color.
    #[default]
    Solid,
    /// Fade along the length of the bar.
    Gradient,
    /// Give each bar a different gradient.
    PerBar,
    /// Fade diagonally across the bar.
    Diagonal,
}

/// The outline and interior of a radar series.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RadarStyle {
    /// Draw an outline and small data points.
    #[default]
    Outline,
    /// Add a translucent interior.
    Filled,
    /// Emphasize each data point.
    Dots,
    /// Keep invisible data targets on the outline.
    LinesOnly,
}

pub(crate) fn dot(name: alloc::string::String, color: u32, [x, y]: [f32; 2]) -> DrawingMark {
    sized_dot(name, color, [x, y], 0.024)
}
pub(crate) fn sized_dot(
    name: alloc::string::String,
    color: u32,
    [x, y]: [f32; 2],
    radius: f32,
) -> DrawingMark {
    let points = core::array::from_fn::<_, 12, _>(|i| {
        let angle = super::drawing_index(i) * core::f32::consts::TAU / 12.;
        [
            (x + radius * libm::cosf(angle)).clamp(0., 1.),
            (y + radius * libm::sinf(angle)).clamp(0., 1.),
        ]
    });
    polygon(name, color, 0., &points)
}

/// Sample a Catmull-Rom curve at the same eight intervals as the other smooth paths.
pub(super) fn natural(points: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut path = alloc::vec![points[0]];
    for (i, pair) in points.windows(2).enumerate() {
        let before = points[i.saturating_sub(1)];
        let after = points[(i + 2).min(points.len() - 1)];
        for step in 1_u8..=8 {
            let t = f32::from(step) / 8.;
            let u = 1. - t;
            path.push(core::array::from_fn(|axis| {
                let a = pair[0][axis];
                let b = pair[1][axis];
                a + (b - a) * t * t * (3. - 2. * t)
                    + 0.5 * t * u * ((b - before[axis]) * u - (after[axis] - a) * t)
            }));
        }
    }
    path
}

pub(super) fn smooth(points: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut path = alloc::vec![points[0]];
    for pair in points.windows(2) {
        let [[x, y], [end_x, end_y]] = [pair[0], pair[1]];
        for step in 1_u8..=8 {
            let t = f32::from(step) / 8.;
            path.push([x + (end_x - x) * t, y + (end_y - y) * t * t * (3. - 2. * t)]);
        }
    }
    path
}

pub(super) fn area_gradient(
    mark: &DrawingMark,
    top: &[[f32; 2]],
    bottom: &[[f32; 2]],
    opacity: Option<u32>,
) -> Vec<DrawingMark> {
    let interpolate = |i: usize, t: f32| {
        let [x, y] = top[i];
        [x, y + (bottom[i][1] - y) * t]
    };
    (0_u8..16)
        .map(|index| {
            let points = (0..top.len())
                .map(|i| interpolate(i, f32::from(index) / 16.))
                .chain(
                    (0..top.len())
                        .rev()
                        .map(|i| interpolate(i, f32::from(index + 1) / 16.)),
                )
                .collect::<Vec<_>>();
            polygon(
                format!("{}-band-{index}", mark.name),
                (mark.color & 0xffff_ff00)
                    | opacity.map_or(192 - 11 * u32::from(index), |alpha| {
                        alpha * u32::from(15 - index) / 15
                    }),
                0.,
                &points,
            )
        })
        .collect()
}

pub(crate) struct BarGeometry {
    pub(crate) tip_radii: Option<[f32; 2]>,
    pub(crate) start: [f32; 2],
    pub(crate) end: [f32; 2],
    pub(crate) color: u32,
    pub(crate) index: usize,
}

fn rounded_tip(
    name: alloc::string::String,
    color: u32,
    dx: f32,
    dy: f32,
    project: impl Fn([f32; 2]) -> [f32; 2],
) -> DrawingMark {
    let mut mark = polygon(
        name,
        color,
        0.,
        &[
            project([0., 0.]),
            project([1. - dx, 0.]),
            project([1., dy]),
            project([1., 1. - dy]),
            project([1. - dx, 1.]),
            project([0., 1.]),
        ],
    );
    for (i, side, tip) in [(2, 0., [1., dy]), (4, 1., [1. - dx, 1.])] {
        let control = project([1., side]);
        mark.commands[i] = DrawingCommand::Cubic(control, control, project(tip));
    }
    mark
}

impl BarGeometry {
    pub(crate) fn paint(
        self,
        name: alloc::string::String,
        origin: BarOrigin,
        fill: BarFill,
        rounded: bool,
        output: &mut Vec<DrawingMark>,
    ) {
        let [x, y] = self.start;
        let [end, bottom] = self.end;
        let color = if matches!(fill, BarFill::PerBar) {
            super::color(self.index)
        } else {
            self.color
        };
        let transform = |[x, y]: [f32; 2]| match origin {
            BarOrigin::Left => [x, y],
            BarOrigin::Right => [1. - x, y],
            BarOrigin::Top => [y, x],
            BarOrigin::Bottom => [y, 1. - x],
        };
        let project = |[u, v]: [f32; 2]| transform([x + (end - x) * u, y + (bottom - y) * v]);
        let rounded = rounded && (x - end).abs() > 0. && (y - bottom).abs() > 0.;
        if let Some([length, breadth]) = self.tip_radii.filter(|_| {
            !rounded
                && matches!(fill, BarFill::Solid)
                && (x - end).abs() > 0.
                && (y - bottom).abs() > 0.
        }) {
            let dx = (length / (end - x).abs()).min(0.5);
            let dy = (breadth / (bottom - y).abs()).min(0.5);
            output.push(rounded_tip(name, color, dx, dy, project));
            return;
        }
        let corners = if rounded {
            let r = ((end - x).abs() * 0.5).min((bottom - y) * 0.5).min(0.04);
            let dx = r / (end - x).abs();
            let dy = r / (bottom - y);
            alloc::vec![
                [dx, 0.],
                [1. - dx, 0.],
                [1., dy],
                [1., 1. - dy],
                [1. - dx, 1.],
                [dx, 1.],
                [0., 1. - dy],
                [0., dy]
            ]
        } else {
            alloc::vec![[0., 0.], [1., 0.], [1., 1.], [0., 1.]]
        };
        let mut mark = polygon(
            name,
            color,
            0.,
            &corners.iter().copied().map(project).collect::<Vec<_>>(),
        );
        if rounded {
            for (i, corner) in [(2, [1., 0.]), (4, [1., 1.]), (6, [0., 1.]), (8, [0., 0.])] {
                let control = project(corner);
                let command = DrawingCommand::Cubic(control, control, project(corners[i % 8]));
                if i == 8 {
                    mark.commands.insert(i, command);
                } else {
                    mark.commands[i] = command;
                }
            }
        }
        if !matches!(fill, BarFill::Solid) {
            mark.color = color & 0xffff_ff20;
            for band in 0_u8..16 {
                let t = f32::from(band) / 16.;
                let next = f32::from(band + 1) / 16.;
                let strip = gradient_strip(&corners, t, next, matches!(fill, BarFill::Diagonal));
                if strip.len() >= 3 {
                    output.push(polygon(
                        format!("{}-band-{band}", mark.name),
                        (color & 0xffff_ff00) | (48 + 13 * u32::from(band)),
                        0.,
                        &strip.into_iter().map(project).collect::<Vec<_>>(),
                    ));
                }
            }
        }
        output.push(mark);
    }
}

// Clip the outline against the two parallel edges of a gradient band.
fn gradient_strip(corners: &[[f32; 2]], t: f32, next: f32, diagonal: bool) -> Vec<[f32; 2]> {
    let mut strip = corners.to_vec();
    for (bound, side) in [(t, 1.), (next, -1.)] {
        let distance =
            |[u, v]: [f32; 2]| (if diagonal { f32::midpoint(u, v) } else { u } - bound) * side;
        let mut clipped = Vec::new();
        for (&a, &b) in strip.iter().zip(strip.iter().cycle().skip(1)) {
            let (da, db) = (distance(a), distance(b));
            if da >= 0. {
                clipped.push(a);
            }
            if (da < 0.) != (db < 0.) {
                let fraction = da / (da - db);
                clipped.push([
                    a[0] + (b[0] - a[0]) * fraction,
                    a[1] + (b[1] - a[1]) * fraction,
                ]);
            }
        }
        strip = clipped;
    }
    strip
}
