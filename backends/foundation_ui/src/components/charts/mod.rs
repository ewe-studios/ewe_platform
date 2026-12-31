//! Public charts that share the named drawing surface.

use alloc::{
    borrow::{Cow, ToOwned},
    collections::BTreeSet,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::f64::consts::{FRAC_PI_2, TAU};

use foundation_ui_traits::{
    Html, HtmlText,
    drawing::{Drawing, DrawingCommand, DrawingFit, DrawingMark},
};

use super::{
    Button,
    visuals::{datum_mark, drawing_surface, polygon, set_text},
};
use crate::shared::plot::LinearScale;

mod sankey;
pub(super) mod variants;
pub use sankey::{SankeyChart, SankeyLink, SankeyNode};
pub use variants::{BarFill, BarOrigin, RadarStyle};

const COLORS: &[u32] = &[0x3574_B9FF, 0xBC49_3AFF, 0x2C79_56FF, 0x8A58_A9FF];

/// A named axis category.
#[derive(Clone, Debug)]
pub struct ChartCategory {
    name: Cow<'static, str>,
    label: HtmlText,
}

impl ChartCategory {
    /// Set the stable name and the readable label.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
        }
    }
}

/// A series with one value for each axis category.
#[derive(Clone, Debug)]
pub struct ChartSeries {
    category: ChartCategory,
    values: Vec<f64>,
}

impl ChartSeries {
    /// Set the series identity, label, and ordered values.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        values: Vec<f64>,
    ) -> Self {
        Self {
            category: ChartCategory::new(name, label),
            values,
        }
    }
}

/// How the line joins adjacent categories.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LineShape {
    /// Join each pair with a straight line.
    Straight,
    /// Hold the previous value until the next category.
    Stepped,
}

#[derive(Clone, Copy, Debug)]
enum Samples {
    Diamond,
    Dot,
    OnHover,
}

#[derive(Clone, Copy, Debug)]
struct LineFrame {
    top: f32,
    bottom: f32,
    stroke: f32,
}

/// A chart that shares the same categories across its series.
#[derive(Clone, Debug)]
pub struct CartesianChart {
    header: Header,
    categories: Vec<ChartCategory>,
    smooth: bool,
    samples: Samples,
    gradient: bool,
    full_width_area: bool,
    line_frame: Option<LineFrame>,
    stack_palette: Vec<u32>,
    area_palette: Vec<u32>,
    line_scale: Option<LinearScale>,
    line_palette: Vec<u32>,
    extent: f32,
}

