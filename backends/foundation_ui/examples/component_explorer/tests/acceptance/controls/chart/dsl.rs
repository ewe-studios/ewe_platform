//! Read chart guides, compare values and restore the visits example.

use super::protocol::{
    AnnualReport, ChartPanel, Example, Flow, GuideKey, IncomeItem, Input, MonthlyReading,
};

use super::protocol::{Guide, Layout, Preview, Profiles, Report, Signed, Styles};

mod captions;
mod cash_flow;
mod ribbons;
impl<D: ChartPanel> GallerySteps<D> {
    fn point_to_column(&mut self, reading: MonthlyReading) {
        self.tip = Some(
            self.gallery
                .point_to_column(reading)
                .expect("Point inside the monthly column"),
        );
    }
    pub(super) fn when_i_point_to_january_signups(&mut self) {
        self.point_to_column(MonthlyReading::JanuarySignups);
    }
    pub(super) fn then_i_read_january_signups(&self) {
        self.check_tooltip("Jan\nSignups 437");
    }
    pub(super) fn when_i_point_to_january_revenue(&mut self) {
        self.point_to_column(MonthlyReading::JanuaryRevenue);
    }
    pub(super) fn when_i_point_to_january_net(&mut self) {
        self.point_to_column(MonthlyReading::JanuaryNet);
    }
    pub(super) fn when_i_point_to_june_net(&mut self) {
        self.point_to_column(MonthlyReading::JuneNet);
    }

    fn check_tooltip(&self, expected: &str) {
        let observed = self.tip.as_ref().expect("Read the tooltip");
        assert_eq!(observed.text.as_deref(), Some(expected));
    }
    pub(super) fn then_i_read_january_revenue(&self) {
        self.check_tooltip("Jan\nRevenue 38400");
    }
    pub(super) fn then_i_read_january_surplus(&self) {
        self.check_tooltip("Jan 2025\nNet $9.0K");
    }
    pub(super) fn then_i_read_june_deficit(&self) {
        self.check_tooltip("Jun 2025\nNet -$900");
    }

    pub(super) fn when_i_point_to_automotive(&mut self, report: AnnualReport) {
        self.tip = Some(
            self.gallery
                .point_to_income(report, IncomeItem::Automotive)
                .expect("Point to the Automotive node"),
        );
    }

    pub(super) fn then_i_read_the_automotive_amount(&self, report: AnnualReport) {
        let expected = match report {
            AnnualReport::Year2025 => "Automotive $82.06B",
            AnnualReport::Year2024 => "Automotive\n$87.60B",
        };
        self.check_tooltip(expected);
    }

    pub(super) fn when_i_focus_the_chart(&mut self, example: Example) {
        self.visible = Some(self.gallery.prepare_guide(example).expect("Focus chart"));
        self.focus = Some(example);
    }
    pub(super) fn then_the_chart_is_visible(&self) {
        assert_eq!(self.visible, Some(true));
    }
    fn navigate(&mut self, key: GuideKey) {
        let example = self.focus.expect("Focus a chart");
        self.reading = Some(self.gallery.navigate(example, key));
    }
    fn reading(&self) -> &Guide {
        self.reading.as_ref().expect("Read a chart guide")
    }
    pub(super) fn when_i_read_the_first_guide(&mut self) {
        self.navigate(GuideKey::Home);
        self.first = self.reading().label.clone();
    }
    pub(super) fn then_the_first_guide_has_a_label(&self) {
        assert!(self.first.is_some());
    }
    pub(super) fn when_i_dismiss_the_first_guide(&mut self, example: Example) {
        let evidence = self
            .gallery
            .dismiss_first_mark(example)
            .expect("Dismiss the first guide");
        self.focus = Some(example);
        self.first.clone_from(&evidence.first);
        self.dismissal = Some(evidence);
    }
    pub(super) fn then_the_first_guide_disappears(&self) {
        let evidence = self.dismissal.as_ref().expect("Dismiss the guide");
        assert!(evidence.visible);
        self.then_the_first_guide_has_a_label();
        assert_eq!(evidence.after_escape, None);
    }

    pub(super) fn when_i_press_home(&mut self) {
        self.navigate(GuideKey::Home);
    }

    pub(super) fn when_i_press_right(&mut self) {
        self.navigate(GuideKey::Right);
    }

    pub(super) fn when_i_press_escape(&mut self) {
        self.navigate(GuideKey::Escape);
    }

