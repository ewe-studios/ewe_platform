//! Measure plot marks relative to the chart origin.
use super::{flow_name, node_name, plot_name, px, size, Example, SimulatedChart};
use crate::chart::protocol::{
    AnnualReport, Bars, Card, ChartGeometry, Direction, Flow, IncomeItem, Profiles, Report, Signed,
    Styles,
};
use crate::chart::protocol::{
    AreaStyle, GalleryWidth, Layout, LineStyle, Outline, PieStyle, RadarStyle,
};
use crate::simulated_chart::example_name;
#[derive(Debug, Clone, Copy)]
enum Mark {
    Slice,
    Leader,
    Fill,
    AlphaPerformance,
    January,
    June,
    Series,
    SeriesJanuary,
    FirstSession,
    Wick,
    FirstSolid,
    Alpha,
    Beta,
    Node(AnnualReport, IncomeItem),
    Ribbon(AnnualReport, Flow),
}
#[derive(Debug, PartialEq)]
pub(super) struct Position {
    pub x: f32,
    pub y: f32,
}
fn mark_name(example: Example, mark: Mark) -> String {
    let suffix = match mark {
        Mark::Slice | Mark::FirstSolid | Mark::FirstSession => "0",
        Mark::Leader => "0-leader",
        Mark::Fill if matches!(example, Example::RadarWithLines) => "beta-fill",
        Mark::Fill => "alpha-fill",
        Mark::AlphaPerformance => "alpha-0",
        Mark::January => "jan",
        Mark::June => "jun",
        Mark::Series => "series",
        Mark::SeriesJanuary => "series-jan",
        Mark::Wick => "0-wick",
        Mark::Alpha => "alpha",
        Mark::Beta => "beta",

        Mark::Node(report, item) => return node_name(report, item),
        Mark::Ribbon(report, flow) => return flow_name(report, flow),
    };
    format!("chart-{}-{suffix}", example_name(example))
}
impl SimulatedChart {
    fn measure_rows(&mut self, cards: &mut [Card]) -> Result<f32, String> {
        let main = self
            .host
            .named_bounds("panel-detail-main")
            .ok_or("Missing panel")?;
        for row in cards.chunk_by_mut(|a, b| a.top.total_cmp(&b.top).is_eq()) {
            let first = row.first().ok_or("Missing first card")?;
            let last = row.last().ok_or("Missing last card")?;
            let insets = (
                first.left - f32::from(main.left()),
                f32::from(main.right()) - last.left - last.width,
            );
            let width = first.width;
            let count = row.len();
            let mut right = None;
            for card in row {
                card.row_size = count;
                card.insets = insets;
                card.width_delta = (card.width - width).abs();
                card.horizontal_gap = right.map(|edge: f32| card.left - edge);
                right = Some(card.left + card.width);
            }
        }
        Ok(main.size.width.into())
    }
    fn change_width(&mut self, width: f32) {
        self.host.resize(size(px(width), px(760.)));
    }
    fn shape(&mut self, example: Example, mark: Mark) -> Option<Vec<Position>> {
        let plot = plot_name(example);
        let origin = self.host.named_bounds(&plot)?.origin;
        let points = self
            .host
            .plot_mark_points(&plot, &mark_name(example, mark))?;
        Some(
            points
                .into_iter()
                .map(|p| {
                    let delta = p - origin;
                    Position {
                        x: delta.x.into(),
                        y: delta.y.into(),
                    }
                })
                .collect(),
        )
    }
}

