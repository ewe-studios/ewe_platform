//! Read chart guides, compare values and restore the visits example.

use super::protocol::{AnnualReport, ChartPanel, Example, Flow, GuideKey, IncomeItem, Input};

pub(super) struct FirstGuide {
    label: Option<String>,
    summary: Option<String>,
    accessible: bool,
}

pub(super) struct UpdatedSummary {
    example: Example,
    text: String,
    accessible: bool,
}

pub(super) struct AnnualSummary {
    guide: Option<String>,
    summary: Option<String>,
    first_flow: Option<String>,
    nodes: Vec<(IncomeItem, Option<String>)>,
}

pub(super) struct ChartDsl<'a, D> {
    panel: &'a mut D,
}

impl<'a, D: ChartPanel> ChartDsl<'a, D> {
    pub(super) fn new(panel: &'a mut D) -> Self {
        Self { panel }
    }

    pub(super) async fn given_i_focus_the_chart(&mut self, example: Example) {
        self.panel.show(example).await;
        assert!(self.panel.focus(example).await, "Focus {example:?}");
    }

    pub(super) async fn given_i_read_the_first_guide(&mut self, example: Example) -> String {
        self.given_i_focus_the_chart(example).await;
        self.panel.press(GuideKey::Home).await;
        self.panel
            .guide(example)
            .await
            .expect("Read the first guide")
    }

    pub(super) async fn given_i_read_the_next_guide(&mut self, example: Example) {
        let first = self.given_i_read_the_first_guide(example).await;
        self.panel.press(GuideKey::Right).await;
        assert_ne!(
            self.panel.guide(example).await.as_deref(),
            Some(first.as_str()),
            "{example:?}"
        );
    }

    pub(super) async fn given_i_dismiss_the_guide_after_remembering_its_first_mark(
        &mut self,
        example: Example,
    ) -> String {
        let first = self.given_i_read_the_first_guide(example).await;
        self.panel.remember_pointer_target(example).await;
        self.panel.press(GuideKey::Right).await;
        self.panel.press(GuideKey::Escape).await;
        assert_eq!(self.panel.guide(example).await, None, "{example:?}");
        first
    }

    pub(super) async fn when_i_press_home(&mut self, example: Example) -> FirstGuide {
        self.panel.press(GuideKey::Home).await;
        let label = self.panel.guide(example).await;
        let summary = self.panel.summary(example).await;
        let accessible = match &label {
            Some(label) => self.panel.accessible_text_contains(label).await,
            None => false,
        };
        FirstGuide {
            label,
            summary,
            accessible,
        }
    }