impl CartesianChart {
    /// Set the chart identity, title, and axis order.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        title: impl Into<HtmlText>,
        categories: Vec<ChartCategory>,
    ) -> Self {
        Self {
            header: Header::new(name, title),
            categories,
            smooth: false,
            samples: Samples::Diamond,
            gradient: false,
            full_width_area: false,
            line_frame: None,
            stack_palette: Vec::new(),
            area_palette: Vec::new(),
            line_scale: None,
            line_palette: Vec::new(),
            extent: 1.,
        }
    }

    /// Smooth the joins on lines and areas. Stepped lines keep their right angles.
    #[must_use]
    pub fn with_smoothing(mut self) -> Self {
        self.smooth = true;
        self
    }

    /// Fix the range for all line series. Reject reversed or nonfinite bounds.
    /// By default the lowest and highest values define the range.
    #[must_use]
    pub fn with_line_range(mut self, minimum: f64, maximum: f64) -> Option<Self> {
        if minimum >= maximum {
            return None;
        }
        self.line_scale = Some(LinearScale::new(maximum, minimum)?);
        Some(self)
    }

    /// Supply line colors in red, green, blue and alpha byte order.
    /// Additional series keep the standard palette.
    #[must_use]
    pub fn with_line_palette(mut self, colors: Vec<u32>) -> Self {
        self.line_palette = colors;
        self
    }

    /// Start areas at the left edge. Use the full configured extent without the usual side margins.
    #[must_use]
    pub fn with_full_width_area(mut self) -> Self {
        self.full_width_area = true;
        self
    }

    /// Place a line across the full plot. Supply vertical bounds as fractions of its height.
    /// Full-width areas can use this frame for both the fill and the outline.
    /// The stroke width is a fraction of the shorter side.
    #[must_use]
    pub fn with_line_frame(mut self, top: f32, bottom: f32, stroke: f32) -> Option<Self> {
        if !(0.0..=1.0).contains(&top)
            || !(top..=1.0).contains(&bottom)
            || top >= bottom
            || !(0.0..=1.0).contains(&stroke)
            || stroke <= 0.0
        {
            return None;
        }
        self.line_frame = Some(LineFrame {
            top,
            bottom,
            stroke,
        });
        Some(self)
    }

    fn area_y(&self, scale: Option<LinearScale>, value: f64) -> f32 {
        if let (true, Some(frame)) = (self.full_width_area, self.line_frame) {
            let y = coordinate(scale.and_then(|s| s.fraction(value)).unwrap_or(0.5));
            frame.top + (frame.bottom - frame.top) * y
        } else {
            position(scale, value)
        }
    }

    fn area_x(&self, index: usize, count: usize) -> f32 {
        if self.full_width_area {
            drawing_index(index) / drawing_index(count - 1) * self.extent
        } else {
            axis_point(index, count, self.extent)
        }
    }

    /// Keep the sample positions available to guides without drawing permanent diamonds.
    #[must_use]
    pub fn with_hover_points(mut self) -> Self {
        self.samples = Samples::OnHover;
        self
    }

    /// Draw large circular data points.
    #[must_use]
    pub fn with_dots(mut self) -> Self {
        self.samples = Samples::Dot;
        self
    }

    /// Fade each area towards its baseline.
    #[must_use]
    pub fn with_gradient(mut self) -> Self {
        self.gradient = true;
        self
    }

    /// Use an opaque outline and the supplied fill for each area.
    /// Each value stores red, green, blue and alpha bytes in this order.
    /// A gradient fades from this alpha to zero at the baseline.
    #[must_use]
    pub fn with_area_palette(mut self, fills: Vec<u32>) -> Self {
        self.area_palette = fills;
        self
    }

    /// Reserve space for categories that have no data yet.
    #[must_use]
    pub fn with_extent(mut self, fraction: f32) -> Option<Self> {
        if !(0.0..=1.).contains(&fraction) || fraction == 0. {
            return None;
        }
        self.extent = fraction;
        Some(self)
    }

    /// Draw lines for two or more categories. Return no view for invalid series.
    #[must_use]
    pub fn line(&self, series: &[ChartSeries], shape: LineShape) -> Option<Html> {
        self.validate_series(series)?;
        if self.categories.len() < 2 {
            return None;
        }
        let scale = self.line_scale.or_else(|| {
            y_scale(
                series
                    .iter()
                    .flat_map(|series| series.values.iter().copied()),
            )
        });
        let mut samples = Vec::new();
        let mut marks: Vec<_> = series
            .iter()
            .enumerate()
            .map(|(index, series)| {
                let points: Vec<_> = series
                    .values
                    .iter()
                    .enumerate()
                    .map(|(category, &value)| {
                        let count = self.categories.len();
                        if let Some(frame) = self.line_frame {
                            let x = drawing_index(category) / drawing_index(count - 1);
                            let y =
                                coordinate(scale.and_then(|s| s.fraction(value)).unwrap_or(0.5));
                            [x * self.extent, frame.top + (frame.bottom - frame.top) * y]
                        } else {
                            [
                                axis_point(category, count, self.extent),
                                position(scale, value),
                            ]
                        }
                    })
                    .collect();
                let ink = self
                    .line_palette
                    .get(index)
                    .copied()
                    .unwrap_or_else(|| color(index));
                samples.extend(self.datum_marks(series, &points, ink));
                let points = if self.smooth && shape == LineShape::Straight {
                    if self.line_frame.is_some() {
                        variants::natural(&points)
                    } else {
                        variants::smooth(&points)
                    }
                } else {
                    points
                };
                let first = points[0];
                let mut previous = first;
                let mut commands = vec![DrawingCommand::Move(first)];
                for &point in &points[1..] {
                    if shape == LineShape::Stepped {
                        commands.push(DrawingCommand::Line([point[0], previous[1]]));
                    }
                    commands.push(DrawingCommand::Line(point));
                    previous = point;
                }
                DrawingMark {
                    name: series.category.name.to_string(),
                    color: ink,
                    stroke_width: self.line_frame.map_or(0.012, |frame| frame.stroke),
                    commands,
                }
            })
            .collect();
        marks.extend(samples);
        self.header
            .render(DrawingFit::Stretch, marks, self.readings(series))
    }

    /// Draw separate or stacked areas. Return no view for invalid series.
    #[must_use]
    pub fn area(&self, series: &[ChartSeries], stacked: bool) -> Option<Html> {
        if self.categories.len() < 2 {
            return None;
        }
        let bands = self.bands(series, stacked)?;
        let scale = y_scale(bands.iter().flatten().flatten().copied());
        let mut samples = Vec::new();
        let mut marks: Vec<_> = series
            .iter()
            .zip(bands)
            .enumerate()
            .map(|(index, (series, band))| {
                let count = band.len();
                let tops: Vec<_> = band
                    .iter()
                    .enumerate()
                    .map(|(category, pair)| {
                        [self.area_x(category, count), self.area_y(scale, pair[1])]
                    })
                    .collect();
                let fill = self.area_palette.get(index).copied();
                let ink = fill.map_or_else(|| color(index), |c| c | 0xff);
                samples.extend(self.datum_marks(series, &tops, ink));
                let baseline = band
                    .iter()
                    .enumerate()
                    .map(|(category, pair)| {
                        [self.area_x(category, count), self.area_y(scale, pair[0])]
                    })
                    .collect::<Vec<_>>();
                let (tops, baseline) = if self.smooth && self.full_width_area {
                    (variants::natural(&tops), variants::natural(&baseline))
                } else if self.smooth {
                    (variants::smooth(&tops), variants::smooth(&baseline))
                } else {
                    (tops, baseline)
                };
                let points = tops
                    .iter()
                    .chain(baseline.iter().rev())
                    .copied()
                    .collect::<Vec<_>>();
                let mut area = polygon(
                    series.category.name.to_string(),
                    fill.unwrap_or(ink & 0xffff_ffb0),
                    0.,
                    &points,
                );
                if self.gradient {
                    samples.extend(variants::area_gradient(
                        &area,
                        &tops,
                        &baseline,
                        fill.map(|c| c & 255),
                    ));
                    area.color &= 0xffff_ff00;
                }
                if fill.is_some() {
                    samples.push(DrawingMark {
                        name: format!("{}-stroke", area.name),
                        color: ink,
                        stroke_width: if self.full_width_area {
                            self.line_frame.map_or(0.003, |f| f.stroke)
                        } else {
                            0.006
                        },
                        commands: tops
                            .into_iter()
                            .enumerate()
                            .map(|(i, p)| {
                                if i == 0 {
                                    DrawingCommand::Move(p)
                                } else {
                                    DrawingCommand::Line(p)
                                }
                            })
                            .collect(),
                    });
                }
                area
            })
            .collect();
        marks.extend(samples);
        self.header
            .render(DrawingFit::Stretch, marks, self.readings(series))
    }

    /// Set the fill colors of stacked bars in series order.
    /// Each color contains red, green, blue and alpha bytes. Extra series keep their default colors.
    #[must_use]
    pub fn with_stack_palette(mut self, fills: Vec<u32>) -> Self {
        self.stack_palette = fills;
        self
    }

    /// Draw stacked bars with separate positive and negative baselines.
    #[must_use]
    pub fn stacked_bars(&self, series: &[ChartSeries]) -> Option<Html> {
        let bands = self.bands(series, true)?;
        let scale = y_scale(bands.iter().flatten().flatten().copied());
        let count = drawing_index(self.categories.len());
        let mut marks = Vec::new();
        for (index, (series, band)) in series.iter().zip(bands).enumerate() {
            for (column, (category, [start, end])) in self.categories.iter().zip(band).enumerate() {
                let [start, end] = [position(scale, start), position(scale, end)];
                if (start - end).abs() <= f32::EPSILON {
                    continue;
                }
                let left = (drawing_index(column) + 0.18) / count;
                let right = (drawing_index(column) + 0.82) / count;
                marks.push(polygon(
                    format!("{}-{}", series.category.name, category.name),
                    self.stack_palette
                        .get(index)
                        .copied()
                        .unwrap_or_else(|| color(index)),
                    0.0,
                    &[[left, start], [right, start], [right, end], [left, end]],
                ));
            }
        }
        self.header
            .render(DrawingFit::Stretch, marks, self.readings(series))
    }

    fn validate_series(&self, series: &[ChartSeries]) -> Option<()> {
        let mut categories = BTreeSet::new();
        let mut names = BTreeSet::new();
        (!series.is_empty()
            && !self.categories.is_empty()
            && self
                .categories
                .iter()
                .all(|category| categories.insert(category.name.as_ref()))
            && series.iter().all(|series| {
                names.insert(series.category.name.as_ref())
                    && series.values.len() == self.categories.len()
                    && series.values.iter().all(|value| value.is_finite())
            }))
        .then_some(())
    }

    fn datum_marks(
        &self,
        series: &ChartSeries,
        points: &[[f32; 2]],
        color: u32,
    ) -> Vec<DrawingMark> {
        self.categories
            .iter()
            .zip(points)
            .map(|(category, &point)| {
                let name = format!("{}-{}", series.category.name, category.name);
                match self.samples {
                    Samples::Dot => variants::dot(name, color, point),
                    Samples::Diamond => datum_mark(name, color, point),
                    Samples::OnHover => datum_mark(name, color & 0xffff_ff00, point),
                }
            })
            .collect()
    }

    fn bands(&self, series: &[ChartSeries], stacked: bool) -> Option<Vec<Vec<[f64; 2]>>> {
        self.validate_series(series)?;
        let mut totals = vec![[0.0; 2]; self.categories.len()];
        series
            .iter()
            .map(|series| {
                series
                    .values
                    .iter()
                    .zip(&mut totals)
                    .map(|(&value, total)| {
                        let baseline = &mut total[usize::from(value >= 0.0)];
                        let start = if stacked { *baseline } else { 0.0 };
                        let end = start + value;
                        *baseline = end;
                        end.is_finite().then_some([start, end])
                    })
                    .collect()
            })
            .collect()
    }

    fn readings(&self, series: &[ChartSeries]) -> Vec<Reading> {
        series
            .iter()
            .flat_map(|series| {
                self.categories
                    .iter()
                    .zip(&series.values)
                    .map(|(category, value)| Reading {
                        name: format!("{}-{}", series.category.name, category.name),
                        text: vec![
                            series.category.label.clone(),
                            " · ".into(),
                            category.label.clone(),
                            format!(": {value}").into(),
                        ],
                    })
            })
            .collect()
    }
}

