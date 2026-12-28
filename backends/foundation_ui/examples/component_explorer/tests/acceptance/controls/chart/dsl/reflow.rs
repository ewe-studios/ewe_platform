//! Compare every card with its reading at the wider size.
use super::GallerySteps;
use crate::chart::protocol::{AnnualReport, Detail, Example, LabelSet, PageSize, Reflow};

fn check_labels(card: &LabelSet) {
    assert!(
        card.text_gap >= -0.5,
        "Overlapping caption on {:?} by {} points",
        card.example,
        -card.text_gap
    );
    assert!(card.plot_height > 0.);
    for kind in [
        Detail::Heading,
        Detail::Period,
        Detail::Finding,
        Detail::Note,
    ] {
        assert_eq!(
            card.labels
                .iter()
                .filter(|entry| entry.kind == kind)
                .count(),
            1,
            "{kind:?} {card:?}"
        );
    }
    for entry in &card.labels {
        assert!(
            entry.width > 0. && entry.height > 0. && entry.clearance >= -0.5,
            "{:?} {entry:?}",
            card.example
        );
        if entry.kind != Detail::Swatch {
            assert!(
                entry.text.as_ref().is_some_and(|s| !s.is_empty()),
                "{:?} {entry:?}",
                card.example
            );
        }
    }
    let labels = |kind| {
        card.labels
            .iter()
            .filter(|entry| entry.kind == kind)
            .filter_map(|entry| entry.text.as_deref())
            .collect::<Vec<_>>()
    };
    if card.example == Some(Example::GradientArea) {
        let arrow = card
            .comparison_arrow
            .as_ref()
            .expect("Read the comparison arrow");
        assert!(
            arrow.right_inset >= 0.
                && (arrow.gap - 6.).abs() <= 0.5
                && (arrow.left_inset + arrow.right_inset < 34.
                    || (arrow.left_inset - 17.).abs() <= 0.5)
                && arrow.size.iter().all(|n| (*n - 16.).abs() <= 0.5),
            "{arrow:?}"
        );
    }
    if card.example == Some(Example::RegionalBars) {
        let gap = card
            .regional_keys
            .as_ref()
            .expect("Read the regional keys")
            .plot_gap;
        assert!(
            gap >= 0.,
            "Regional legend crosses the plot by {} points",
            -gap
        );
    }
    if card.example == Some(Example::StackedBar) {
        assert_eq!(
            labels(Detail::Tick),
            ["Apr 1", "Apr 2", "Apr 3", "Apr 4", "Apr 5", "Apr 6", "Apr 7", "Apr 8"]
        );
        assert_eq!(
            labels(Detail::Key),
            ["Desktop", "Mobile", "Tablet", "Watch"]
        );
    }
    if card.example == Some(Example::RegionalBars) {
        assert_eq!(
            labels(Detail::Key),
            ["N. America", "Europe", "APAC", "LatAm", "Middle East"]
        );
    }
    if card.example == Some(Example::Annual(AnnualReport::Year2024)) {
        assert_eq!(labels(Detail::Heading), ["TSLA Income Statement"]);
        assert_eq!(labels(Detail::Period), ["FY 2024"]);
    }
}

fn check_time_frame(card: &LabelSet) {
    let (plot_top, plot_height) = match card.example {
        Some(Example::StackedArea | Example::PartialArea) => (72., 234.),
        Some(
            Example::SmoothLine
            | Example::StraightLine
            | Example::SteppedLine
            | Example::LineWithDots
            | Example::SmoothArea
            | Example::LinearArea
            | Example::GradientArea,
        ) => (65., 240.),
        _ => return,
    };
    for (part, actual, target) in [
        ("plot top", card.plot_top, plot_top),
        ("plot height", card.plot_height, plot_height),
        ("footer", card.footer_tops[0], 339.),
        ("note", card.footer_tops[1], 362.),
    ] {
        assert!(
            (actual - target).abs() <= 0.5,
            "{:?} {part} at {actual}, expected {target}",
            card.example,
        );
    }
}