    pub(super) fn when_i_hover_over_the_first_mark(&mut self) {
        self.reading = Some(
            self.gallery
                .revisit_first_mark(self.focus.expect("Focus a chart"))
                .expect("Hover over first guide"),
        );
    }

    pub(super) fn then_the_first_guide_is_in_the_summary_and_accessible_text(
        &self,
        example: Example,
    ) {
        assert_eq!(self.focus, Some(example));
        let result = self.reading();
        let label = result.label.as_deref().expect("Read the first guide");
        let summary = result.summary.as_deref().expect("Read the chart summary");
        let accessible = result
            .accessible
            .as_deref()
            .expect("Read accessible chart text");
        assert!(summary.contains(label), "{example:?} {label}");
        assert!(accessible.contains(label), "{example:?} {label}");
        if matches!(
            example,
            Example::Candles
                | Example::NarrowCandles
                | Example::WideCandles
                | Example::InsetCandles
        ) {
            assert!(
                summary.contains("Jun 2: Open $181.36, High $185.18, Low $180.87, Close $184.10")
            );
        }
    }

    pub(super) fn then_the_first_guide_changes(&self, example: Example) {
        let next = self.reading().label.as_deref().expect("Read next guide");
        assert_ne!(Some(next), self.first.as_deref(), "{example:?}");
    }

    pub(super) fn then_the_guide_is_clear(&self, example: Example) {
        assert_eq!(self.reading().label, None, "{example:?}");
    }

    pub(super) fn then_the_first_guide_returns(&self, example: Example) {
        assert_eq!(self.reading().label, self.first, "{example:?}");
    }

    pub(super) fn when_i_scroll_to_the_signed_chart(&mut self) {
        let signed = self.gallery.view_signed_bars().expect("View signed bars");
        self.signed = Some(signed);
    }

    pub(super) fn then_the_adjustment_reads_minus_three(&self) {
        assert!(self.signed.as_ref().expect("View signed bars").visible);
        assert_eq!(
            self.signed
                .as_ref()
                .expect("View adjustment")
                .adjustment
                .as_deref(),
            Some("Adjustment: -3")
        );
    }

    pub(super) fn when_i_scroll_to_the_product_comparison(&mut self) {
        let profiles = self.gallery.compare_profiles().expect("View both profiles");
        self.profiles.push(profiles);
    }

    pub(super) fn then_the_radar_summary_names_both_profiles(&self) {
        assert!(self.profiles.last().expect("View both profiles").visible);
        let summary = self
            .profiles
            .last()
            .expect("View radar")
            .summary
            .as_deref()
            .expect("Read the two-product radar summary");
        assert!(summary.contains("Alpha") && summary.contains("Beta"));
    }

    pub(super) fn then_the_report_shows_its_period_revenue_and_income_items(
        &self,
        report: AnnualReport,
    ) {
        let period = match report {
            AnnualReport::Year2025 => "2025 Annual (FY 2025)",
            AnnualReport::Year2024 => "2024 Annual (FY 2024)",
        };
        self.then_the_guide_matches_the_next_flow(report, Flow::AutomotiveRevenue);
        let reading = self.reading();
        let summary = reading.summary.as_deref().expect("Read the annual summary");
        assert!(summary.contains(period), "{report:?} {summary}");
        assert_eq!(reading.incomes.len(), IncomeItem::ALL.len());
        for (item, label) in &reading.incomes {
            let label = label
                .as_deref()
                .unwrap_or_else(|| panic!("Read {report:?} {item:?}"));
            assert!(summary.contains(label), "{report:?} {item:?} {label}");
        }
    }
    pub(super) fn when_i_read_the_previous_revenue_flow(
        &mut self,
        report: AnnualReport,
        next: Flow,
    ) {
        let previous = next.offset().checked_sub(1).expect("Read a later flow");
        self.when_i_read_the_annual_flow(report, Flow::ALL[previous]);
    }

    pub(super) fn when_i_read_the_final_revenue_flow(&mut self, report: AnnualReport) {
        self.when_i_read_the_annual_flow(report, Flow::ExpensesToOther);
    }