/// A share of a pie or donut chart.
#[derive(Clone, Debug)]
pub struct PieSlice {
    category: ChartCategory,
    value: f64,
}

impl PieSlice {
    /// Set a name, a readable label, and a nonnegative weight.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, label: impl Into<HtmlText>, value: f64) -> Self {
        Self {
            category: ChartCategory::new(name, label),
            value,
        }
    }
}

/// A pie chart with an optional hole.
#[derive(Clone, Debug)]
pub struct PieChart {
    header: Header,
    inner_radius: f64,
    pad: f64,
    leaders: bool,
    shades: Vec<u32>,
    label_radius: Option<f64>,
}

impl PieChart {
    /// Set the chart name and title.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, title: impl Into<HtmlText>) -> Self {
        Self {
            header: Header::new(name, title),
            inner_radius: 0.0,
            pad: 0.,
            leaders: false,
            shades: Vec::new(),
            label_radius: None,
        }
    }

    /// Supply one red, green, blue and alpha value for each sector.
    #[must_use]
    pub fn with_sector_colors(mut self, shades: Vec<u32>) -> Self {
        self.shades = shades;
        self
    }

    /// Use bent leaders and set the ring radius as a fraction of the drawing width.
    #[must_use]
    pub fn with_outside_labels(mut self, radius: f64) -> Option<Self> {
        if !(0.0..0.45).contains(&radius) || radius == 0. {
            return None;
        }
        self.leaders = true;
        self.label_radius = Some(radius);
        Some(self)
    }

    /// Set the ratio between the inner and outer radii.
    #[must_use]
    pub fn with_inner_radius(mut self, ratio: f64) -> Option<Self> {
        if !(0.0..1.0).contains(&ratio) {
            return None;
        }
        self.inner_radius = ratio;
        Some(self)
    }

    /// Separate adjacent sectors by an angle in radians.
    #[must_use]
    pub fn with_pad_angle(mut self, angle: f64) -> Option<Self> {
        if !(0.0..TAU).contains(&angle) {
            return None;
        }
        self.pad = angle;
        Some(self)
    }

    /// Connect each sector to an external label position.
    #[must_use]
    pub fn with_leaders(mut self) -> Self {
        self.leaders = true;
        self
    }

    /// Draw sectors by weight. Return no view when the data has no positive total.
    #[must_use]
    pub fn render(&self, slices: &[PieSlice]) -> Option<Html> {
        let max = slices.iter().map(|slice| slice.value).fold(0.0, f64::max);
        if max <= 0.0
            || slices
                .iter()
                .any(|slice| !slice.value.is_finite() || slice.value < 0.0)
        {
            return None;
        }
        let total = slices.iter().map(|slice| slice.value / max).sum::<f64>();
        let mut start = -FRAC_PI_2;
        let mut marks = Vec::new();
        let mut readings = Vec::new();
        for (index, slice) in slices.iter().enumerate() {
            readings.push(Reading::value(&slice.category, slice.value));
            let end = start + TAU * (slice.value / max) / total;
            if end > start {
                let inset = (self.pad * 0.5).min((end - start) * 0.45);
                let (start, end) = (start + inset, end - inset);
                let outer = self
                    .label_radius
                    .unwrap_or(if self.leaders { 0.35 } else { 0.45 });
                if self.leaders {
                    let middle = f64::midpoint(start, end);
                    let mut line = stroke(
                        format!("{}-leader", slice.category.name),
                        color(index),
                        arc_point(middle, outer),
                        arc_point(middle, 0.49),
                    );
                    if self.label_radius.is_some() {
                        let elbow = arc_point(middle, 0.45);
                        line.stroke_width = 0.004;
                        line.color = 0x8888_8855;
                        line.commands[1] = DrawingCommand::Line(elbow);
                        line.commands.push(DrawingCommand::Line([
                            if elbow[0] < 0.5 { 0.01 } else { 0.99 },
                            elbow[1],
                        ]));
                    }
                    marks.push(line);
                }
                let mut commands = vec![DrawingCommand::Move(arc_point(start, outer))];
                arc_commands(&mut commands, start, end, outer);
                if self.inner_radius > 0.0 {
                    let inner = outer * self.inner_radius;
                    commands.push(DrawingCommand::Line(arc_point(end, inner)));
                    arc_commands(&mut commands, end, start, inner);
                } else {
                    commands.push(DrawingCommand::Line([0.5, 0.5]));
                }
                commands.push(DrawingCommand::Close);
                marks.push(DrawingMark {
                    name: slice.category.name.to_string(),
                    color: self
                        .shades
                        .get(index)
                        .copied()
                        .unwrap_or_else(|| color(index)),
                    stroke_width: 0.0,
                    commands,
                });
            }
            start = end;
        }
        self.header.render(DrawingFit::Contain, marks, readings)
    }
}

