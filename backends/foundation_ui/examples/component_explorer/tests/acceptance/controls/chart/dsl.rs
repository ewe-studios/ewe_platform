//! Read chart guides, compare values and restore the visits example.

use super::protocol::{AnnualReport, ChartPanel, Example, Flow, GuideKey, IncomeItem, Input};

pub(crate) fn assert_in_view(measured: Option<super::protocol::Margins>) {
    let margins = measured.expect("Find the plot and viewport");
    assert!(
        margins.top >= 0. && margins.bottom >= 0.,
        "Vertical clipping {margins:?}"
    );
    assert!(
        margins.left >= 0. && margins.right >= 0.,
        "Horizontal clipping {margins:?}"
    );
}

impl<D: ChartPanel> GallerySteps<D> {
    pub(super) fn given_i_open_the_chart_detail(&mut self) {
        self.given_i_find_chart_in_the_component_gallery();
        self.when_i_open_chart();
        let opened = self.opening.as_ref().expect("Read the opened panel");
        assert_eq!(opened.title.as_deref(), Some("Chart"));
    }

    pub(super) fn given_i_focus_the_chart(&mut self, example: Example) {
        assert_in_view(Some(
            self.gallery.prepare_guide(example).expect("Focus chart"),
        ));
    }

    pub(super) fn given_i_read_the_first_guide(&mut self, example: Example) {
        self.given_i_focus_the_chart(example);
        self.when_i_press_home();
        self.first = Some(self.gallery.guide(example).expect("Read first guide"));
    }

    pub(super) fn given_i_read_the_next_guide(&mut self, example: Example) {
        self.given_i_read_the_first_guide(example);
        self.when_i_press_right();
        self.then_the_first_guide_changes(example);
    }

    pub(super) fn given_i_dismiss_the_guide_after_remembering_its_first_mark(
        &mut self,
        example: Example,
    ) {
        let evidence = self
            .gallery
            .dismiss_first_mark(example)
            .expect("Dismiss the first guide");
        assert_in_view(Some(evidence.margins));
        self.first = Some(evidence.first.expect("Read first guide"));
        assert_eq!(evidence.after_escape, None, "{example:?}");
    }

    pub(super) fn when_i_press_home(&mut self) {
        self.gallery.press(GuideKey::Home);
    }

    pub(super) fn when_i_press_right(&mut self) {
        self.gallery.press(GuideKey::Right);
    }

    pub(super) fn when_i_press_escape(&mut self) {
        self.gallery.press(GuideKey::Escape);
    }

    pub(super) fn when_i_hover_over_the_first_mark(&mut self) {
        self.gallery
            .revisit_first_mark()
            .expect("Hover over first guide");
    }

    pub(super) fn then_the_first_guide_is_in_the_summary_and_accessible_text(
        &mut self,
        example: Example,
    ) {
        let label = self.gallery.guide(example).expect("Read the first guide");
        let summary = self
            .gallery
            .summary(example)
            .expect("Read the chart summary");
        let accessible = self
            .gallery
            .accessibility_tree()
            .expect("Read accessible chart text");
        assert!(summary.contains(&label), "{example:?} {label}");
        assert!(accessible.contains(&label), "{example:?} {label}");
        if matches!(
            example,
            Example::Candles
                | Example::NarrowCandles
                | Example::WideCandles
                | Example::InsetCandles
        ) {
            assert!(summary.contains("Monday: Open 3, High 9, Low 1, Close 7"));
        }
    }

    pub(super) fn then_the_first_guide_changes(&mut self, example: Example) {
        let next = self.gallery.guide(example).expect("Read next guide");
        assert_ne!(Some(next), self.first, "{example:?}");
    }

    pub(super) fn then_the_guide_is_clear(&mut self, example: Example) {
        assert_eq!(self.gallery.guide(example), None, "{example:?}");
    }

    pub(super) fn then_the_first_guide_returns(&mut self, example: Example) {
        assert_eq!(self.gallery.guide(example), self.first, "{example:?}");
    }

    pub(super) fn when_i_scroll_to_the_signed_chart(&mut self) {
        assert_in_view(self.gallery.scroll_to_chart(Example::SignedBar));
    }

    pub(super) fn then_the_adjustment_reads_minus_three(&mut self) {
        assert_eq!(self.gallery.adjustment().as_deref(), Some("Adjustment: -3"));
    }

    pub(super) fn when_i_scroll_to_the_two_week_radar(&mut self) {
        assert_in_view(self.gallery.scroll_to_chart(Example::TwoWeekRadar));
    }

    pub(super) fn then_the_radar_summary_names_both_weeks(&mut self) {
        let summary = self
            .gallery
            .summary(Example::TwoWeekRadar)
            .expect("Read the two-week radar summary");
        assert!(summary.contains("Current week") && summary.contains("Prior week"));
    }

