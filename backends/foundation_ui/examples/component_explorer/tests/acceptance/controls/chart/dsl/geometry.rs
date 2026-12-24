//! Compare the gallery with the agreed grouping and style examples.
use super::GallerySteps;
use crate::chart::protocol::GalleryWidth;
use crate::chart::protocol::{AnnualReport, ChartGeometry, Direction, Example};
use std::cmp::Ordering;
pub(super) const GROUPS: &[&[Example]] = &[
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
        Example::RegionalBars,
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
    pub(in crate::chart) fn when_i_resize_the_gallery(&mut self, width: GalleryWidth) {
        self.cards = Some(
            self.gallery
                .arrange_cards(width)
                .expect("Measure chart groups"),
        );
    }
    pub(in crate::chart) fn then_each_group_contains_its_cards_in_order(&self) {
        let layout = self.cards.as_ref().expect("Resize the gallery");
        assert!(
            layout
                .groups
                .iter()
                .copied()
                .eq(GROUPS.iter().map(|g| g.first().copied())),
            "Group order {:?}",
            layout.groups
        );
        let expected = GROUPS
            .iter()
            .flat_map(|g| g.iter().map(|item| (g.first().copied(), Some(*item))));
        assert!(
            layout
                .cards
                .iter()
                .map(|c| (c.group, c.example))
                .eq(expected),
            "Card order {:?}",
            layout.cards
        );
        for (place, card) in layout.cards.iter().enumerate() {
            assert!(card.visible_area && card.within_group, "{card:?}");
            assert_eq!(card.place, place, "Two cards at one location {card:?}");
        }
    }
    pub(in crate::chart) fn then_cards_fit_the_reference(&self) {
        let cards = &self.cards.as_ref().expect("Open the Kit layout").cards;
        for (i, left, top, width) in [
            (0, 271., 192., 854.),
            (1, 271., 608., 419.),
            (2, 706., 608., 419.),
            (3, 271., 1024., 419.),
        ] {
            let card = &cards[i];
            assert!(
                (card.left - left).abs() <= 2.
                    && (card.top - top).abs() <= 2.
                    && (card.width - width).abs() <= 2.,
                "{card:?}"
            );
        }
    }
    pub(in crate::chart) fn then_every_card_fits_its_row(&self, columns: usize) {
        self.then_each_group_contains_its_cards_in_order();
        let cards = &self.cards.as_ref().expect("Measure rows").cards;
        for (card, row_size) in cards.iter().zip(
            GROUPS
                .iter()
                .flat_map(|group| group.chunks(columns))
                .flat_map(|row| std::iter::repeat_n(row.len(), row.len())),
        ) {
            assert!(
                (card.height - 400.).abs() < 1. && card.plot_inside,
                "{card:?}"
            );
            assert_eq!(card.row_size, row_size, "{card:?}");
            assert!(card.width_delta <= 1., "{card:?}");
            assert!(
                (card.insets.0 - 16.).abs() <= 0.1 && (card.insets.1 - 16.).abs() <= 0.1,
                "{card:?}"
            );
            if let Some(gap) = card.horizontal_gap {
                assert!((gap - 16.).abs() <= 1., "{card:?}");
            }
        }
    }
    pub(in crate::chart) fn then_signed_bars_share_zero(&self) {
        let signed = self.signed.as_ref().expect("View signed bars");
        assert!(signed.visible && signed.common_origin);
        assert_eq!(signed.positive, Ordering::Greater);
        assert_eq!(signed.correction, Ordering::Less);
    }
    pub(in crate::chart) fn then_both_profiles_are_unchanged(&self) {
        assert_eq!(self.profiles.len(), 3);
        let original = &self.profiles[0];
        assert_ne!(original.alpha, original.beta);
        for comparison in &self.profiles {
            assert!(comparison.visible);
            assert_eq!(comparison.alpha, original.alpha);
            assert_eq!(comparison.beta, original.beta);
        }
    }
    pub(in crate::chart) fn when_i_view_the_report(&mut self, year: AnnualReport) {
        self.report = Some(
            self.gallery
                .view_report(year)
                .expect("Read income statement"),
        );
    }
    pub(in crate::chart) fn then_each_income_node_and_flow_has_area(&self, year: AnnualReport) {
        let report = self.report.as_ref().expect("Open the annual report");
        assert_eq!(report.year, year);
        assert!(report.visible);
        assert_eq!(report.items.len(), 13);
        assert_eq!(report.flows.len(), 12);
        for (item, outline) in &report.items {
            assert_eq!(outline.corners, 4, "{item:?}");
            assert!(outline.across > 0. && outline.down > 0., "{item:?}");
        }
        for (flow, detail) in &report.flows {
            assert!(*detail >= 4, "{flow:?}");
        }
    }
    pub(in crate::chart) fn when_i_browse_the_chart_styles(&mut self) {
        self.styles = Some(self.gallery.browse_styles().expect("View chart styles"));
    }
    pub(in crate::chart) fn then_styles_have_distinct_shapes(&self) {
        let styles = self.styles.as_ref().expect("Browse the styles");
        assert!(
            styles.clipped.is_empty(),
            "Clipped cards {:?}",
            styles.clipped
        );
        assert!(styles.pie.ring_detail > styles.pie.pie_detail);
        assert!(styles.pie.gap_visible && styles.pie.leader_detail >= 2);
        assert!(styles.radar.fill_corners == 6 && styles.radar.dot_detail > 4);
        assert_eq!(styles.radar.line_corners, 6);
        assert!(!styles.radar.line_filled);
        assert!(styles.rounded_detail > 4);
        assert!(styles.gradient_corners >= 3);
        assert_eq!(styles.diagonal, Some(45.));
        assert!(styles.line.curved_detail > styles.line.straight_detail);
        assert!(styles.line.stepped && styles.line.dot_detail > 4);
        assert!(styles.area.curved_detail > styles.area.linear_detail);
        assert!(styles.area.gradient_corners >= 3);
        assert!(styles.area.partial_extent < styles.area.linear_extent);
        for (bars, expected) in styles.bars.iter().zip([
            Direction::Down,
            Direction::Up,
            Direction::Right,
            Direction::Left,
        ]) {
            assert_eq!(bars.plain, expected);
            assert_eq!(bars.shaded, expected);
            assert!(bars.band_corners >= 3);
        }
        assert_eq!(styles.negative, Direction::Down);
        assert_eq!(styles.narrow, Ordering::Less);
        assert_eq!(styles.wide, Ordering::Greater);
        let [daily, sparse] = styles.wick_centers;
        for center in [daily, sparse] {
            assert!(
                (center - 0.5 / 40.).abs() < 0.0001,
                "First wick at {center}"
            );
        }
        assert!(
            (daily - sparse).abs() < 0.0001,
            "Wick positions {daily} and {sparse}"
        );
    }
}