// Drawing commands store coordinates at single precision. Keep calculations at double precision until this boundary.
#[expect(
    clippy::cast_possible_truncation,
    reason = "Drawing commands store single precision coordinates"
)]
pub(super) fn coordinate(value: f64) -> f32 {
    value as f32
}

#[expect(
    clippy::cast_precision_loss,
    reason = "Drawing positions use the same single precision as the rendered coordinates"
)]
pub(super) fn drawing_index(index: usize) -> f32 {
    index as f32
}

fn arc_point(angle: f64, radius: f64) -> [f32; 2] {
    [
        coordinate(0.5 + radius * libm::cos(angle)),
        coordinate(0.5 + radius * libm::sin(angle)),
    ]
}

fn arc_commands(path: &mut Vec<DrawingCommand>, start: f64, end: f64, radius: f64) {
    let segments = libm::ceil((end - start).abs() / FRAC_PI_2);
    let step = (end - start) / segments;
    let tangent = (4.0 / 3.0) * radius * libm::tan(step * 0.25);
    let mut index = 0.0;
    while index < segments {
        let from = start + index * step;
        index += 1.0;
        let to = from + step;
        let [x, y] = arc_point(from, radius);
        let end = arc_point(to, radius);
        path.push(DrawingCommand::Cubic(
            [
                x - coordinate(tangent * libm::sin(from)),
                y + coordinate(tangent * libm::cos(from)),
            ],
            [
                end[0] + coordinate(tangent * libm::sin(to)),
                end[1] - coordinate(tangent * libm::cos(to)),
            ],
            end,
        ));
    }
}

/// The four prices for one candlestick.
#[derive(Clone, Debug)]
pub struct Candle {
    category: ChartCategory,
    open: f64,
    high: f64,
    low: f64,
    close: f64,
}

impl Candle {
    /// Set the prices. Return no value when the open or close is outside the range.
    #[must_use]
    pub fn new(
        name: impl Into<Cow<'static, str>>,
        label: impl Into<HtmlText>,
        open: f64,
        high: f64,
        low: f64,
        close: f64,
    ) -> Option<Self> {
        if ![open, high, low, close]
            .iter()
            .all(|value| value.is_finite())
            || !(low..=high).contains(&open)
            || !(low..=high).contains(&close)
        {
            return None;
        }
        Some(Self {
            category: ChartCategory::new(name, label),
            open,
            high,
            low,
            close,
        })
    }
}

/// A chart with one candlestick for each named period.
#[derive(Clone, Debug)]
pub struct CandlestickChart {
    header: Header,
    width: f32,
    margin: f32,
}

impl CandlestickChart {
    /// Set the chart identifier and readable title.
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>, title: impl Into<HtmlText>) -> Self {
        Self {
            header: Header::new(name, title),
            width: 0.56,
            margin: 0.,
        }
    }

    /// Set the relative body width and the outer margin as fractions of the available space.
    #[must_use]
    pub fn with_spacing(mut self, width: f32, margin: f32) -> Option<Self> {
        if !(0.0..=1.).contains(&width) || width == 0. || !(0.0..0.5).contains(&margin) {
            return None;
        }
        self.width = width;
        self.margin = margin;
        Some(self)
    }

    /// Draw the opening range, closing range and high-to-low wick for each period.
    #[must_use]
    pub fn render(&self, candles: &[Candle]) -> Option<Html> {
        if candles.is_empty() {
            return None;
        }
        let scale = y_scale(candles.iter().flat_map(|candle| [candle.low, candle.high]));
        let count = drawing_index(candles.len());
        let mut marks = Vec::new();
        let mut readings = Vec::new();
        for (index, candle) in candles.iter().enumerate() {
            let interval = (1. - 2. * self.margin) / count;
            let x = self.margin + (drawing_index(index) + 0.5) * interval;
            let half_width = self.width * 0.5 * interval;
            let name = candle.category.name.as_ref();
            let color = if candle.close >= candle.open {
                0x2C79_56FF
            } else {
                0xBC49_3AFF
            };
            marks.push(stroke(
                format!("{name}-wick"),
                color,
                [x, position(scale, candle.high)],
                [x, position(scale, candle.low)],
            ));
            let [open, close] = [position(scale, candle.open), position(scale, candle.close)];
            marks.push(if (open - close).abs() <= f32::EPSILON {
                stroke(
                    name.to_string(),
                    color,
                    [x - half_width, open],
                    [x + half_width, open],
                )
            } else {
                polygon(
                    name.to_string(),
                    color,
                    0.0,
                    &[
                        [x - half_width, open],
                        [x + half_width, open],
                        [x + half_width, close],
                        [x - half_width, close],
                    ],
                )
            });
            readings.push(Reading {
                name: name.to_string(),
                text: vec![
                    candle.category.label.clone(),
                    format!(
                        ": Open {}, High {}, Low {}, Close {}",
                        candle.open, candle.high, candle.low, candle.close
                    )
                    .into(),
                ],
            });
        }
        self.header.render(DrawingFit::Stretch, marks, readings)
    }
}

fn stroke(name: String, color: u32, start: [f32; 2], end: [f32; 2]) -> DrawingMark {
    DrawingMark {
        name,
        color,
        stroke_width: 0.012,
        commands: vec![DrawingCommand::Move(start), DrawingCommand::Line(end)],
    }
}

fn axis_point(index: usize, count: usize, extent: f32) -> f32 {
    let position = drawing_index(index) / drawing_index(count - 1);
    0.04 + position * 0.92 * extent
}