    fn when_i_read_the_annual_flow(&mut self, report: AnnualReport, flow: Flow) {
        let (visible, first, guide) = self
            .gallery
            .read_flow(report, flow)
            .expect("Read a revenue flow");
        self.visible = Some(visible);
        self.focus = Some(Example::Annual(report));
        self.first = first;
        self.reading = Some(guide);
    }
    pub(super) fn then_the_previous_flow_is_shown(&self, report: AnnualReport, next: Flow) {
        let previous = next.offset().checked_sub(1).expect("Read a later flow");
        self.then_the_guide_matches_the_next_flow(report, Flow::ALL[previous]);
    }
    pub(super) fn then_the_guide_matches_the_next_flow(&self, report: AnnualReport, flow: Flow) {
        let expected = expected_flow(report, flow);
        assert_eq!(
            self.reading().label.as_deref(),
            Some(expected),
            "{report:?} {flow:?}"
        );
        assert_eq!(
            self.reading()
                .flows
                .iter()
                .find(|(name, _)| *name == flow)
                .and_then(|(_, text)| text.as_deref()),
            Some(expected),
            "{report:?} {flow:?}"
        );
    }

    pub(super) fn then_the_guide_reads_automotive(&self, report: AnnualReport) {
        assert_eq!(
            self.reading().label.as_deref(),
            Some("Automotive"),
            "{report:?}"
        );
    }
}

pub(crate) struct GallerySteps<D> {
    gallery: D,
    readings: Vec<super::protocol::hover::RadarTip>,
    bands: Vec<super::protocol::bar_motion::BarTrace>,
    markers: Vec<super::protocol::hover::HoverTrace>,
    revisited: Vec<(Example, super::protocol::FirstMark, Guide)>,
    boundary: [Option<String>; 3],
    monthly: Option<super::protocol::MonthlyCard>,
    solid: Option<super::protocol::SolidCard>,
    prices: Option<super::protocol::Prices>,
    channel_move: Option<super::protocol::ChannelMove>,
    sector_motion: Vec<super::protocol::sector_motion::SectorVisit>,
    round: Option<super::protocol::RoundCard>,
    initial_dark: Option<bool>,
    daily: Option<super::protocol::DailyVisits>,
    visitor_guide: Option<super::protocol::VisitorGuide>,
    family: Option<(Example, super::protocol::FamilyPlayback)>,
    grids: Vec<super::protocol::GridReading>,
    playback: Option<replay::Playback>,
    opening: Option<super::protocol::Opening>,
    result: Option<String>,
    visible: Option<bool>,
    dismissal: Option<super::protocol::FirstMark>,
    candle_labels: Vec<super::protocol::CandleLabel>,
    first: Option<String>,
    focus: Option<Example>,
    reading: Option<Guide>,
    cards: Option<Layout>,
    wide_page: Option<(Layout, Vec<super::protocol::LabelSet>)>,
    narrow_labels: Vec<super::protocol::LabelSet>,
    traffic: Option<super::protocol::TrafficTransition>,
    introduction: Option<super::protocol::Introduction>,
    columns: Option<super::protocol::Columns>,
    walk: Option<super::protocol::RowWalk>,
    measured_columns: Vec<super::protocol::ColumnReading>,
    downloads: Option<super::protocol::DownloadMoves>,
    styles: Option<Styles>,
    report: Option<Report>,
    profiles: Vec<Profiles>,
    grid_palettes: Option<[super::protocol::GridPalette; 2]>,
    radar: Option<super::protocol::RadarCard>,
    cash_colors: Vec<super::protocol::CashColors>,
    cash_flow: Vec<Vec<[super::protocol::CashPlot; 2]>>,
    signed: Option<Signed>,
    statements: Vec<super::protocol::IncomePage>,
    account_readings: Vec<super::protocol::PaintedTooltip>,
    original_flows: Option<super::protocol::FlowReading>,
    traced_flows: Option<super::protocol::FlowReading>,
    daily_devices: Vec<super::protocol::DeviceStack>,
    device: Option<super::protocol::DeviceReading>,
    legends: Vec<super::protocol::DeviceLegend>,
    tip: Option<super::protocol::PaintedTooltip>,
    pair: Option<super::protocol::AnnualPair>,
    captions: Option<[super::protocol::ChartCaptions; 2]>,
    preview: Option<Preview>,
}