    pub(super) fn then_the_first_guide_is_in_the_summary_and_accessible_text(
        &self,
        example: Example,
        observed: FirstGuide,
    ) {
        let label = observed.label.expect("Read the first guide");
        let summary = observed.summary.expect("Read the chart summary");
        assert!(summary.contains(&label), "{example:?} {label}");
        assert!(observed.accessible, "{example:?} {label}");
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

    pub(super) async fn when_i_press_right(&mut self, example: Example) -> Option<String> {
        self.panel.press(GuideKey::Right).await;
        self.panel.guide(example).await
    }

    pub(super) fn then_the_first_guide_changes(
        &self,
        example: Example,
        first: &str,
        observed: Option<String>,
    ) {
        assert_ne!(observed.as_deref(), Some(first), "{example:?}");
    }

    pub(super) async fn when_i_press_escape(&mut self, example: Example) -> Option<String> {
        self.panel.press(GuideKey::Escape).await;
        self.panel.guide(example).await
    }

    pub(super) fn then_the_guide_is_clear(&self, example: Example, observed: Option<String>) {
        assert_eq!(observed, None, "{example:?}");
    }

    pub(super) async fn when_i_hover_over_the_first_mark(
        &mut self,
        example: Example,
    ) -> Option<String> {
        self.panel.hover_over_remembered_target().await;
        self.panel.guide(example).await
    }

    pub(super) fn then_the_first_guide_returns(
        &self,
        example: Example,
        first: String,
        observed: Option<String>,
    ) {
        assert_eq!(observed, Some(first), "{example:?}");
    }

    pub(super) async fn when_i_scroll_to_the_signed_chart(&mut self) -> Option<String> {
        self.panel.show(Example::SignedBar).await;
        self.panel.adjustment().await
    }

    pub(super) fn then_the_adjustment_reads_minus_three(&self, adjustment: Option<String>) {
        assert_eq!(adjustment.as_deref(), Some("Adjustment: -3"));
    }

    pub(super) async fn when_i_scroll_to_the_two_week_radar(&mut self) -> Option<String> {
        self.panel.show(Example::TwoWeekRadar).await;
        self.panel.summary(Example::TwoWeekRadar).await
    }

    pub(super) fn then_the_radar_summary_names_both_weeks(&self, summary: Option<String>) {
        let summary = summary.expect("Read the two-week radar summary");
        assert!(summary.contains("Current week") && summary.contains("Prior week"));
    }

    pub(super) async fn given_i_increased_tuesday(&mut self, input: Input) {
        assert!(self.panel.increase_tuesday(input).await, "{input:?}");
        let radar = self
            .panel
            .summary(Example::TwoWeekRadar)
            .await
            .expect("Read the two-week radar summary");
        assert!(radar.contains("Tuesday: 9"), "{radar}");
    }

    pub(super) async fn when_i_increase_tuesday(&mut self, input: Input) -> Vec<UpdatedSummary> {
        assert!(self.panel.increase_tuesday(input).await, "{input:?}");
        let mut summaries = Vec::new();
        for example in [
            Example::SignedBar,
            Example::TwoWeekRadar,
            Example::StackedArea,
            Example::SmoothLine,
        ] {
            let text = self
                .panel
                .summary(example)
                .await
                .expect("Read the chart summary");
            let accessible = self.panel.accessible_text_contains(&text).await;
            summaries.push(UpdatedSummary {
                example,
                text,
                accessible,
            });
        }
        summaries
    }

    pub(super) fn then_four_summaries_show_tuesday_at_nine(&self, summaries: Vec<UpdatedSummary>) {
        assert_eq!(summaries.len(), 4);
        for UpdatedSummary {
            example,
            text,
            accessible,
        } in summaries
        {
            assert!(text.contains("Tuesday: 9"), "{example:?} {text}");
            assert!(accessible, "{example:?} {text}");
        }
    }

    pub(super) async fn when_i_reset_the_example(&mut self) -> Option<String> {
        assert!(self.panel.reset().await, "Activate Reset with the keyboard");
        self.panel.summary(Example::TwoWeekRadar).await
    }

    pub(super) fn then_the_radar_shows_tuesday_at_seven(&self, summary: Option<String>) {
        let summary = summary.expect("Read the two-week radar summary");
        assert!(summary.contains("Tuesday: 7"), "{summary}");
    }

    pub(super) async fn given_i_updated_and_reset_with_both_input_methods(&mut self) {
        for input in [Input::Pointer, Input::Keyboard] {
            self.given_i_increased_tuesday(input).await;
            assert!(self.panel.reset().await, "Activate Reset with the keyboard");
        }
    }

    pub(super) async fn when_i_go_back_to_the_gallery(&mut self) -> Option<String> {
        assert!(self.panel.go_back().await, "Return to the gallery");
        self.panel.preview_tuesday().await
    }

    pub(super) fn then_the_gallery_shows_tuesday_at_seven(&self, preview: Option<String>) {
        assert_eq!(preview.as_deref(), Some("Tuesday: 7"));
    }

    pub(super) async fn when_i_read_the_annual_report_from_its_first_guide(
        &mut self,
        report: AnnualReport,
    ) -> AnnualSummary {
        let example = Example::Annual(report);
        self.panel.press(GuideKey::Home).await;
        let guide = self.panel.guide(example).await;
        let summary = self.panel.summary(example).await;
        let first_flow = self
            .panel
            .report_flow(report, Flow::AutomotiveRevenue)
            .await;
        let mut nodes = Vec::new();
        for item in IncomeItem::ALL {
            nodes.push((item, self.panel.income_item(report, item).await));
        }
        AnnualSummary {
            guide,
            summary,
            first_flow,
            nodes,
        }
    }

    pub(super) fn then_the_report_shows_its_period_revenue_and_income_items(
        &self,
        report: AnnualReport,
        observed: AnnualSummary,
    ) {
        let (period, revenue) = match report {
            AnnualReport::Year2025 => ("2025 Annual (FY 2025)", "82056000000"),
            AnnualReport::Year2024 => ("2024 Annual (FY 2024)", "87604000000"),
        };
        assert_eq!(
            observed.guide,
            Some(format!("Automotive to Total Revenue: {revenue}")),
            "{report:?}"
        );
        assert_eq!(observed.guide, observed.first_flow, "{report:?}");
        let summary = observed.summary.expect("Read the annual summary");
        assert!(summary.contains(period), "{report:?} {summary}");
        for (item, label) in observed.nodes {
            let label = label.unwrap_or_else(|| panic!("Read {report:?} {item:?}"));
            assert!(summary.contains(&label), "{report:?} {item:?} {label}");
        }
    }

    pub(super) async fn given_i_read_the_previous_revenue_flow(
        &mut self,
        report: AnnualReport,
        next: Flow,
    ) -> String {
        let previous_steps = next.offset().checked_sub(1).expect("Read a later flow");
        self.given_i_read_the_annual_flow_after(report, previous_steps)
            .await;
        self.panel
            .report_flow(report, next)
            .await
            .expect("Read the next flow label")
    }

    pub(super) async fn given_i_read_the_final_revenue_flow(&mut self, report: AnnualReport) {
        self.given_i_read_the_annual_flow_after(report, Flow::ExpensesToOther.offset())
            .await;
    }

    async fn given_i_read_the_annual_flow_after(
        &mut self,
        report: AnnualReport,
        next_steps: usize,
    ) {
        let example = Example::Annual(report);
        self.given_i_read_the_first_guide(example).await;
        for _ in 0..next_steps {
            self.panel.press(GuideKey::Right).await;
        }
        let current = self
            .panel
            .report_flow(report, Flow::ALL[next_steps])
            .await
            .expect("Read the current flow label");
        assert_eq!(self.panel.guide(example).await, Some(current), "{report:?}");
    }

    pub(super) fn then_the_guide_matches_the_next_flow(
        &self,
        report: AnnualReport,
        flow: Flow,
        expected: String,
        observed: Option<String>,
    ) {
        assert_eq!(observed, Some(expected), "{report:?} {flow:?}");
    }

    pub(super) fn then_the_guide_reads_automotive(
        &self,
        report: AnnualReport,
        guide: Option<String>,
    ) {
        assert_eq!(guide.as_deref(), Some("Automotive"), "{report:?}");
    }
}