fn y_scale(values: impl Iterator<Item = f64>) -> Option<LinearScale> {
    let (minimum, maximum) = values.fold(
        (f64::INFINITY, f64::NEG_INFINITY),
        |(minimum, maximum), value| (minimum.min(value), maximum.max(value)),
    );
    LinearScale::new(maximum, minimum)
}

fn position(scale: Option<LinearScale>, value: f64) -> f32 {
    let fraction = coordinate(scale.and_then(|scale| scale.fraction(value)).unwrap_or(0.5));
    0.04 + fraction * 0.92
}

fn color(index: usize) -> u32 {
    COLORS[index % COLORS.len()]
}

#[derive(Clone, Debug)]
struct Header {
    name: Cow<'static, str>,
    title: HtmlText,
}

impl Header {
    fn new(name: impl Into<Cow<'static, str>>, title: impl Into<HtmlText>) -> Self {
        Self {
            name: name.into(),
            title: title.into(),
        }
    }

    fn render(
        &self,
        fit: DrawingFit,
        marks: Vec<DrawingMark>,
        readings: Vec<Reading>,
    ) -> Option<Html> {
        let drawing = Drawing { fit, marks };
        if !drawing.is_valid() {
            return None;
        }
        let mut names = BTreeSet::new();
        if readings
            .iter()
            .any(|reading| !names.insert(reading.name.as_str()))
        {
            return None;
        }
        let mut root = Html::view_element(
            "Stack",
            vec![("id".into(), self.name.clone().into())],
            false,
        );
        let mut summary = Html::view_element(
            "Text",
            vec![("id".into(), format!("{}-summary", self.name).into())],
            false,
        );
        set_text(&mut summary, self.title.clone());
        for reading in &readings {
            set_text(&mut summary, ". ".into());
            for text in &reading.text {
                set_text(&mut summary, text.clone());
            }
        }
        root.children.push(summary);
        root.children
            .push(drawing_surface(&self.name, drawing.fit, drawing.marks));
        for reading in readings {
            let mut text =
                Html::view_element("Text", vec![("id".into(), reading.name.into())], false);
            for fragment in reading.text {
                set_text(&mut text, fragment);
            }
            root.children.push(text);
        }
        Some(root)
    }
}

struct Reading {
    name: String,
    text: Vec<HtmlText>,
}

impl Reading {
    fn value(category: &ChartCategory, value: f64) -> Self {
        Self {
            name: category.name.to_string(),
            text: vec![category.label.clone(), format!(": {value}").into()],
        }
    }
}

/// Header arrangement inside a `ChartCard`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ChartCardHeaderLayout {
    /// Stack the heading and period vertically without an outer header row.
    Plain,
    /// Place the heading and optional legend on one row with the period below.
    #[default]
    Split,
    /// Stack the heading and period in one column beside the optional legend.
    Stacked,
}

/// Entrance animation policy for chart drawing surfaces.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ChartEntrance {
    /// Keep resting charts populated at generation zero and animate only after replay.
    #[default]
    OnReplay,
    /// Animate on initial render (generation zero) as well as subsequent replays.
    Always,
    /// Disable entrance animation classes while preserving guide and grid classes.
    Disabled,
}

/// Card container that arranges a rendered chart, summary captions, and accessible readings.
#[derive(Clone, Debug)]
pub struct ChartCard {
    card_id: Cow<'static, str>,
    card_classes: Cow<'static, str>,
    body_classes: Option<Cow<'static, str>>,
    heading_id: Cow<'static, str>,
    title: HtmlText,
    period_id: Cow<'static, str>,
    period: HtmlText,
    period_classes: Cow<'static, str>,
    finding_id: Cow<'static, str>,
    finding: HtmlText,
    finding_icon: Option<Html>,
    note_id: Cow<'static, str>,
    note: HtmlText,
    note_classes: Cow<'static, str>,
    header_layout: ChartCardHeaderLayout,
    header_classes: Option<Cow<'static, str>>,
    header_width: Option<Cow<'static, str>>,
    header_align: Option<Cow<'static, str>>,
    header_title_group_classes: Option<Cow<'static, str>>,
    legend: Option<Html>,
    axis: Option<Html>,
    before_plot: Option<Html>,
    after_plot: Option<Html>,
    before_finding: Option<Html>,
    before_note: Option<Html>,
    edge_spacer_class: Option<Cow<'static, str>>,
    plot_height: Option<Cow<'static, str>>,
    plot_classes: Option<Cow<'static, str>>,
    entrance: Option<ChartEntrance>,
    replay_generation: Option<u64>,
}