impl<D: super::protocol::ChartGallery> GallerySteps<D> {
    pub(crate) fn new(gallery: D) -> Self {
        Self {
            gallery,
            readings: Vec::new(),
            bands: Vec::new(),
            markers: Vec::new(),
            revisited: Vec::new(),
            boundary: Default::default(),
            monthly: None,
            solid: None,
            channel_move: None,
            sector_motion: Vec::new(),
            round: None,
            prices: None,
            daily: None,
            initial_dark: None,
            visitor_guide: None,
            family: None,
            grids: Vec::new(),
            playback: None,
            opening: None,
            result: None,
            visible: None,
            dismissal: None,
            candle_labels: Vec::new(),
            first: None,
            focus: None,
            reading: None,
            cards: None,
            wide_page: None,
            narrow_labels: Vec::new(),
            traffic: None,
            introduction: None,
            columns: None,
            walk: None,
            measured_columns: Vec::new(),
            downloads: None,
            styles: None,
            report: None,
            profiles: Vec::new(),
            radar: None,
            grid_palettes: None,
            cash_colors: Vec::new(),
            cash_flow: Vec::new(),
            signed: None,
            statements: Vec::new(),
            account_readings: Vec::new(),
            original_flows: None,
            traced_flows: None,
            daily_devices: Vec::new(),
            device: None,
            legends: Vec::new(),
            tip: None,
            pair: None,
            captions: None,
            preview: None,
        }
    }

    pub(super) fn given_i_find_chart_in_the_component_gallery(&mut self) {
        self.result = self
            .gallery
            .search_components("chart")
            .expect("Search for Chart");
    }
    pub(super) fn then_i_found_chart(&self) {
        assert_eq!(self.result.as_deref(), Some("Chart"));
    }
    pub(super) fn then_chart_opens(&self) {
        self.then_i_found_chart();
        let opened = self.opening.as_ref().expect("Read the opened panel");
        assert_eq!(opened.title.as_deref(), Some("Chart"));
    }

    pub(super) fn when_i_open_chart(&mut self) {
        self.opening = Some(
            self.gallery
                .open_chart()
                .expect("Open Chart from the visible sidebar"),
        );
    }

    pub(super) fn then_the_series_share_a_baseline(&self) {
        let opened = self.opening.as_ref().expect("Open Chart first");
        let comparison = opened.baseline.as_ref().expect("Read both visitor areas");
        assert!(comparison.equal_lengths);
        assert!(comparison.greatest_deviation < 0.01);
        assert!(comparison.first_mobile_height > 0.);
        assert!(
            (comparison.first_desktop_height - 2. * comparison.first_mobile_height).abs() < 0.1
        );
    }
    pub(super) fn then_the_detail_has_no_preview_controls(&self) {
        let opened = self.opening.as_ref().expect("Open Chart first");
        assert!(!opened.update_present, "Detail contains the Tuesday update");
        assert!(!opened.reset_present, "Detail contains Reset");
    }

    pub(super) fn when_i_read_the_preview(&mut self) {
        self.record_preview();
    }
    pub(super) fn when_i_reset_the_preview(&mut self) {
        self.gallery
            .reset_preview()
            .expect("Reset the chart preview");
        self.record_preview();
    }

    pub(super) fn when_i_return_to_the_gallery(&mut self) {
        self.gallery
            .return_to_gallery()
            .expect("Go back to the gallery");
        self.record_preview();
    }

    pub(super) fn when_i_update_the_preview(&mut self, input: Input) {
        self.gallery
            .change_preview(input)
            .expect("Activate preview");
        self.record_preview();
    }

    fn record_preview(&mut self) {
        self.preview = Some(self.gallery.preview().expect("Read preview"));
    }
    pub(super) fn then_preview_tuesday_reads(&self, visits: u32) {
        let preview = self.preview.as_ref().expect("Read preview");
        let expected = format!("Tuesday: {visits}");
        assert_eq!(preview.tuesday.as_ref(), Some(&expected));
        let summary = preview.summary.as_ref().expect("Read preview summary");
        assert!(summary.contains(&expected));
        assert!(preview.accessible.contains(summary));
    }

    pub(super) fn then_i_read_the_first_two_days_of_april(&self) {
        let opened = self.opening.as_ref().expect("Open Chart first");
        assert_eq!(opened.title.as_deref(), Some("Chart"));
        let summary = opened
            .visitors
            .as_deref()
            .expect("Read the Visitors summary");
        for (date, desktop, mobile) in [("Apr 1", 222, 111), ("Apr 2", 97, 48)] {
            for (series, visits) in [("Desktop", desktop), ("Mobile", mobile)] {
                let expected = format!("{series} · {date}: {visits}");
                assert!(
                    summary.split(". ").any(|reading| reading == expected),
                    "Expected {expected} in Visitors. Observed {summary}"
                );
            }
        }
    }
}