fn all_text_fits(label: &crate::chart::protocol::ChartLabel) -> bool {
    if label.kind == Detail::Swatch {
        return true;
    }
    let Some(lines) = &label.fit else {
        return false;
    };
    label.text.as_ref() == Some(&lines.rendered)
        && lines.font_size > 0.
        && lines
            .font
            .as_ref()
            .is_none_or(|(family, weight)| !family.is_empty() && *weight > 0.)
        && lines.painted <= lines.available + 0.5
        && lines.painted <= label.width + 0.5
        && lines.lines_height <= label.height + 0.5
}
impl<D: Reflow> GallerySteps<D> {
    pub(in crate::chart) fn when_i_read_a_wide_gallery(&mut self) {
        let (cards, labels) = self
            .gallery
            .read_page(PageSize::Wide)
            .expect("Read the wide page");
        self.wide_page = Some((cards, labels));
    }
    fn narrow_page(&mut self, size: PageSize) {
        let (cards, labels) = self
            .gallery
            .read_page(size)
            .expect("Read the narrower page");
        self.cards = Some(cards);
        self.narrow_labels = labels;
    }
    pub(in crate::chart) fn when_i_resize_to_the_reference(&mut self) {
        self.narrow_page(PageSize::Reference);
    }
    pub(in crate::chart) fn then_the_plots_retain_the_reference_heights(&self) {
        for set in &self.narrow_labels {
            if let Some(keys) = &set.regional_keys {
                assert_eq!(keys.rows, [3, 2], "{keys:?}");
                assert!((keys.heading_gap - 40.).abs() <= 3., "{keys:?}");
            }
            if matches!(set.example, Some(Example::Annual(_))) {
                assert!(
                    (set.plot_top - 70.).abs() <= 0.5,
                    "Annual plot starts at {}, expected 70",
                    set.plot_top
                );
                for (top, target) in set.footer_tops.into_iter().zip([338., 361.]) {
                    assert!(
                        (top - target).abs() <= 0.5,
                        "Annual footer starts at {top}, expected {target}"
                    );
                }
            }
            let expected = match set.example.expect("Identify the displayed chart") {
                Example::Pie | Example::Donut | Example::PieWithLabels | Example::PaddedDonut => {
                    200.
                }
                Example::Radar | Example::RadarWithDots => 232.,
                Example::RadarWithLines | Example::TwoWeekRadar => 204.,
                Example::Bar | Example::RoundedBar | Example::Annual(_) => 264.,
                Example::StackedArea | Example::PartialArea => 234.,
                Example::NegativeBar => 212.,
                Example::StackedBar => 220.,
                Example::RegionalBars
                | Example::BarFromBottom
                | Example::BarFromTop
                | Example::GradientBarFromTop
                | Example::GradientBarFromBottom
                | Example::DiagonalGradient
                | Example::PerBarGradient => 210.,
                _ => 240.,
            };
            assert!(
                (set.plot_height - expected).abs() <= 0.5,
                "{:?} plot height {} expected {expected}",
                set.example,
                set.plot_height
            );
        }
    }
    pub(in crate::chart) fn when_i_narrow_the_page_to_pairs(&mut self) {
        self.narrow_page(PageSize::Paired);
    }
    pub(in crate::chart) fn when_i_narrow_to_a_single_column(&mut self) {
        self.narrow_page(PageSize::Single);
    }
    pub(in crate::chart) fn then_i_still_read_every_device_date(&self) {
        let stack = self
            .narrow_labels
            .iter()
            .find(|card| card.example == Some(Example::StackedBar))
            .expect("Find Visitors by Device");
        let dates = stack
            .labels
            .iter()
            .filter(|entry| entry.kind == Detail::Tick)
            .filter_map(|entry| entry.text.as_deref())
            .collect::<Vec<_>>();
        assert_eq!(
            dates,
            ["Apr 1", "Apr 2", "Apr 3", "Apr 4", "Apr 5", "Apr 6", "Apr 7", "Apr 8"]
        );
    }
    pub(in crate::chart) fn then_the_legends_and_dates_remain_inside_their_cards(&self) {
        let (wide, before) = self.wide_page.as_ref().expect("Read the wide page");
        let after = &self.narrow_labels;
        if (self.cards.as_ref().expect("Read the page").panel_width - 608.).abs() < 0.5 {
            let keys = after
                .iter()
                .find_map(|card| card.regional_keys.as_ref())
                .expect("Read the regional keys");
            assert_eq!(keys.rows, [3, 2], "{keys:?}");
            assert!(keys.period_gap >= 0., "{keys:?}");
        }
        assert_eq!(wide.cards.iter().map(|card| card.row_size).max(), Some(4));
        assert_eq!(before.len(), 38);
        assert_eq!(after.len(), before.len());
        for (first, current) in before.iter().zip(after) {
            assert_eq!(current.example, first.example);
            check_labels(first);
            check_labels(current);
            check_time_frame(first);
            check_time_frame(current);
            assert_eq!(
                current.labels.len(),
                first.labels.len(),
                "{:?}",
                first.example
            );
            for (original, label) in first.labels.iter().zip(&current.labels) {
                assert_eq!(original.kind, label.kind, "{:?}", first.example);
                assert_eq!(original.text, label.text, "{:?}", first.example);
            }
        }
    }
    pub(in crate::chart) fn then_all_lines_fit_their_labels(&self) {
        let (_, before) = self.wide_page.as_ref().expect("Read the wide page");
        let mut missing = Vec::new();
        for card in before.iter().chain(&self.narrow_labels) {
            for label in &card.labels {
                if !all_text_fits(label) {
                    missing.push(format!("{:?} {label:?}", card.example));
                }
            }
        }
        assert_eq!(missing, [] as [String; 0]);
    }
    pub(in crate::chart) fn when_i_read_the_final_income_statement(&mut self) {
        self.when_i_view_the_report(AnnualReport::Year2024);
    }
    pub(in crate::chart) fn then_the_final_income_statement_is_complete(&self) {
        self.then_each_income_node_and_flow_has_area(AnnualReport::Year2024);
    }
}