impl ChartCard {
    /// Create a chart card with required identifiers and summary captions.
    #[must_use]
    #[expect(
        clippy::too_many_arguments,
        reason = "Card caption slots map directly to required accessible text identifiers"
    )]
    pub fn new(
        card_id: impl Into<Cow<'static, str>>,
        heading_id: impl Into<Cow<'static, str>>,
        title: impl Into<HtmlText>,
        period_id: impl Into<Cow<'static, str>>,
        period: impl Into<HtmlText>,
        finding_id: impl Into<Cow<'static, str>>,
        finding: impl Into<HtmlText>,
        note_id: impl Into<Cow<'static, str>>,
        note: impl Into<HtmlText>,
    ) -> Self {
        Self {
            card_id: card_id.into(),
            card_classes: Cow::Borrowed("chart-card"),
            body_classes: None,
            heading_id: heading_id.into(),
            title: title.into(),
            period_id: period_id.into(),
            period: period.into(),
            period_classes: Cow::Borrowed("chart-card-note"),
            finding_id: finding_id.into(),
            finding: finding.into(),
            finding_icon: None,
            note_id: note_id.into(),
            note: note.into(),
            note_classes: Cow::Borrowed("chart-card-note"),
            header_layout: ChartCardHeaderLayout::Split,
            header_classes: None,
            header_width: None,
            header_align: None,
            header_title_group_classes: None,
            legend: None,
            axis: None,
            before_plot: None,
            after_plot: None,
            before_finding: None,
            before_note: None,
            edge_spacer_class: None,
            plot_height: None,
            plot_classes: None,
            entrance: None,
            replay_generation: None,
        }
    }

    /// Remove the `DrawingSurface` child from a rendered chart and set its height attribute.
    #[must_use]
    pub fn extract_plot(sample: &mut Html, height_pixels: &str) -> Option<Html> {
        let index = sample.children.iter().position(|child| {
            child.tag.as_ref().and_then(|t| t.name()) == Some("DrawingSurface")
        })?;
        let mut drawing = sample.children.remove(index);
        if let Some((_, value)) = drawing
            .attributes
            .iter_mut()
            .find(|(key, _)| key.name() == Some("height"))
        {
            *value = height_pixels.to_owned().into();
        } else {
            drawing
                .attributes
                .push(("height".into(), height_pixels.to_owned().into()));
        }
        Some(drawing)
    }

    /// Read the title fragment from a rendered chart summary node (`*-summary`).
    #[must_use]
    pub fn summary_title(sample: &Html) -> Option<&str> {
        sample
            .children
            .iter()
            .find(|child| {
                child
                    .attributes
                    .iter()
                    .find(|(key, _)| key.name() == Some("id"))
                    .is_some_and(|(_, value)| value.as_ref().ends_with("-summary"))
            })
            .and_then(|summary| summary.children.first())
            .and_then(|child| child.text.as_deref())
    }

    /// Append space-separated utility classes to an `Html` element.
    pub fn append_classes(node: &mut Html, classes: &str) {
        if classes.is_empty() {
            return;
        }
        if let Some((_, current)) = node
            .attributes
            .iter_mut()
            .find(|(name, _)| name.name() == Some("class"))
        {
            *current = format!("{} {classes}", current.as_ref()).into();
        } else {
            node.attributes
                .push(("class".into(), classes.to_owned().into()));
        }
    }

    /// Replace the outer card utility classes.
    #[must_use]
    pub fn with_card_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.card_classes = classes.into();
        self
    }

    /// Append utility classes to the wrapped chart body element.
    #[must_use]
    pub fn with_body_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.body_classes = Some(classes.into());
        self
    }

    /// Choose how the heading, period, and legend are arranged.
    #[must_use]
    pub const fn with_header_layout(mut self, layout: ChartCardHeaderLayout) -> Self {
        self.header_layout = layout;
        self
    }

    /// Set utility classes on the horizontal header row.
    #[must_use]
    pub fn with_header_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.header_classes = Some(classes.into());
        self
    }

    /// Set an explicit width on the horizontal header row.
    #[must_use]
    pub fn with_header_width(mut self, width: impl Into<Cow<'static, str>>) -> Self {
        self.header_width = Some(width.into());
        self
    }

    /// Set cross-axis alignment on the horizontal header row.
    #[must_use]
    pub fn with_header_align(mut self, align: impl Into<Cow<'static, str>>) -> Self {
        self.header_align = Some(align.into());
        self
    }

    /// Set utility classes on the heading/period stack in `Stacked` layout.
    #[must_use]
    pub fn with_header_title_group_classes(
        mut self,
        classes: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.header_title_group_classes = Some(classes.into());
        self
    }

    /// Set utility classes on the period caption text.
    #[must_use]
    pub fn with_period_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.period_classes = classes.into();
        self
    }

    /// Set utility classes on the footer note text.
    #[must_use]
    pub fn with_note_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.note_classes = classes.into();
        self
    }

    /// Attach a legend element to the header row.
    #[must_use]
    pub fn with_legend(mut self, legend: Html) -> Self {
        self.legend = Some(legend);
        self
    }

    /// Attach a custom axis element below the plot.
    #[must_use]
    pub fn with_axis(mut self, axis: Html) -> Self {
        self.axis = Some(axis);
        self
    }

    /// Insert an element immediately before the plot.
    #[must_use]
    pub fn with_before_plot(mut self, element: Html) -> Self {
        self.before_plot = Some(element);
        self
    }

    /// Insert an element immediately after the plot.
    #[must_use]
    pub fn with_after_plot(mut self, element: Html) -> Self {
        self.after_plot = Some(element);
        self
    }

    /// Insert an element immediately before the finding line.
    #[must_use]
    pub fn with_before_finding(mut self, element: Html) -> Self {
        self.before_finding = Some(element);
        self
    }

    /// Insert an element immediately before the footer note.
    #[must_use]
    pub fn with_before_note(mut self, element: Html) -> Self {
        self.before_note = Some(element);
        self
    }

    /// Place an icon beside the finding text.
    #[must_use]
    pub fn with_finding_icon(mut self, icon: Html) -> Self {
        self.finding_icon = Some(icon);
        self
    }

    /// Insert empty spacer stacks with `class` before and after the wrapped body children.
    #[must_use]
    pub fn with_edge_spacer_class(mut self, class: impl Into<Cow<'static, str>>) -> Self {
        self.edge_spacer_class = Some(class.into());
        self
    }

    /// Set the height attribute applied when extracting the chart drawing surface.
    #[must_use]
    pub fn with_plot_height(mut self, height_pixels: impl Into<Cow<'static, str>>) -> Self {
        self.plot_height = Some(height_pixels.into());
        self
    }

    /// Append utility classes to the extracted chart drawing surface.
    #[must_use]
    pub fn with_plot_classes(mut self, classes: impl Into<Cow<'static, str>>) -> Self {
        self.plot_classes = Some(classes.into());
        self
    }

    /// Set the entrance animation policy applied when rendering the card.
    #[must_use]
    pub const fn with_entrance(mut self, entrance: ChartEntrance) -> Self {
        self.entrance = Some(entrance);
        self
    }

    /// Set the replay generation applied when rendering the card with entrance animation.
    #[must_use]
    pub const fn with_replay_generation(mut self, generation: u64) -> Self {
        self.replay_generation = Some(generation);
        self
    }

    /// Extract the `DrawingSurface` from `sample`, apply plot height/classes, and render the card.
    #[must_use]
    pub fn render_chart(self, sample: Html) -> Option<Html> {
        self.render_chart_with_plot(sample, |plot| plot)
    }

    /// Extract the `DrawingSurface` from `sample`, pass it through `wrap_plot`, and render the card.
    #[must_use]
    pub fn render_chart_with_plot(
        mut self,
        mut sample: Html,
        wrap_plot: impl FnOnce(Html) -> Html,
    ) -> Option<Html> {
        let height = self.plot_height.take().unwrap_or(Cow::Borrowed("240"));
        let mut plot = Self::extract_plot(&mut sample, &height)?;
        if let Some(classes) = self.plot_classes.take() {
            Self::append_classes(&mut plot, &classes);
        }
        let entrance = self.entrance.take();
        let generation = self.replay_generation.take();
        let mut card = self.render(sample, wrap_plot(plot));
        if entrance.is_some() || generation.is_some() {
            ChartReplayState::with_generation(generation.unwrap_or(0))
                .with_entrance(entrance.unwrap_or_default())
                .animate(&mut card);
        }
        Some(card)
    }

    /// Wrap the chart body, captions, and readings inside a card container.
    #[must_use]
    pub fn render(mut self, mut sample: Html, plot: Html) -> Html {
        let readings = core::mem::take(&mut sample.children);
        let mut children = self.render_header();
        if let Some(before) = self.before_plot {
            children.push(before);
        }
        children.push(plot);
        if let Some(after) = self.after_plot {
            children.push(after);
        }
        if let Some(axis) = self.axis {
            children.push(axis);
        }
        if let Some(before) = self.before_finding {
            children.push(before);
        }
        children.push(render_finding(
            self.finding_id,
            self.finding,
            self.finding_icon,
        ));
        if let Some(before) = self.before_note {
            children.push(before);
        }
        let mut note = Html::view_element(
            "Text",
            vec![
                ("id".into(), self.note_id.into()),
                ("class".into(), self.note_classes.into()),
            ],
            false,
        );
        set_text(&mut note, self.note);
        children.push(note);

        let mut readings_stack = Html::view_element(
            "Stack",
            vec![("class".into(), "chart-readings".into())],
            false,
        );
        readings_stack.children = readings;
        children.push(readings_stack);

        if let Some(spacer_class) = self.edge_spacer_class {
            let edge =
                Html::view_element("Stack", vec![("class".into(), spacer_class.into())], false);
            children.insert(0, edge.clone());
            children.push(edge);
        }
        sample.children = children;
        if let Some(body_classes) = self.body_classes {
            Self::append_classes(&mut sample, &body_classes);
        }

        let mut card = Html::view_element(
            "Stack",
            vec![
                ("id".into(), self.card_id.into()),
                ("class".into(), self.card_classes.into()),
            ],
            false,
        );
        card.children.push(sample);
        card
    }

    fn render_header(&mut self) -> Vec<Html> {
        let mut heading = Html::view_element(
            "Text",
            vec![
                ("id".into(), core::mem::take(&mut self.heading_id).into()),
                ("class".into(), "chart-card-title".into()),
            ],
            false,
        );
        set_text(&mut heading, core::mem::replace(&mut self.title, "".into()));

        let mut period = Html::view_element(
            "Text",
            vec![
                ("id".into(), core::mem::take(&mut self.period_id).into()),
                (
                    "class".into(),
                    core::mem::take(&mut self.period_classes).into(),
                ),
            ],
            false,
        );
        set_text(&mut period, core::mem::replace(&mut self.period, "".into()));

        let mut row_attrs = || {
            let mut attrs = vec![("axis".into(), "horizontal".into())];
            if let Some(width) = self.header_width.take() {
                attrs.push(("width".into(), width.into()));
            }
            if let Some(align) = self.header_align.take() {
                attrs.push(("align".into(), align.into()));
            }
            if let Some(classes) = self.header_classes.take() {
                attrs.push(("class".into(), classes.into()));
            }
            attrs
        };

        match self.header_layout {
            ChartCardHeaderLayout::Plain => vec![heading, period],
            ChartCardHeaderLayout::Split => {
                let mut header_row = Html::view_element("Stack", row_attrs(), false);
                header_row.children.push(heading);
                if let Some(legend) = self.legend.take() {
                    header_row.children.push(legend);
                }
                vec![header_row, period]
            }
            ChartCardHeaderLayout::Stacked => {
                let mut title_attrs = Vec::new();
                if let Some(classes) = self.header_title_group_classes.take() {
                    title_attrs.push(("class".into(), classes.into()));
                }
                let mut title_group = Html::view_element("Stack", title_attrs, false);
                title_group.children.push(heading);
                title_group.children.push(period);

                let mut header_row = Html::view_element("Stack", row_attrs(), false);
                header_row.children.push(title_group);
                if let Some(legend) = self.legend.take() {
                    header_row.children.push(legend);
                }
                vec![header_row]
            }
        }
    }
}