// Story 102, values.md, annual flow tables. Keep these readings independent of the rendered labels.
fn expected_flow(report: AnnualReport, flow: Flow) -> &'static str {
    let labels = match report {
        AnnualReport::Year2025 => [
            "Automotive to Total Revenue: 82056000000",
            "Energy Generation and Storage to Total Revenue: 12771000000",
            "Total Revenue to Gross Profit: 17094000000",
            "Total Revenue to Cost Of Revenues: 77733000000",
            "Gross Profit to Operating Income: 4355000000",
            "Gross Profit to Operating Exp.: 12739000000",
            "Other to Net Income: 862000000",
            "Operating Income to Net Income: 2932000000",
            "Operating Income to Income Tax Exp.: 1423000000",
            "Operating Exp. to SG& A Exp.: 5834000000",
            "Operating Exp. to R&D Exp.: 6411000000",
            "Operating Exp. to Other: 494000000",
        ],
        AnnualReport::Year2024 => [
            "Automotive to Total Revenue: 87604000000",
            "Energy Generation and Storage to Total Revenue: 10086000000",
            "Total Revenue to Gross Profit: 17450000000",
            "Total Revenue to Cost Of Revenues: 80240000000",
            "Gross Profit to Operating Income: 7659000000",
            "Gross Profit to Operating Exp.: 9791000000",
            "Other to Net Income: 1269000000",
            "Operating Income to Net Income: 5822000000",
            "Operating Income to Income Tax Exp.: 1837000000",
            "Operating Exp. to SG& A Exp.: 5150000000",
            "Operating Exp. to R&D Exp.: 4540000000",
            "Operating Exp. to Other: 101000000",
        ],
    };
    labels[flow.offset()]
}

mod geometry;
mod reflow;

mod families;
mod replay;

mod bar_details;
mod bar_motion;
mod devices;
mod hover;
mod monthly;
mod prices;
mod radar;
mod reading;
mod round;
mod scroll;
mod sector_motion;
mod solid;
mod visitors;

impl<D: ChartPanel> GallerySteps<D> {
    pub(super) fn when_i_view_the_candle_examples(&mut self) {
        self.candle_labels = self
            .gallery
            .view_candles()
            .expect("Scroll to the daily charts");
    }
    pub(super) fn then_i_read_all_four_candle_variants(&self) {
        let labels = &self.candle_labels;
        let variants = ["Daily", "Narrow bodies", "Wide bodies", "Every tenth label"];
        assert_eq!(labels.len(), variants.len());
        for (label, variant) in labels.iter().zip(variants) {
            assert_eq!(label.title, "ACME Daily");
            assert_eq!(label.variant, format!("Jun 2 – Jul 25 2025 · {variant}"));
        }
    }
    pub(super) fn when_i_scroll_to_the_annual_pair(&mut self) {
        self.pair = Some(
            self.gallery
                .scroll_to_reports()
                .expect("Scroll to both statements"),
        );
    }
    fn pair(&self) -> &super::protocol::AnnualPair {
        self.pair.as_ref().expect("Read both statements")
    }
    pub(super) fn then_the_statements_follow_the_fourth_candle(&self) {
        let pair = self.pair();
        assert!(pair.distance_down > 0., "Scroll {}", pair.distance_down);
        assert!(
            (pair.gap_after_candles - 32.).abs() <= 2.,
            "Gap {}",
            pair.gap_after_candles
        );
        assert!(pair.row_difference.abs() <= 1.);
        for (card, period) in pair.reports.iter().zip(["FY 2025", "FY 2024"]) {
            assert!(card.statement.card_visible);
            assert_eq!(card.statement.heading, "TSLA Income Statement");
            assert_eq!(card.statement.period, period);
        }
    }
    pub(super) fn then_each_period_has_its_own_flows(&self) {
        for (card, year) in self
            .pair()
            .reports
            .iter()
            .zip([AnnualReport::Year2025, AnnualReport::Year2024])
        {
            assert_eq!(card.flows.len(), Flow::ALL.len());
            for (flow, actual) in &card.flows {
                assert_eq!(actual.as_deref(), Some(expected_flow(year, *flow)));
            }
        }
    }
    pub(super) fn then_each_headline_describes_automotive(&self) {
        let expected = [
            ("FY 2025", "$82056.0M of revenue, down 6.3% year over year"),
            ("FY 2024", "$87604.0M of revenue, down 3.5% year over year"),
        ];
        for (card, (period, headline)) in self.pair().reports.iter().zip(expected) {
            assert_eq!(card.statement.heading, "TSLA Income Statement");
            assert_eq!(card.statement.period, period);
            assert_eq!(card.statement.finding, headline);
            assert_eq!(card.note, "How revenue flows into profit and expenses");
            assert!(card.images.is_empty(), "{:?}", card.images);
            assert!(
                card.gaps.iter().all(|gap| *gap >= 0.),
                "{period} labels must surround the diagram"
            );
            assert_eq!(card.title_weight, Some(600));
            assert_eq!(card.headline_weight, Some(600));
        }
    }
}

