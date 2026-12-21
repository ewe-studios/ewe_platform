//! Compare card positions and chart geometry against the sample contract.
use super::{assert_in_view, GallerySteps};
use crate::chart::protocol::{
    AnnualReport, ChartGeometry, Example, Flow, IncomeItem, Mark, Position,
};
pub(super) type Radar = (Vec<Position>, Vec<Position>);
const GROUPS: &[&[Example]] = &[
    &[Example::StackedArea],
    &[
        Example::Pie,
        Example::Donut,
        Example::PaddedDonut,
        Example::PieWithLabels,
    ],
    &[
        Example::Radar,
        Example::TwoWeekRadar,
        Example::RadarWithDots,
        Example::RadarWithLines,
    ],
    &[
        Example::Bar,
        Example::SignedBar,
        Example::StackedBar,
        Example::RoundedBar,
        Example::BarFromBottom,
        Example::BarFromTop,
        Example::BarFromLeft,
        Example::BarFromRight,
        Example::NegativeBar,
        Example::GradientBarFromBottom,
        Example::GradientBarFromTop,
        Example::GradientBarFromLeft,
        Example::GradientBarFromRight,
        Example::PerBarGradient,
        Example::DiagonalGradient,
    ],
    &[
        Example::SmoothLine,
        Example::StraightLine,
        Example::SteppedLine,
        Example::LineWithDots,
    ],
    &[
        Example::SmoothArea,
        Example::LinearArea,
        Example::GradientArea,
        Example::PartialArea,
    ],
    &[
        Example::Candles,
        Example::NarrowCandles,
        Example::WideCandles,
        Example::InsetCandles,
    ],
    &[
        Example::Annual(AnnualReport::Year2025),
        Example::Annual(AnnualReport::Year2024),
    ],
];

