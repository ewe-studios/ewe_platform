//! Story 102, base examples B1 and B2.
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