impl<D: ChartPanel> GallerySteps<D> {
    pub(super) fn when_i_compare_headlines_in_both_appearances(&mut self) {
        self.captions = Some(
            self.gallery
                .compare_captions()
                .expect("Read both gallery appearances"),
        );
    }
    pub(super) fn then_the_findings_stand_out_above_muted_notes(&self) {
        let themes = self.captions.as_ref().expect("Compare headline styles");
        assert_ne!(themes[0].dark, themes[1].dark);
        for page in themes {
            let (ink, muted) = if page.dark {
                ("#FAFAFA", "#A3A3A3")
            } else {
                ("#171717", "#737373")
            };
            assert_eq!(page.cards.len(), 38);
            for (title, count) in [
                ("Net Cash Flow", 1),
                ("Monthly Revenue", 1),
                ("Monthly Recurring Revenue", 1),
                ("TSLA Income Statement", 2),
            ] {
                assert_eq!(
                    page.cards.iter().filter(|card| card.title == title).count(),
                    count,
                    "{title}"
                );
            }
            for card in &page.cards {
                let title = &card.title;
                if title == "Net Cash Flow" {
                    assert_eq!(card.period.as_deref(), Some("2025"));
                    assert_eq!(card.finding.as_deref(), Some("$88K net for the year"));
                    assert_eq!(
                        card.note.as_deref(),
                        Some("Revenue less expenses; the axis sits at zero")
                    );
                }
                assert_eq!(card.weight, Some(600), "{title}");
                assert!(matches!(card.note_weight, None | Some(400)), "{title}");
                assert_eq!(card.ink.as_deref(), Some(ink), "{title}");
                assert_eq!(card.muted.as_deref(), Some(muted), "{title}");
            }
        }
    }
}

impl<D: ChartPanel> GallerySteps<D> {
    pub(super) fn when_i_read_the_bar_and_candle_grids(&mut self) {
        self.grids = self
            .gallery
            .grid_readings()
            .expect("Read rules on bars and candles");
    }
    pub(super) fn then_the_grid_marks_each_quarter_with_dashes(&self) {
        assert_eq!(self.grids.len(), 17);
        for grid in &self.grids {
            let expected = (grid.span / 6.).ceil();
            let dashed: Vec<_> = grid.lines.iter().filter(|(_, count)| *count > 1).collect();
            assert_eq!(
                dashed.len(),
                if grid.example == Example::NegativeBar {
                    3
                } else {
                    4
                },
                "{grid:?}"
            );
            for (_, count) in dashed {
                let marks = u16::try_from(*count).expect("Count dashes across the plot");
                assert!((f32::from(marks) - expected).abs() <= 1., "{grid:?}");
            }
        }
    }
    pub(super) fn then_each_axis_meets_the_origin(&self) {
        for grid in &self.grids {
            let origin = match grid.example {
                Example::BarFromTop
                | Example::BarFromLeft
                | Example::GradientBarFromTop
                | Example::GradientBarFromLeft => 0,
                Example::NegativeBar => 3,
                _ => 4,
            };
            for index in 0_u16..=4 {
                if index == 4 && grid.example == Example::NegativeBar {
                    continue;
                }
                let wanted = grid.extent * f32::from(index) / 4.;
                assert!(
                    grid.lines
                        .iter()
                        .any(|(position, count)| (*position - wanted).abs() <= 1.1
                            && (*count == 1) == (index == origin)),
                    "{index} {grid:?}"
                );
            }
        }
    }
}