impl<D: ChartGeometry> GallerySteps<D> {
    pub(in crate::chart) fn when_i_resize_the_gallery(&mut self, width: f32) {
        self.gallery.change_width(width);
    }
    pub(in crate::chart) fn then_each_group_contains_its_cards_in_order(&mut self) {
        let mut previous = None;
        for &group in GROUPS {
            for &example in group {
                let card = self
                    .gallery
                    .card_position(group[0], example)
                    .unwrap_or_else(|| panic!("Missing card {example:?}"));
                assert!(card.height > 0. && card.width > 0., "{example:?}");
                assert!(
                    card.top >= card.group_top && card.bottom <= card.group_bottom,
                    "{example:?}"
                );
                let position = (card.top, card.left);
                assert!(
                    previous.is_none_or(|last| last < position),
                    "Order of {example:?}"
                );
                previous = Some(position);
            }
        }
    }
    fn points(&mut self, example: Example, mark: Mark) -> Vec<Position> {
        self.gallery
            .shape(example, mark)
            .unwrap_or_else(|| panic!("Missing {example:?} {mark:?}"))
    }
    pub(in crate::chart) fn then_signed_bars_share_zero(&mut self) {
        let positive = self.points(Example::SignedBar, Mark::Positive);
        let negative = self.points(Example::SignedBar, Mark::Adjustment);
        assert_eq!(positive[0].x.to_bits(), negative[0].x.to_bits());
        assert!(positive[1].x > positive[0].x && negative[1].x < negative[0].x);
    }
    fn radar_series(&mut self) -> Radar {
        (
            self.points(Example::TwoWeekRadar, Mark::ThisWeek),
            self.points(Example::TwoWeekRadar, Mark::LastWeek),
        )
    }
    pub(in crate::chart) fn given_i_see_two_distinct_weeks(&mut self) {
        let weeks = self.radar_series();
        assert_ne!(weeks.0, weeks.1);
        self.radar = Some(weeks);
    }
    pub(in crate::chart) fn then_both_weeks_are_unchanged(&mut self) {
        let actual = self.radar_series();
        assert_eq!(self.radar.as_ref(), Some(&actual));
    }
    pub(in crate::chart) fn when_i_view_the_report(&mut self, report: AnnualReport) {
        assert_in_view(self.gallery.scroll_to_chart(Example::Annual(report)));
    }
    pub(in crate::chart) fn then_each_income_node_and_flow_has_area(
        &mut self,
        report: AnnualReport,
    ) {
        for item in IncomeItem::ALL {
            let rect = self.points(Example::Annual(report), Mark::Node(report, item));
            assert_eq!(rect.len(), 4, "{item:?}");
            assert!(rect[2].x > rect[0].x && rect[2].y > rect[0].y, "{item:?}");
        }
        for flow in Flow::ALL {
            let ribbon = self.points(Example::Annual(report), Mark::Ribbon(report, flow));
            assert!(ribbon.len() >= 4, "{flow:?}");
        }
    }
    pub(in crate::chart) fn then_styles_have_distinct_shapes(&mut self) {
        let mut points = |example, mark| {
            assert_in_view(self.gallery.scroll_to_chart(example));
            self.points(example, mark)
        };
        let pie = points(Example::Pie, Mark::Slice);
        let ring = points(Example::Donut, Mark::Slice);
        assert!(ring.len() > pie.len());
        assert_ne!(ring[0], points(Example::PaddedDonut, Mark::Slice)[0]);
        assert!(points(Example::PieWithLabels, Mark::Leader).len() >= 2);
        assert!(points(Example::Radar, Mark::Fill).len() >= 3);
        assert!(points(Example::RadarWithDots, Mark::CurrentMonday).len() > 4);
        assert_eq!(points(Example::RadarWithLines, Mark::Current).len(), 3);
        assert!(points(Example::RoundedBar, Mark::Monday).len() > 4);
        for (plain, gradient, vertical, positive) in [
            (Example::BarFromTop, Example::GradientBarFromTop, true, true),
            (
                Example::BarFromBottom,
                Example::GradientBarFromBottom,
                true,
                false,
            ),
            (
                Example::BarFromLeft,
                Example::GradientBarFromLeft,
                false,
                true,
            ),
            (
                Example::BarFromRight,
                Example::GradientBarFromRight,
                false,
                false,
            ),
        ] {
            for name in [plain, gradient] {
                let bar = points(name, Mark::Monday);
                assert_eq!(
                    if vertical {
                        bar[2].y > bar[0].y
                    } else {
                        bar[2].x > bar[0].x
                    },
                    positive,
                    "{name:?}"
                );
            }
            assert!(points(gradient, Mark::MondayBand).len() >= 3);
        }
        assert!(
            points(Example::NegativeBar, Mark::Tuesday)[1].x
                < points(Example::NegativeBar, Mark::Tuesday)[0].x
        );
        assert!(points(Example::PerBarGradient, Mark::TuesdayBand).len() >= 3);
        let diagonal = points(Example::DiagonalGradient, Mark::MondayBand);
        assert!(diagonal
            .windows(2)
            .any(|p| p[0].x.to_bits() != p[1].x.to_bits() && p[0].y.to_bits() != p[1].y.to_bits()));
        let straight = points(Example::StraightLine, Mark::Series);
        assert!(points(Example::SmoothLine, Mark::Series).len() > straight.len());
        let stepped = points(Example::SteppedLine, Mark::Series);
        assert_eq!(stepped[0].y.to_bits(), stepped[1].y.to_bits());
        assert_eq!(stepped[1].x.to_bits(), stepped[2].x.to_bits());
        assert!(points(Example::LineWithDots, Mark::SeriesMonday).len() > 4);
        assert!(
            points(Example::SmoothArea, Mark::Series).len()
                > points(Example::LinearArea, Mark::Series).len()
        );
        assert!(points(Example::GradientArea, Mark::SeriesBand).len() >= 3);
        assert!(
            points(Example::PartialArea, Mark::Series)
                .iter()
                .map(|p| p.x)
                .reduce(f32::max)
                < points(Example::LinearArea, Mark::Series)
                    .iter()
                    .map(|p| p.x)
                    .reduce(f32::max)
        );
        let mut candle_width = |case: Example| {
            let p = points(case, Mark::Monday);
            p[1].x - p[0].x
        };
        let normal = candle_width(Example::Candles);
        assert!(candle_width(Example::NarrowCandles) < normal);
        assert!(candle_width(Example::WideCandles) > normal);
        assert!(
            points(Example::InsetCandles, Mark::Wick)[0].x
                > points(Example::Candles, Mark::Wick)[0].x
        );

        assert!(self
            .gallery
            .shape(Example::RadarWithLines, Mark::Fill)
            .is_none());
    }
}