    pub(super) fn then_the_report_shows_its_period_revenue_and_income_items(
        &mut self,
        report: AnnualReport,
    ) {
        let period = match report {
            AnnualReport::Year2025 => "2025 Annual (FY 2025)",
            AnnualReport::Year2024 => "2024 Annual (FY 2024)",
        };
        self.then_the_guide_matches_the_next_flow(report, Flow::AutomotiveRevenue);
        let summary = self
            .gallery
            .summary(Example::Annual(report))
            .expect("Read the annual summary");
        assert!(summary.contains(period), "{report:?} {summary}");
        for item in IncomeItem::ALL {
            let label = self
                .gallery
                .income_item(report, item)
                .unwrap_or_else(|| panic!("Read {report:?} {item:?}"));
            assert!(summary.contains(&label), "{report:?} {item:?} {label}");
        }
    }

    pub(super) fn given_i_read_the_previous_revenue_flow(
        &mut self,
        report: AnnualReport,
        next: Flow,
    ) {
        let previous = next.offset().checked_sub(1).expect("Read a later flow");
        self.given_i_read_the_annual_flow_after(report, previous);
    }

    pub(super) fn given_i_read_the_final_revenue_flow(&mut self, report: AnnualReport) {
        self.given_i_read_the_annual_flow_after(report, Flow::ExpensesToOther.offset());
    }

    fn given_i_read_the_annual_flow_after(&mut self, report: AnnualReport, next_steps: usize) {
        self.given_i_read_the_first_guide(Example::Annual(report));
        for _ in 0..next_steps {
            self.when_i_press_right();
        }
        self.then_the_guide_matches_the_next_flow(report, Flow::ALL[next_steps]);
    }

    pub(super) fn then_the_guide_matches_the_next_flow(
        &mut self,
        report: AnnualReport,
        flow: Flow,
    ) {
        let expected = expected_flow(report, flow);
        assert_eq!(
            self.gallery.guide(Example::Annual(report)).as_deref(),
            Some(expected),
            "{report:?} {flow:?}"
        );
        assert_eq!(
            self.gallery.report_flow(report, flow).as_deref(),
            Some(expected),
            "{report:?} {flow:?}"
        );
    }

    pub(super) fn then_the_guide_reads_automotive(&mut self, report: AnnualReport) {
        assert_eq!(
            self.gallery.guide(Example::Annual(report)).as_deref(),
            Some("Automotive"),
            "{report:?}"
        );
    }
}

pub(crate) struct GallerySteps<D> {
    gallery: D,
    opening: Option<super::protocol::Opening>,
    first: Option<String>,
    radar: Option<geometry::Radar>,
}

impl<D: super::protocol::ChartGallery> GallerySteps<D> {
    pub(crate) fn new(gallery: D) -> Self {
        Self {
            gallery,
            opening: None,
            first: None,
            radar: None,
        }
    }

    pub(super) fn given_i_find_chart_in_the_component_gallery(&mut self) {
        let result = self
            .gallery
            .search_components("chart")
            .expect("Search for Chart");
        assert_eq!(result.as_deref(), Some("Chart"));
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
        let [desktop, mobile] = [&opened.desktop, &opened.mobile];
        assert!(!desktop.is_empty(), "Missing Desktop area");
        assert_eq!(desktop.len(), mobile.len());
        let half = desktop.len() / 2;
        let baseline = desktop[half];
        for &y in desktop[half..].iter().chain(&mobile[half..]) {
            assert!(
                (baseline - y).abs() < 0.01,
                "Expected a common baseline at {baseline}, got {y}"
            );
        }
        let desktop_height = baseline - desktop[0];
        let mobile_height = baseline - mobile[0];
        assert!(mobile_height > 0.);
        assert!((desktop_height - 2. * mobile_height).abs() < 0.1);
    }

    pub(super) fn then_the_detail_has_no_preview_controls(&self) {
        let opened = self.opening.as_ref().expect("Open Chart first");
        assert!(!opened.update_present, "Detail contains the Tuesday update");
        assert!(!opened.reset_present, "Detail contains Reset");
    }

    pub(super) fn given_the_preview_starts_at_seven(&mut self) {
        self.then_preview_tuesday_reads(7);
    }

    pub(super) fn given_i_increased_preview_visits(&mut self, input: Input) {
        self.when_i_update_the_preview(input);
        self.then_preview_tuesday_reads(9);
    }

    pub(super) fn given_i_reset_the_preview_after_both_inputs(&mut self) {
        for input in [Input::Pointer, Input::Keyboard] {
            self.given_i_increased_preview_visits(input);
            self.when_i_reset_the_preview();
            self.then_preview_tuesday_reads(7);
        }
    }

    pub(super) fn when_i_reset_the_preview(&mut self) {
        self.gallery
            .reset_preview()
            .expect("Reset the chart preview");
    }

    pub(super) fn when_i_return_to_the_gallery(&mut self) {
        self.gallery
            .return_to_gallery()
            .expect("Go back to the gallery");
    }

    pub(super) fn when_i_update_the_preview(&mut self, input: Input) {
        self.gallery
            .change_preview(input)
            .expect("Activate preview");
    }

    pub(super) fn then_preview_tuesday_reads(&mut self, visits: u32) {
        let preview = self.gallery.preview().expect("Read preview");
        let expected = format!("Tuesday: {visits}");
        assert_eq!(preview.tuesday.as_ref(), Some(&expected));
        let summary = preview.summary.expect("Read preview summary");
        assert!(summary.contains(&expected));
        assert!(preview.accessible.contains(&summary));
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
