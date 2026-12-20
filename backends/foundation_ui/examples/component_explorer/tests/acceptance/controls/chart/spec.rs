//! Check one chart action and its result in each scenario.

use super::{
    dsl::ChartDsl,
    protocol::{AnnualReport, ChartPanel, Example, Flow, Input},
};

pub(super) async fn home_reads_the_first_guide<D: ChartPanel>(panel: &mut D, example: Example) {
    let mut chart = ChartDsl::new(panel);
    chart.given_i_focus_the_chart(example).await;
    let observed = chart.when_i_press_home(example).await;
    ChartDsl::<D>::then_the_first_guide_is_in_the_summary_and_accessible_text(example, observed);
}

pub(super) async fn right_changes_the_guide<D: ChartPanel>(panel: &mut D, example: Example) {
    let mut chart = ChartDsl::new(panel);
    let first = chart.given_i_read_the_first_guide(example).await;
    let observed = chart.when_i_press_right(example).await;
    ChartDsl::<D>::then_the_first_guide_changes(example, &first, observed.as_deref());
}

pub(super) async fn escape_clears_the_guide<D: ChartPanel>(panel: &mut D, example: Example) {
    let mut chart = ChartDsl::new(panel);
    chart.given_i_read_the_next_guide(example).await;
    let observed = chart.when_i_press_escape(example).await;
    ChartDsl::<D>::then_the_guide_is_clear(example, observed.as_deref());
}

pub(super) async fn hover_restores_the_first_guide<D: ChartPanel>(panel: &mut D, example: Example) {
    let mut chart = ChartDsl::new(panel);
    let first = chart
        .given_i_dismiss_the_guide_after_remembering_its_first_mark(example)
        .await;
    let observed = chart.when_i_hover_over_the_first_mark(example).await;
    ChartDsl::<D>::then_the_first_guide_returns(example, &first, observed.as_deref());
}

pub(super) async fn signed_bar_reports_the_negative_adjustment<D: ChartPanel>(panel: &mut D) {
    let mut chart = ChartDsl::new(panel);
    let adjustment = chart.when_i_scroll_to_the_signed_chart().await;
    ChartDsl::<D>::then_the_adjustment_reads_minus_three(adjustment.as_deref());
}

pub(super) async fn radar_summary_names_both_weeks<D: ChartPanel>(panel: &mut D) {
    let mut chart = ChartDsl::new(panel);
    let summary = chart.when_i_scroll_to_the_two_week_radar().await;
    ChartDsl::<D>::then_the_radar_summary_names_both_weeks(summary);
}

pub(super) async fn update_changes_four_summaries<D: ChartPanel>(panel: &mut D, input: Input) {
    let mut chart = ChartDsl::new(panel);
    let summaries = chart.when_i_increase_tuesday(input).await;
    ChartDsl::<D>::then_four_summaries_show_tuesday_at_nine(summaries);
}

pub(super) async fn reset_restores_tuesday<D: ChartPanel>(panel: &mut D, input: Input) {
    let mut chart = ChartDsl::new(panel);
    chart.given_i_increased_tuesday(input).await;
    let summary = chart.when_i_reset_the_example().await;
    ChartDsl::<D>::then_the_radar_shows_tuesday_at_seven(summary);
}

pub(super) async fn back_shows_the_reset_gallery_preview<D: ChartPanel>(panel: &mut D) {
    let mut chart = ChartDsl::new(panel);
    chart
        .given_i_updated_and_reset_with_both_input_methods()
        .await;
    let preview = chart.when_i_go_back_to_the_gallery().await;
    ChartDsl::<D>::then_the_gallery_shows_tuesday_at_seven(preview.as_deref());
}

pub(super) async fn home_reads_annual_revenue_and_summary<D: ChartPanel>(
    panel: &mut D,
    report: AnnualReport,
) {
    let mut chart = ChartDsl::new(panel);
    chart.given_i_focus_the_chart(Example::Annual(report)).await;
    let summary = chart
        .when_i_read_the_annual_report_from_its_first_guide(report)
        .await;
    ChartDsl::<D>::then_the_report_shows_its_period_revenue_and_income_items(report, summary);
}

pub(super) async fn right_reads_the_next_revenue_flow<D: ChartPanel>(
    panel: &mut D,
    report: AnnualReport,
    flow: Flow,
) {
    let mut chart = ChartDsl::new(panel);
    let expected = chart
        .given_i_read_the_previous_revenue_flow(report, flow)
        .await;
    let observed = chart.when_i_press_right(Example::Annual(report)).await;
    ChartDsl::<D>::then_the_guide_matches_the_next_flow(
        report,
        flow,
        &expected,
        observed.as_deref(),
    );
}

pub(super) async fn right_after_the_last_flow_reads_automotive<D: ChartPanel>(
    panel: &mut D,
    report: AnnualReport,
) {
    let mut chart = ChartDsl::new(panel);
    chart.given_i_read_the_final_revenue_flow(report).await;
    let guide = chart.when_i_press_right(Example::Annual(report)).await;
    ChartDsl::<D>::then_the_guide_reads_automotive(report, guide.as_deref());
}