impl<D: Reflow> GallerySteps<D> {
    pub(in crate::chart) fn when_i_resize_just_above_the_pair_threshold(&mut self) {
        self.narrow_page(PageSize::AbovePair);
    }

    pub(in crate::chart) fn then_the_gallery_has_the_requested_width(&self, size: PageSize) {
        let actual = self
            .cards
            .as_ref()
            .expect("Read the gallery size")
            .panel_width;
        let expected = match size {
            PageSize::Single => 607.,
            PageSize::Paired => 608.,
            PageSize::AbovePair => 609.,
            PageSize::Reference => 886.,
            PageSize::Wide => 1200.,
        };
        assert!(
            (actual - expected).abs() < 0.5,
            "Panel width {actual}, expected {expected}"
        );
    }
    pub(in crate::chart) fn then_the_months_are_separate_and_unbroken(&self) {
        let mut defects = Vec::new();
        let mut rows = 0;
        for card in &self.narrow_labels {
            let expected: &[&str] = match card.example {
                Some(Example::Bar) => &["Jan", "Mar", "May", "Aug", "Oct", "Dec"],
                Some(Example::SmoothLine) => &["Jan", "May", "Aug", "Dec"],
                Some(
                    Example::StraightLine
                    | Example::SteppedLine
                    | Example::LineWithDots
                    | Example::SmoothArea
                    | Example::LinearArea
                    | Example::GradientArea,
                ) => &[
                    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov",
                    "Dec",
                ],
                _ => continue,
            };
            rows += 1;
            let ticks: Vec<_> = card
                .labels
                .iter()
                .filter(|label| label.kind == Detail::Tick)
                .collect();
            assert_eq!(ticks.len(), expected.len(), "{:?}", card.example);
            for (i, (tick, month)) in ticks.iter().zip(expected).enumerate() {
                let text = tick.fit.as_ref().expect("Read each month label");
                assert_eq!(text.rendered, *month);
                if text.line_count != 1
                    || !all_text_fits(tick)
                    || (i > 0 && tick.tick_gap.is_none_or(|gap| gap < 1.))
                {
                    defects.push(format!(
                        "{:?} {month} lines {} gap {:?} width {} available {}",
                        card.example, text.line_count, tick.tick_gap, text.painted, text.available
                    ));
                }
            }
        }
        assert_eq!(rows, 8);
        assert!(defects.is_empty(), "{defects:?}");
    }
}