fn render_finding(
    finding_id: Cow<'static, str>,
    finding_text: HtmlText,
    finding_icon: Option<Html>,
) -> Html {
    let mut finding = Html::view_element(
        "Text",
        vec![
            ("id".into(), finding_id.into()),
            ("class".into(), "chart-card-finding".into()),
        ],
        false,
    );
    set_text(&mut finding, finding_text);
    let Some(icon) = finding_icon else {
        return finding;
    };
    let mut finding_row = Html::view_element(
        "Stack",
        vec![
            ("axis".into(), "horizontal".into()),
            ("spacing".into(), "6".into()),
            ("align".into(), "center".into()),
        ],
        false,
    );
    finding_row.children.push(finding);
    finding_row.children.push(icon);
    finding_row
}

/// Replay generation state and animation class helper for chart drawings.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ChartReplayState {
    generation: u64,
    entrance: ChartEntrance,
}

impl ChartReplayState {
    /// Start at replay generation zero with on-replay entrance animation.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            generation: 0,
            entrance: ChartEntrance::OnReplay,
        }
    }

    /// Construct replay state at a specific generation with on-replay entrance animation.
    #[must_use]
    pub const fn with_generation(generation: u64) -> Self {
        Self {
            generation,
            entrance: ChartEntrance::OnReplay,
        }
    }

    /// Select the entrance animation policy for this replay state.
    #[must_use]
    pub const fn with_entrance(mut self, entrance: ChartEntrance) -> Self {
        self.entrance = entrance;
        self
    }

    /// Return the configured entrance animation policy.
    #[must_use]
    pub const fn entrance(self) -> ChartEntrance {
        self.entrance
    }

    /// Return true when entrance animation classes should be emitted for this generation.
    #[must_use]
    pub const fn should_animate_entrance(self) -> bool {
        match self.entrance {
            ChartEntrance::OnReplay => self.generation > 0,
            ChartEntrance::Always => true,
            ChartEntrance::Disabled => false,
        }
    }

    /// Return the current replay generation.
    #[must_use]
    pub const fn generation(self) -> u64 {
        self.generation
    }

    /// Advance to the next replay generation and return it.
    pub const fn replay(&mut self) -> u64 {
        self.generation = self.generation.wrapping_add(1);
        self.generation
    }

    /// Reset the replay generation back to zero.
    pub const fn reset(&mut self) {
        self.generation = 0;
    }

    /// Render a chart replay toolbar containing the supplied button, icon, and label.
    #[must_use]
    pub fn render_toolbar(
        button: Button,
        icon_id: impl Into<Cow<'static, str>>,
        icon_source: impl Into<HtmlText>,
        label_id: impl Into<Cow<'static, str>>,
        label: HtmlText,
    ) -> Html {
        let mut icon = crate::components::visuals::Icon::new(icon_id, "")
            .with_utility_classes("decorative-icon icon-tint chart-action-ink")
            .render(icon_source);
        icon.attributes.extend([
            ("width".into(), "14".into()),
            ("height".into(), "14".into()),
        ]);
        let mut label_node = Html::view_element(
            "Text",
            vec![
                ("id".into(), label_id.into().into()),
                ("class".into(), "chart-action-ink".into()),
            ],
            false,
        );
        set_text(&mut label_node, label);
        let mut face = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("spacing".into(), "4".into()),
                ("align".into(), "center".into()),
            ],
            false,
        );
        face.children.extend([icon, label_node]);

        let rendered = button
            .with_utility_classes("center-face chart-action")
            .render_with_content(face, true);
        let mut toolbar = Html::view_element(
            "Stack",
            vec![
                ("axis".into(), "horizontal".into()),
                ("id".into(), "chart-toolbar".into()),
                ("class".into(), "chart-toolbar".into()),
            ],
            false,
        );
        toolbar.children.push(rendered);
        toolbar
    }

    /// Apply replay animation, guide, and grid classes recursively across `tree`.
    pub fn animate(&self, tree: &mut Html) {
        let generation = self.generation;
        let animate_entrance = self.should_animate_entrance();
        if tree
            .attributes
            .iter()
            .any(|(k, _)| k.name() == Some("drawing"))
        {
            let id = tree
                .attributes
                .iter()
                .find(|(k, _)| k.name() == Some("id"))
                .map_or("", |(_, v)| v.as_ref());
            let stacked = id == "chart-stacked-plot";
            let classes = replay_drawing_classes(id, generation, animate_entrance);
            ChartCard::append_classes(tree, &classes);
            if stacked {
                return;
            }
        }
        if animate_entrance {
            if let Some((_, classes)) = tree
                .attributes
                .iter_mut()
                .find(|(key, _)| key.name() == Some("class"))
            {
                if classes
                    .as_ref()
                    .split_ascii_whitespace()
                    .any(|class| class.starts_with("draw-with-"))
                {
                    *classes = format!("{} draw-cycle-{generation}", classes.as_ref()).into();
                }
            }
        }
        for child in &mut tree.children {
            self.animate(child);
        }
    }
}

