//! Compare all chart groups, both income reports and the editable preview.
use super::{
    dsl::GallerySteps,
    protocol::{AnnualReport, ChartGeometry, GalleryWidth, Input},
};
pub(crate) fn card_order<D: ChartGeometry>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_resize_the_gallery(GalleryWidth::Reference);
    chart.then_each_group_contains_its_cards_in_order();
    chart.when_i_resize_the_gallery(GalleryWidth::Compact);
    chart.then_each_group_contains_its_cards_in_order();
}
pub(crate) fn signed_bars<D: ChartGeometry>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_scroll_to_the_signed_chart();
    chart.then_i_found_chart();
    chart.then_signed_bars_share_zero();
}
pub(crate) fn radar<D: ChartGeometry>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_read_the_preview();
    chart.then_i_found_chart();
    chart.then_preview_tuesday_reads(7);
    chart.when_i_open_chart();
    chart.then_i_read_the_first_two_days_of_april();
    chart.when_i_scroll_to_the_product_comparison();
    chart.when_i_return_to_the_gallery();
    chart.when_i_update_the_preview(Input::Keyboard);
    chart.then_preview_tuesday_reads(9);
    chart.when_i_open_chart();
    chart.then_i_read_the_first_two_days_of_april();
    chart.when_i_scroll_to_the_product_comparison();
    chart.when_i_return_to_the_gallery();
    chart.when_i_reset_the_preview();
    chart.then_preview_tuesday_reads(7);
    chart.when_i_open_chart();
    chart.then_i_read_the_first_two_days_of_april();
    chart.when_i_scroll_to_the_product_comparison();
    chart.then_both_profiles_are_unchanged();
}
pub(crate) fn annual<D: ChartGeometry>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_view_the_report(AnnualReport::Year2025);
    chart.then_each_income_node_and_flow_has_area(AnnualReport::Year2025);
    chart.when_i_view_the_report(AnnualReport::Year2024);
    chart.then_each_income_node_and_flow_has_area(AnnualReport::Year2024);
}
pub(crate) fn styles<D: ChartGeometry>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_resize_the_gallery(GalleryWidth::Compact);
    chart.when_i_browse_the_chart_styles();
    chart.then_styles_have_distinct_shapes();
}