pub(super) fn direction(delta: f32, vertical: bool) -> Direction {
    match (delta.partial_cmp(&0.), vertical) {
        (Some(std::cmp::Ordering::Greater), true) => Direction::Down,
        (Some(std::cmp::Ordering::Less), true) => Direction::Up,
        (Some(std::cmp::Ordering::Greater), false) => Direction::Right,
        (Some(std::cmp::Ordering::Less), false) => Direction::Left,
        _ => Direction::Flat,
    }
}
impl SimulatedChart {
    fn trace(&mut self, example: Example, mark: Mark) -> Result<Vec<Position>, String> {
        self.shape(example, mark)
            .ok_or_else(|| format!("Missing {example:?} {mark:?}"))
    }
    pub(super) fn signed_bars(&mut self) -> Result<Signed, String> {
        use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};
        let plot = "gallery-chart-signed-plot";
        let viewport = self
            .host
            .named_bounds("component-results-scroll")
            .ok_or("Missing gallery viewport")?;
        let bounds = self
            .host
            .named_bounds(plot)
            .ok_or("Missing visits preview")?;
        self.host.scroll_event(ScrollEvent {
            position: viewport.center(),
            delta: ScrollDelta::Pixels(point(px(0.), viewport.center().y - bounds.center().y)),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        self.host.redraw();
        let visible = self
            .host
            .named_bounds(plot)
            .is_some_and(|b| viewport.contains(&b.center()) && !b.is_empty());
        let plus = self
            .host
            .plot_mark_points(plot, "gallery-chart-monday")
            .ok_or("Missing Monday")?;
        let minus = self
            .host
            .plot_mark_points(plot, "gallery-chart-adjustment")
            .ok_or("Missing adjustment")?;
        let ([a, b, ..], [c, d, ..]) = (plus.as_slice(), minus.as_slice()) else {
            return Err("Incomplete signed bars".into());
        };
        Ok(Signed {
            visible,
            adjustment: self.host.named_text("gallery-chart-adjustment"),
            common_origin: a.x == c.x,
            positive: f32::from(b.x).total_cmp(&a.x.into()),
            correction: f32::from(d.x).total_cmp(&c.x.into()),
        })
    }
    pub(super) fn product_comparison(&mut self) -> Result<Profiles, String> {
        let plot = Example::TwoWeekRadar;
        let visible = self.reveal_plot(plot)?;
        let series = |line: Vec<Position>| line.into_iter().map(|p| (p.x, p.y)).collect();
        Ok(Profiles {
            visible,
            summary: self.summary(plot),
            alpha: series(self.trace(plot, Mark::Alpha)?),
            beta: series(self.trace(plot, Mark::Beta)?),
        })
    }
}
fn identify(name: &str, suffix: &str) -> Option<Example> {
    let key = name.strip_prefix("chart-")?.strip_suffix(suffix)?;
    [
        Example::SmoothArea,
        Example::GradientArea,
        Example::PartialArea,
        Example::LinearArea,
        Example::StackedArea,
        Example::Bar,
        Example::BarFromBottom,
        Example::GradientBarFromBottom,
        Example::DiagonalGradient,
        Example::GradientBarFromLeft,
        Example::PerBarGradient,
        Example::GradientBarFromRight,
        Example::GradientBarFromTop,
        Example::BarFromLeft,
        Example::NegativeBar,
        Example::BarFromRight,
        Example::RoundedBar,
        Example::BarFromTop,
        Example::Candles,
        Example::NarrowCandles,
        Example::InsetCandles,
        Example::WideCandles,
        Example::Annual(AnnualReport::Year2025),
        Example::Annual(AnnualReport::Year2024),
        Example::SmoothLine,
        Example::LineWithDots,
        Example::StraightLine,
        Example::SteppedLine,
        Example::Pie,
        Example::Donut,
        Example::PieWithLabels,
        Example::PaddedDonut,
        Example::Radar,
        Example::RadarWithDots,
        Example::RadarWithLines,
        Example::TwoWeekRadar,
        Example::RegionalBars,
        Example::StackedBar,
    ]
    .into_iter()
    .find(|item| example_name(*item) == key)
}
impl ChartGeometry for SimulatedChart {
    fn cash_colors(
        &mut self,
        toggle_theme: bool,
    ) -> Result<crate::chart::protocol::CashColors, String> {
        self.compare_sign_colors(toggle_theme)
    }
    fn compare_cash_flow(
        &mut self,
        widths: [u16; 2],
        toggle_theme: bool,
    ) -> Result<Vec<[crate::chart::protocol::CashPlot; 2]>, String> {
        self.cash_flow(widths, toggle_theme)
    }