fn replay_drawing_classes(id: &str, generation: u64, animate_entrance: bool) -> String {
    let kind = match id.trim_start_matches("chart-").trim_end_matches("-plot") {
        "stacked" => return String::from("session-grid"),
        id if id.starts_with("pie") => "sweep",
        id if id.starts_with("radar") => "radial",
        "bar"
        | "bar-regions"
        | "bar-negative"
        | "bar-rounded"
        | "bar-bottom"
        | "bar-gradient-bottom"
        | "bar-gradient-per-bar"
        | "bar-gradient-diagonal" => "bottom",
        "bar-top" | "bar-gradient-top" => "top",
        "bar-left" | "bar-gradient-left" => "left",
        "bar-right" | "bar-gradient-right" => "right",
        _ => "reveal",
    };
    let guide = match id {
        "chart-bar-negative-plot" => " column-guide series-guide mark-color-value",
        "chart-flows-plot" | "chart-flows-2024-plot" => " flow-guide",
        "chart-area-plot" | "chart-area-linear-plot" => {
            " shared-x-guide series-guide point-guides month-line-grid area-outline"
        }
        "chart-area-gradient-plot" => {
            " shared-x-guide series-guide area-fade month-line-grid area-outline"
        }
        "chart-area-stacked-plot" | "chart-area-in-progress-plot" => {
            " shared-x-guide area-fade visitor-grid"
        }
        "chart-line-plot" | "chart-line-linear-plot" | "chart-line-step-after-plot" => {
            " shared-x-guide series-guide point-guides month-line-grid"
        }
        "chart-line-dots-plot" => {
            " shared-x-guide series-guide point-guides month-line-grid deploy-dots"
        }
        name if name.starts_with("chart-candles") => " shared-x-guide",
        "chart-bar-regions-plot" | "chart-bar-top-plot" | "chart-bar-bottom-plot" => {
            " column-guide series-guide"
        }
        "chart-bar-left-plot" | "chart-bar-right-plot" => " row-guide series-guide",
        "chart-bar-plot" => " revenue-bars column-guide series-guide",
        "chart-bar-rounded-plot" => " signup-bars column-guide series-guide",
        "chart-bar-gradient-top-plot" | "chart-bar-gradient-bottom-plot" => {
            " shade-across column-guide series-guide"
        }
        "chart-bar-gradient-left-plot" | "chart-bar-gradient-right-plot" => {
            " shade-down row-guide series-guide"
        }
        "chart-bar-gradient-per-bar-plot" => " shade-round column-guide series-guide",
        "chart-bar-gradient-diagonal-plot" => " shade-diagonal column-guide series-guide",
        _ if kind == "radial" => " spoke-guide",
        _ => "",
    };
    let grid = match id {
        "chart-bar-negative-plot" => " bar-grid cash-axis-grid",
        "chart-bar-regions-plot"
        | "chart-bar-bottom-plot"
        | "chart-bar-gradient-bottom-plot"
        | "chart-bar-gradient-diagonal-plot"
        | "chart-bar-gradient-per-bar-plot" => " bar-grid",
        "chart-bar-top-plot" | "chart-bar-gradient-top-plot" => " bar-grid start-axis-grid",
        "chart-bar-left-plot" | "chart-bar-gradient-left-plot" => {
            " bar-grid vertical-grid start-axis-grid"
        }
        "chart-bar-right-plot" | "chart-bar-gradient-right-plot" => " bar-grid vertical-grid",
        name if name.starts_with("chart-candles") => " session-grid",
        _ => "",
    };
    if animate_entrance {
        format!("draw-{kind} draw-cycle-{generation}{guide}{grid}")
    } else {
        format!("{guide}{grid}").trim_start().to_owned()
    }
}
