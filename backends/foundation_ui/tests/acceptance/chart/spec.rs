//! Story 102, base examples B1 and B2, plus live Web Chart dexterity and visual rules.
#[cfg(feature = "web-acceptance")]
use super::{dsl::ChartSurfaceSteps, protocol::ChartSurface};
use super::{dsl::ReportSteps, protocol::Report};

pub(super) fn change_one_product_score(mut report: ReportSteps<impl Report>) {
    report.given_the_report_has_cash_flow_and_product_scores();
    report.when_the_application_changes_alpha_performance();
    report.then_only_alpha_performance_changes();
    report.then_reading_again_preserves_the_report();
}

pub(super) fn read_signed_cash_flow_without_a_pointer(mut report: ReportSteps<impl Report>) {
    report.given_the_report_has_signed_cash_flow();
    report.when_i_read_the_report_without_a_pointer();
    report.then_the_summary_keeps_surpluses_and_deficits();
    report.then_reading_again_preserves_the_report();
}

pub(super) fn signed_axis_policy(mut report: ReportSteps<impl Report>) {
    report.given_the_report_has_signed_cash_flow();
    report.when_i_compare_automatic_and_explicit_axes();
    report.then_the_axis_includes_zero_and_all_values();
    report.then_the_default_palette_does_not_change();
}

#[cfg(feature = "web-acceptance")]
pub(super) fn pointer_hover_and_tooltip(mut chart: ChartSurfaceSteps<impl ChartSurface>) {
    chart.given_interactive_charts_are_mounted();
    chart.when_i_hover_the_first_bar_and_leave();
    chart.then_the_floating_tooltip_shows_and_clears();
}

#[cfg(feature = "web-acceptance")]
pub(super) fn keyboard_guide_navigation(mut chart: ChartSurfaceSteps<impl ChartSurface>) {
    chart.given_interactive_charts_are_mounted();
    chart.when_i_navigate_guides_with_keyboard();
    chart.then_keyboard_guides_update_aria_and_tooltip();
}

#[cfg(feature = "web-acceptance")]
pub(super) fn background_grid_and_area_gradient(mut chart: ChartSurfaceSteps<impl ChartSurface>) {
    chart.given_interactive_charts_are_mounted();
    chart.when_i_inspect_grid_and_area_gradient();
    chart.then_plot_grid_and_area_gradient_are_rendered();
}

#[cfg(feature = "web-acceptance")]
pub(super) fn replay_entrance(mut chart: ChartSurfaceSteps<impl ChartSurface>) {
    chart.given_interactive_charts_are_mounted();
    chart.when_i_trigger_replay_entrance();
    chart.then_replay_entrance_completes_cleanly();
}

#[cfg(feature = "web-acceptance")]
pub(super) fn all_chart_families_interaction(mut chart: ChartSurfaceSteps<impl ChartSurface>) {
    chart.given_interactive_charts_are_mounted();
    chart.when_i_interact_with_every_chart_family();
    chart.then_every_chart_family_supports_hover_and_keyboard();
}