    fn arrange_cards(&mut self, width: GalleryWidth) -> Result<Layout, String> {
        match width {
            GalleryWidth::Reference => self.change_width(1320.),
            GalleryWidth::Compact => self.change_width(640.),
            GalleryWidth::Kit => self.host.resize(size(px(1141.), px(1399.))),
            GalleryWidth::Panel(width) => {
                let main = self
                    .host
                    .named_bounds("panel-detail-main")
                    .ok_or("Missing panel")?;
                self.change_width(f32::from(width) + f32::from(main.left()));
            }
        }
        let mut groups = Vec::new();
        let mut rows = Vec::new();
        for (name, parent) in self.host.displayed_descendants("panel-detail-scroll") {
            if !name.starts_with("chart-") {
                continue;
            }
            if name.ends_with("-group") {
                groups.push(identify(&name, "-group"));
                continue;
            }
            let Some(id) = name.strip_suffix("-card") else {
                continue;
            };
            let bounds = self
                .host
                .named_bounds(&name)
                .ok_or_else(|| format!("Unmeasured card {name}"))?;
            let within_group = self.host.named_bounds(&parent).is_some_and(|group| {
                bounds.top() >= group.top() && bounds.bottom() <= group.bottom()
            });
            let visible_area = self
                .host
                .named_bounds(&format!("{id}-plot"))
                .is_some_and(|plot| !plot.is_empty());
            let plot_inside = self
                .host
                .named_bounds(&format!("{id}-plot"))
                .is_some_and(|plot| {
                    bounds.contains(&plot.origin)
                        && plot.right() <= bounds.right()
                        && plot.bottom() <= bounds.bottom()
                });
            let card = Card {
                height: bounds.size.height.into(),
                width: bounds.size.width.into(),
                left: bounds.left().into(),
                top: bounds.top().into(),
                plot_inside,
                row_size: 0,
                horizontal_gap: None,
                insets: (0., 0.),
                width_delta: 0.,
                example: identify(&name, "-card"),
                group: identify(&parent, "-group"),
                visible_area,
                within_group,
                place: 0,
            };
            rows.push((bounds.top(), bounds.left(), card));
        }
        rows.sort_by(|(ay, ax, _), (by, bx, _)| ay.cmp(by).then(ax.cmp(bx)));
        let mut previous = None;
        let mut cards = Vec::new();
        let mut place = 0;
        for (top, left, mut card) in rows {
            if previous != Some((top, left)) {
                place = cards.len();
            }
            card.place = place;
            cards.push(card);
            previous = Some((top, left));
        }
        let panel_width = self.measure_rows(&mut cards)?;
        Ok(Layout {
            panel_width,
            groups,
            cards,
        })
    }
    fn view_report(&mut self, year: AnnualReport) -> Result<Report, String> {
        let chart = Example::Annual(year);
        let visible = self.reveal_plot(chart)?;
        let mut items = Vec::new();
        let mut flows = Vec::new();
        for item in IncomeItem::ALL {
            let node = self.trace(chart, Mark::Node(year, item))?;
            let first = node.first().ok_or("Empty income node")?;
            let opposite = node.get(2).ok_or("Incomplete income node")?;
            items.push((
                item,
                Outline {
                    corners: node.len(),
                    across: opposite.x - first.x,
                    down: opposite.y - first.y,
                },
            ));
        }
        for flow in Flow::ALL {
            let band = self.trace(chart, Mark::Ribbon(year, flow))?;
            flows.push((flow, band.len()));
        }
        Ok(Report {
            year,
            visible,
            items,
            flows,
        })
    }
    fn browse_styles(&mut self) -> Result<Styles, String> {
        let mut clipped = Vec::new();
        let mut inspect = |example, mark| {
            if !self.reveal_plot(example)? {
                clipped.push(example);
            }
            self.trace(example, mark)
        };
        let pie = inspect(Example::Pie, Mark::Slice)?;
        let ring = inspect(Example::Donut, Mark::Slice)?;
        let spaced = inspect(Example::PaddedDonut, Mark::Slice)?;
        let pie = PieStyle {
            pie_detail: pie.len(),
            ring_detail: ring.len(),
            gap_visible: ring.first().ok_or("Missing ring")?
                != spaced.first().ok_or("Missing padded slice")?,
            leader_detail: inspect(Example::PieWithLabels, Mark::Leader)?.len(),
        };
        let mut radar = RadarStyle {
            fill_corners: inspect(Example::Radar, Mark::Fill)?.len(),
            dot_detail: inspect(Example::RadarWithDots, Mark::AlphaPerformance)?.len(),
            line_corners: inspect(Example::RadarWithLines, Mark::Beta)?.len(),
            line_filled: false,
        };
        let rounded_detail = inspect(Example::RoundedBar, Mark::January)?.len();
        let bars = bar_styles(&mut inspect)?;
        let negative = match inspect(Example::NegativeBar, Mark::June)?.as_slice() {
            [a, b, ..] => direction(b.y - a.y, true),
            _ => Direction::Flat,
        };
        let gradient_corners = inspect(Example::PerBarGradient, Mark::FirstSolid)?.len();
        let line = LineStyle {
            curved_detail: inspect(Example::SmoothLine, Mark::Series)?.len(),
            straight_detail: inspect(Example::StraightLine, Mark::Series)?.len(),
            stepped: matches!(inspect(Example::SteppedLine,Mark::Series)?.as_slice(),[a,b,c,..] if a.y.to_bits()==b.y.to_bits()&&b.x.to_bits()==c.x.to_bits()),
            dot_detail: inspect(Example::LineWithDots, Mark::SeriesJanuary)?.len(),
        };
        let linear = inspect(Example::LinearArea, Mark::Series)?;
        let extent = |shape: &[Position]| {
            shape
                .iter()
                .map(|p| p.x)
                .reduce(f32::max)
                .ok_or("Missing area extent")
        };
        let area = AreaStyle {
            curved_detail: inspect(Example::SmoothArea, Mark::Series)?.len(),
            linear_detail: linear.len(),
            gradient_corners: inspect(Example::GradientArea, Mark::Series)?.len(),
            partial_extent: extent(&inspect(Example::PartialArea, Mark::Series)?)?,
            linear_extent: extent(&linear)?,
        };
        let mut candle = |case| match inspect(case, Mark::FirstSession)?.as_slice() {
            [a, b, ..] => Ok::<_, String>(b.x - a.x),
            _ => Err("Incomplete candle".into()),
        };
        let normal = candle(Example::Candles)?;
        let narrow = candle(Example::NarrowCandles)?.total_cmp(&normal);
        let wide = candle(Example::WideCandles)?.total_cmp(&normal);
        let mut wick = |case| {
            inspect(case, Mark::Wick)?
                .first()
                .map(|p| p.x)
                .ok_or_else(|| String::from("Missing wick"))
        };
        let normal_wick = wick(Example::Candles)?;
        let sparse_wick = wick(Example::InsetCandles)?;
        let width = |example| {
            self.host
                .named_bounds(&plot_name(example))
                .map(|b| f32::from(b.size.width))
                .ok_or("Missing candle plot")
        };
        let wick_centers = [
            normal_wick / width(Example::Candles)?,
            sparse_wick / width(Example::InsetCandles)?,
        ];
        let diagonal = self.first_angle(Example::DiagonalGradient)?;
        radar.line_filled = self.shape(Example::RadarWithLines, Mark::Fill).is_some();
        Ok(Styles {
            clipped,
            pie,
            radar,
            rounded_detail,
            bars,
            negative,
            gradient_corners,
            diagonal,
            line,
            area,
            narrow,
            wide,
            wick_centers,
        })
    }
}

fn bar_styles(
    inspect: &mut impl FnMut(Example, Mark) -> Result<Vec<Position>, String>,
) -> Result<[Bars; 4], String> {
    let bars = [
        (Example::BarFromTop, Example::GradientBarFromTop, true),
        (Example::BarFromBottom, Example::GradientBarFromBottom, true),
        (Example::BarFromLeft, Example::GradientBarFromLeft, false),
        (Example::BarFromRight, Example::GradientBarFromRight, false),
    ]
    .map(|(plain, shaded, vertical)| {
        let heading = |bar: Vec<Position>| {
            let [a, _, b, ..] = bar.as_slice() else {
                return Direction::Flat;
            };
            direction(if vertical { b.y - a.y } else { b.x - a.x }, vertical)
        };
        Ok::<_, String>(Bars {
            plain: heading(inspect(plain, Mark::FirstSolid)?),
            shaded: heading(inspect(shaded, Mark::FirstSolid)?),
            band_corners: inspect(shaded, Mark::FirstSolid)?.len(),
        })
    });
    let [a, b, c, d] = bars;
    Ok([a?, b?, c?, d?])
}
