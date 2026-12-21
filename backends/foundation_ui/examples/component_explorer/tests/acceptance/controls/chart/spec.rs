//! Describe each action without desktop input or result handling.
use super::{
    dsl::GallerySteps,
    protocol::{AnnualReport, ChartPanel, Example, Flow, Input, PageSize},
};

pub(super) fn trace_automotive<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.when_i_view_both_income_statements();
    chart.when_i_inspect_current_automotive();
    chart.then_chart_opens();
    chart.then_only_its_revenue_band_stays_at_full_strength();
    chart.then_the_current_nodes_stay_in_place();
}
pub(super) fn leave_for_ribbon<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.when_i_view_both_income_statements();
    chart.when_i_inspect_current_automotive();
    chart.then_chart_opens();
    chart.then_the_current_reading_excludes_growth();
    chart.when_i_move_into_its_revenue_ribbon();
    chart.then_the_reading_clears_and_the_bands_recover();
    chart.then_the_current_nodes_stay_in_place();
}
pub(super) fn switch_automotive<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.when_i_view_both_income_statements();
    chart.when_i_inspect_current_automotive();
    chart.then_chart_opens();
    chart.then_the_current_reading_excludes_growth();
    chart.when_i_point_to_prior_automotive();
    chart.then_the_prior_reading_replaces_the_current_reading();
}

pub(super) fn home_reads_the_first_guide<D: ChartPanel>(
    mut chart: GallerySteps<D>,
    example: Example,
) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_focus_the_chart(example);
    chart.then_the_chart_is_visible();
    chart.when_i_press_home();
    chart.then_the_first_guide_is_in_the_summary_and_accessible_text(example);
}

pub(super) fn right_changes_the_guide<D: ChartPanel>(mut chart: GallerySteps<D>, example: Example) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_focus_the_chart(example);
    chart.then_the_chart_is_visible();
    chart.when_i_read_the_first_guide();
    chart.then_the_first_guide_has_a_label();
    chart.when_i_press_right();
    chart.then_the_first_guide_changes(example);
}

pub(super) fn escape_clears_the_guide<D: ChartPanel>(mut chart: GallerySteps<D>, example: Example) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_focus_the_chart(example);
    chart.then_the_chart_is_visible();
    chart.when_i_read_the_first_guide();
    chart.then_the_first_guide_has_a_label();
    chart.when_i_press_right();
    chart.then_the_first_guide_changes(example);
    chart.when_i_press_escape();
    chart.then_the_guide_is_clear(example);
}

pub(super) fn hover_restores_the_first_guide<D: ChartPanel>(
    mut chart: GallerySteps<D>,
    example: Example,
) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_dismiss_the_first_guide(example);
    chart.then_the_first_guide_disappears();
    chart.when_i_hover_over_the_first_mark();
    chart.then_the_first_guide_returns(example);
}

pub(super) fn signed_bar_reports_the_negative_adjustment<D: ChartPanel>(
    mut chart: GallerySteps<D>,
) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_scroll_to_the_signed_chart();
    chart.then_i_found_chart();
    chart.then_the_adjustment_reads_minus_three();
}

pub(super) fn radar_summary_names_both_profiles<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_scroll_to_the_product_comparison();
    chart.then_the_radar_summary_names_both_profiles();
}

pub(super) fn january_signups<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_point_to_january_signups();
    chart.then_i_read_january_signups();
}

pub(super) fn january_revenue<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_point_to_january_revenue();
    chart.then_i_read_january_revenue();
}

pub(super) fn january_cash_flow<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_point_to_january_net();
    chart.then_i_read_january_surplus();
}

pub(super) fn june_cash_flow<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_point_to_june_net();
    chart.then_i_read_june_deficit();
}

pub(super) fn automotive_tooltip<D: ChartPanel>(mut chart: GallerySteps<D>, report: AnnualReport) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_point_to_automotive(report);
    chart.then_i_read_the_automotive_amount(report);
}

pub(super) fn home_reads_annual_revenue_and_summary<D: ChartPanel>(
    mut chart: GallerySteps<D>,
    report: AnnualReport,
) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_focus_the_chart(Example::Annual(report));
    chart.then_the_chart_is_visible();
    chart.when_i_press_home();
    chart.then_the_report_shows_its_period_revenue_and_income_items(report);
}

pub(super) fn right_reads_the_next_revenue_flow<D: ChartPanel>(
    mut chart: GallerySteps<D>,
    report: AnnualReport,
    flow: Flow,
) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_read_the_previous_revenue_flow(report, flow);
    chart.then_the_chart_is_visible();
    chart.then_the_first_guide_has_a_label();
    chart.then_the_previous_flow_is_shown(report, flow);
    chart.when_i_press_right();
    chart.then_the_guide_matches_the_next_flow(report, flow);
}

pub(super) fn right_after_the_last_flow_reads_automotive<D: ChartPanel>(
    mut chart: GallerySteps<D>,
    report: AnnualReport,
) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_read_the_final_revenue_flow(report);
    chart.then_the_chart_is_visible();
    chart.then_the_first_guide_has_a_label();
    chart.then_the_guide_matches_the_next_flow(report, Flow::ExpensesToOther);
    chart.when_i_press_right();
    chart.then_the_guide_reads_automotive(report);
}

pub(super) fn opening_chart_shows_april_visits<D: super::protocol::ChartGallery>(
    mut gallery: GallerySteps<D>,
) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.then_chart_opens();
    gallery.then_i_read_the_first_two_days_of_april();
    gallery.then_the_series_share_a_baseline();
    gallery.then_the_detail_has_no_preview_controls();
}

pub(super) fn updating_preview<D: super::protocol::ChartGallery>(
    mut gallery: GallerySteps<D>,
    input: Input,
) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_read_the_preview();
    gallery.then_i_found_chart();
    gallery.then_preview_tuesday_reads(7);
    gallery.when_i_update_the_preview(input);
    gallery.then_preview_tuesday_reads(9);
}

pub(super) fn resetting_preview<D: super::protocol::ChartGallery>(
    mut gallery: GallerySteps<D>,
    input: Input,
) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_update_the_preview(input);
    gallery.then_i_found_chart();
    gallery.then_preview_tuesday_reads(9);
    gallery.when_i_reset_the_preview();
    gallery.then_preview_tuesday_reads(7);
}

pub(super) fn returning_to_preview<D: super::protocol::ChartGallery>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_update_the_preview(Input::Pointer);
    gallery.then_i_found_chart();
    gallery.then_preview_tuesday_reads(9);
    gallery.when_i_reset_the_preview();
    gallery.then_preview_tuesday_reads(7);
    gallery.when_i_update_the_preview(Input::Keyboard);
    gallery.then_preview_tuesday_reads(9);
    gallery.when_i_reset_the_preview();
    gallery.then_preview_tuesday_reads(7);
    gallery.when_i_open_chart();
    gallery.then_the_detail_has_no_preview_controls();
    gallery.when_i_return_to_the_gallery();
    gallery.then_preview_tuesday_reads(7);
}

pub(super) fn replay_family<D: ChartPanel>(mut chart: GallerySteps<D>, example: Example) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.when_i_replay_the_visible_example(example);
    chart.then_chart_opens();
    chart.then_the_replay_arrow_leads_on_the_fixed_toolbar();
    chart.then_the_chart_keeps_its_values_and_position();
    chart.then_the_drawing_and_labels_repeat_the_opening();
}

pub(super) fn replay_after_scrolling<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.when_i_replay_away_from_products_and_return();
    chart.then_chart_opens();
    chart.then_the_replay_arrow_leads_on_the_fixed_toolbar();
    chart.then_the_chart_keeps_its_values_and_position();
    chart.then_the_drawing_and_labels_repeat_the_opening();
}

pub(super) fn replay_without_motion<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.when_i_replay_with_reduced_motion(Example::Radar);
    chart.then_chart_opens();
    chart.then_replay_finishes_immediately();
    chart.when_i_replay_with_reduced_motion(Example::PieWithLabels);
    chart.then_replay_finishes_immediately();
    chart.when_i_replay_with_reduced_motion(Example::BarFromLeft);
    chart.then_replay_finishes_immediately();
    chart.when_i_replay_with_reduced_motion(Example::Annual(AnnualReport::Year2025));
    chart.then_replay_finishes_immediately();
}

pub(super) fn replay<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_let_signups_and_devices_settle();
    chart.then_the_chart_is_ready_to_replay();
    chart.then_signups_and_all_device_segments_are_visible();
    chart.when_i_choose_replay();
    chart.then_signups_start_from_zero();
    chart.when_a_quarter_second_passes();
    chart.then_signups_reach(0.6836);
    chart.when_a_quarter_second_passes();
    chart.then_signups_reach(0.9375);
    chart.when_half_a_second_passes();
    chart.then_all_columns_return();
}

pub(super) fn replay_reduced_motion<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_view_revenue_with_reduced_motion();
    chart.then_the_chart_is_ready_to_replay();
    chart.then_january_revenue_is_visible();
    chart.when_i_choose_replay();
    chart.then_all_columns_return();
}

pub(super) fn replay_cash_flow<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_let_cash_flow_settle();
    chart.then_the_chart_is_ready_to_replay();
    chart.when_i_choose_replay();
    chart.when_half_a_second_passes();
    chart.then_losses_extend_downward();
    chart.when_half_a_second_passes();
    chart.then_all_columns_return();
    chart.then_losses_extend_downward();
}

pub(super) fn replay_at_the_final_pair<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_let_both_statements_settle();
    chart.then_the_chart_is_ready_to_replay();
    chart.then_both_statements_are_complete();
    chart.when_i_choose_replay();
    chart.then_both_statements_are_revealed_to(0.);
    chart.when_half_a_second_passes();
    chart.then_both_statements_are_revealed_to(0.9375);
    chart.when_half_a_second_passes();
    chart.then_both_statements_are_revealed_to(1.);
}

pub(super) fn replay_at_the_bottom<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_view_the_last_card();
    chart.then_the_chart_is_ready_to_replay();
    chart.when_i_choose_replay();
    chart.then_the_last_card_keeps_its_position_and_values();
    chart.when_half_a_second_passes();
    chart.then_the_last_card_keeps_its_position_and_values();
    chart.when_half_a_second_passes();
    chart.then_the_last_card_keeps_its_position_and_values();
}

pub(super) fn cash_flow_colors<D: super::protocol::ChartGeometry>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.when_i_compare_the_legend_with_the_cash_flow_readings();
    chart.then_chart_opens();
    chart.then_each_amount_uses_its_sign_color();
    chart.when_i_read_the_same_amounts_in_the_other_theme();
    chart.then_each_amount_uses_its_sign_color();
    chart.then_the_cash_flow_palette_survives_the_theme_change();
}

pub(super) fn cash_flow_at_both_widths<D: super::protocol::ChartGeometry>(
    mut chart: GallerySteps<D>,
) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.when_i_compare_cash_flow_across_the_column_break();
    chart.then_chart_opens();
    chart.then_surpluses_and_deficits_share_one_zero_line();
    chart.when_i_change_theme_and_repeat_the_comparison();
    chart.then_surpluses_and_deficits_share_one_zero_line();
    chart.then_both_themes_preserve_cash_flow();
}

pub(super) fn chart_card_heights<D: super::protocol::ChartGeometry>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_resize_the_gallery(super::protocol::GalleryWidth::Kit);
    chart.then_every_card_fits_its_row(2);
    chart.then_cards_fit_the_reference();
    chart.when_i_resize_the_gallery(super::protocol::GalleryWidth::Panel(607));
    chart.then_every_card_fits_its_row(1);
    chart.when_i_resize_the_gallery(super::protocol::GalleryWidth::Panel(608));
    chart.then_every_card_fits_its_row(2);
    chart.when_i_resize_the_gallery(super::protocol::GalleryWidth::Panel(903));
    chart.then_every_card_fits_its_row(2);
    chart.when_i_resize_the_gallery(super::protocol::GalleryWidth::Panel(904));
    chart.then_every_card_fits_its_row(3);
    chart.when_i_resize_the_gallery(super::protocol::GalleryWidth::Panel(1199));
    chart.then_every_card_fits_its_row(3);
    chart.when_i_resize_the_gallery(super::protocol::GalleryWidth::Panel(1200));
    chart.then_every_card_fits_its_row(4);
}

pub(super) fn visitors_series<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.then_chart_opens();
    gallery.when_i_read_visitors();
    gallery.then_each_day_has_two_independent_values();
    gallery.then_the_legend_identifies_both_curves();
    gallery.then_i_see_the_period_and_weekly_change();
    gallery.then_visitors_uses_the_theme_surface();
    gallery.then_the_curves_span_the_ruled_plot();
    gallery.when_i_compare_visitors_in_the_other_theme();
    gallery.then_the_appearance_changes();
    gallery.then_visitors_uses_the_theme_surface();
    gallery.then_the_curves_span_the_ruled_plot();
    gallery.then_the_legend_identifies_both_curves();
    gallery.then_each_day_has_two_independent_values();
}
pub(super) fn visitors_guide<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.then_chart_opens();
    gallery.when_i_point_to_may_16();
    gallery.then_i_read_both_values_for_may_16();
}

pub(super) fn visitors_guide_april_first<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.then_chart_opens();
    gallery.when_i_point_to_april_first();
    gallery.then_i_read_both_values_for_april_first();
}

pub(super) fn visitors_to_organic_search<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.when_i_point_to_may_16();
    gallery.then_chart_opens();
    gallery.then_i_read_both_values_for_may_16();
    gallery.when_i_point_inside_organic_search();
    gallery.then_only_the_organic_search_box_remains();
    gallery.then_the_sector_extends_and_its_neighbors_fade();
}

pub(super) fn moving_sectors<
    D: super::protocol::sector_motion::SectorPanel + super::protocol::hover::HoverPanel,
>(
    mut chart: GallerySteps<D>,
) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_move_between_sectors_and_return();
    chart.then_the_sectors_rise_and_settle_in_light_mode();
    chart.then_the_holes_and_plan_gaps_stay_inactive();
    chart.then_reduced_motion_selects_and_releases_immediately();
    chart.when_i_switch_the_gallery_theme();
    chart.when_i_move_between_sectors_and_return();
    chart.then_the_sectors_rise_and_settle_in_dark_mode();
    chart.then_the_holes_and_plan_gaps_stay_inactive();
    chart.then_reduced_motion_selects_and_releases_immediately();
}

pub(super) fn traffic_sources<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.then_chart_opens();
    gallery.when_i_inspect_traffic_sources();
    gallery.then_i_read_traffic_sources();
}

pub(super) fn browser_share<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.then_chart_opens();
    gallery.when_i_inspect_browser_share();
    gallery.then_i_read_browser_share();
}

pub(super) fn plan_mix<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.then_chart_opens();
    gallery.when_i_inspect_plan_mix();
    gallery.then_i_read_plan_mix();
}

pub(super) fn regional_revenue<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.then_chart_opens();
    gallery.when_i_inspect_regional_revenue();
    gallery.then_i_read_regional_revenue();
}
pub(super) fn shaded_downloads<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.when_i_read_the_bars(Example::GradientBarFromBottom);
    gallery.then_chart_opens();
    gallery.then_i_read_shaded_downloads();
}
pub(super) fn shaded_refunds<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.when_i_read_the_bars(Example::GradientBarFromTop);
    gallery.then_chart_opens();
    gallery.then_i_read_shaded_refunds();
}
pub(super) fn shaded_pages<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.when_i_read_the_bars(Example::GradientBarFromLeft);
    gallery.then_chart_opens();
    gallery.then_i_read_shaded_pages();
}
pub(super) fn shaded_products<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.when_i_read_the_bars(Example::GradientBarFromRight);
    gallery.then_chart_opens();
    gallery.then_i_read_shaded_products();
}
pub(super) fn shaded_sessions<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.when_i_read_the_bars(Example::PerBarGradient);
    gallery.then_chart_opens();
    gallery.then_i_read_shaded_sessions();
}
pub(super) fn shaded_orders<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.when_i_read_the_bars(Example::DiagonalGradient);
    gallery.then_chart_opens();
    gallery.then_i_read_shaded_orders();
}
pub(super) fn solid_regional_bars<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.when_i_read_the_bars(Example::RegionalBars);
    gallery.then_chart_opens();
    gallery.then_i_read_regional_bars();
}
pub(super) fn solid_monthly_orders<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.when_i_read_the_bars(Example::BarFromBottom);
    gallery.then_chart_opens();
    gallery.then_i_read_monthly_orders();
}
pub(super) fn solid_monthly_refunds<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.when_i_read_the_bars(Example::BarFromTop);
    gallery.then_chart_opens();
    gallery.then_i_read_monthly_refunds();
}
pub(super) fn solid_product_units<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.when_i_read_the_bars(Example::BarFromLeft);
    gallery.then_chart_opens();
    gallery.then_i_read_product_units();
}
pub(super) fn solid_page_views<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.when_i_read_the_bars(Example::BarFromRight);
    gallery.then_chart_opens();
    gallery.then_i_read_page_views();
}

pub(super) fn intraday_prices<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.then_chart_opens();
    gallery.when_i_read_the_intraday_prices();
    gallery.then_the_intraday_prices_match();
}

pub(super) fn daily_prices<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.then_chart_opens();
    gallery.when_i_read_the_daily_prices();
    gallery.then_the_daily_prices_match();
}

pub(super) fn narrow_daily_prices<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.then_chart_opens();
    gallery.when_i_read_the_narrow_prices();
    gallery.then_the_narrow_prices_match();
}

pub(super) fn wide_daily_prices<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.then_chart_opens();
    gallery.when_i_read_the_wide_prices();
    gallery.then_the_wide_prices_match();
}

pub(super) fn sparse_daily_prices<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.then_chart_opens();
    gallery.when_i_read_the_sparse_prices();
    gallery.then_the_sparse_prices_match();
}

pub(super) fn product_score<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.then_chart_opens();
    gallery.when_i_inspect_product_score();
    gallery.then_i_read_product_score();
}

pub(super) fn alpha_vs_beta<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.then_chart_opens();
    gallery.when_i_inspect_alpha_vs_beta();
    gallery.then_i_read_alpha_vs_beta();
}

pub(super) fn review_grades<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.then_chart_opens();
    gallery.when_i_inspect_review_grades();
    gallery.then_i_read_review_grades();
}

pub(super) fn beta_profile<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.then_chart_opens();
    gallery.when_i_inspect_beta_profile();
    gallery.then_i_read_beta_profile();
}

pub(super) fn radar_grid_colors<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.then_chart_opens();
    gallery.when_i_compare_the_radar_grids_in_both_appearances();
    gallery.then_each_grid_uses_its_theme_color();
}

pub(super) fn monthly_recurring<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.when_i_compare_the_months(Example::SmoothLine);
    gallery.then_chart_opens();
    gallery.then_i_read_recurring();
}

pub(super) fn monthly_conversion<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.when_i_compare_the_months(Example::StraightLine);
    gallery.then_chart_opens();
    gallery.then_i_read_conversion();
}

pub(super) fn monthly_subscriptions<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.when_i_compare_the_months(Example::SteppedLine);
    gallery.then_chart_opens();
    gallery.then_i_read_subscriptions();
}

pub(super) fn monthly_deploys<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.when_i_compare_the_months(Example::LineWithDots);
    gallery.then_chart_opens();
    gallery.then_i_read_deploys();
}

pub(super) fn monthly_active_users<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.when_i_compare_the_months(Example::SmoothArea);
    gallery.then_chart_opens();
    gallery.then_i_read_active_users();
}

pub(super) fn monthly_sessions<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.when_i_compare_the_months(Example::LinearArea);
    gallery.then_chart_opens();
    gallery.then_i_read_sessions();
}

pub(super) fn monthly_year_change<D: ChartPanel>(mut gallery: GallerySteps<D>) {
    gallery.given_i_find_chart_in_the_component_gallery();
    gallery.when_i_open_chart();
    gallery.when_i_compare_the_months(Example::GradientArea);
    gallery.then_chart_opens();
    gallery.then_i_read_year_change();
}

pub(super) fn compare_bar_cards<D: super::protocol::BarDetails>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_compare_regions_devices_and_signups();
    chart.then_i_read_regional_bars();
    chart.then_the_note_starts_below_the_finding();
    chart.then_each_stack_matches_the_device_table();
    chart.then_every_signup_column_has_rounded_ends();
}

pub(super) fn device_week<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_inspect_the_eight_daily_stacks();
    chart.then_each_stack_matches_the_device_table();
}

pub(super) fn device_last_stack<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_point_inside_april_first();
    chart.then_i_read_all_devices_and_the_total();
    chart.when_i_point_to_the_last_stack();
    chart.then_i_read_the_four_counts_for_april_eighth();
}

pub(super) fn device_tooltip<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.when_i_point_inside_april_first();
    chart.then_chart_opens();
    chart.then_i_read_all_devices_and_the_total();
}

pub(super) fn device_band<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.when_i_point_inside_april_first();
    chart.then_chart_opens();
    chart.then_the_guide_centers_on_april_first();
    chart.then_i_read_all_devices_and_the_total();
}

pub(super) fn device_exit<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.when_i_point_inside_april_first();
    chart.then_chart_opens();
    chart.then_i_read_all_devices_and_the_total();
    chart.when_i_move_to_the_date_strip();
    chart.then_the_device_guide_and_box_clear();
}

pub(super) fn device_legend<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.when_i_view_the_wide_device_card();
    chart.then_chart_opens();
    chart.then_the_device_legend_keeps_its_order_and_colors();
    chart.when_i_narrow_the_device_card();
    chart.then_the_device_legend_keeps_its_order_and_colors();
}

pub(super) fn candles_to_statements<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_view_the_candle_examples();
    chart.then_i_read_all_four_candle_variants();
    chart.when_i_scroll_to_the_annual_pair();
    chart.then_the_statements_follow_the_fourth_candle();
}

pub(super) fn annual_headlines<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_scroll_to_the_annual_pair();
    chart.then_each_period_has_its_own_flows();
    chart.then_each_headline_describes_automotive();
}

pub(super) fn chart_headline_styles<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_compare_headlines_in_both_appearances();
    chart.then_the_findings_stand_out_above_muted_notes();
}

pub(super) fn annual_captions<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_compare_the_statements_in_both_appearances();
    chart.then_both_years_have_their_own_labels();
}

pub(super) fn annual_narrow_captions<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_reduce_the_statement_width();
    chart.then_the_captions_stay_inside_each_plot();
    chart.when_i_replay_the_statements();
    chart.then_the_same_compact_captions_return();
    chart.when_i_point_to_every_compact_account();
    chart.then_the_readings_identify_each_account_and_amount();
}

pub(super) fn annual_numeric_fit<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_reduce_the_statement_width();
    chart.then_the_energy_change_uses_the_largest_fitting_size();
}

pub(super) fn annual_replayed_captions<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_replay_the_statements();
    chart.then_the_same_captions_return();
}

pub(super) fn visitors_to_traffic<D: super::protocol::ChartScroll>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_scroll_from_visitors_to_traffic_sources();
    chart.then_traffic_sources_follows_the_visitors_area();
}

pub(super) fn scroll_chart_rows<D: super::protocol::ChartScroll>(
    mut chart: GallerySteps<D>,
    width: u16,
    count: usize,
) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_scroll_through_the_panel_at(width);
    chart.then_each_group_contains_its_cards_in_order();
    chart.then_i_can_read_each_row(width, count);
    chart.then_the_last_bars_precede_the_first_line(width);
    chart.then_the_newer_statement_comes_first();
}

pub(super) fn revenue_scale<D: super::protocol::BarDetails>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_compare_january_and_february_revenue();
    chart.then_both_months_use_the_same_revenue_scale();
}
pub(super) fn signup_corners<D: super::protocol::BarDetails>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_inspect_the_january_signup_column();
    chart.then_the_rounded_column_represents_january_signups();
}
pub(super) fn downloads_emphasis<D: super::protocol::BarDetails>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_highlight_january_downloads();
    chart.when_i_move_to_february_downloads();
    chart.then_only_february_keeps_its_original_strength();
}

pub(super) fn chart_introduction<D: super::protocol::ReadGallery>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_read_the_introduction_and_controls();
    chart.then_i_read_the_chart_description_below_its_title();
    chart.then_the_gallery_excludes_editing_and_zoom();
}

pub(super) fn chart_two_columns<D: super::protocol::ReadGallery>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_set_the_panel_width(608);
    chart.when_i_scroll_through_the_card_footers();
    chart.then_visitors_and_diagonal_orders_span_both_columns();
    chart.then_each_note_follows_its_own_headline();
    chart.then_six_rules_separate_the_later_groups();
}

pub(super) fn narrow_the_gallery<D: super::protocol::Reflow>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_read_a_wide_gallery();
    chart.when_i_resize_to_the_reference();
    chart.then_every_card_fits_its_row(2);
    chart.then_the_plots_retain_the_reference_heights();
    chart.then_the_legends_and_dates_remain_inside_their_cards();
    chart.then_all_lines_fit_their_labels();
    chart.when_i_narrow_the_page_to_pairs();
    chart.then_i_still_read_every_device_date();
    chart.then_every_card_fits_its_row(2);
    chart.then_the_legends_and_dates_remain_inside_their_cards();
    chart.then_all_lines_fit_their_labels();
    chart.when_i_narrow_to_a_single_column();
    chart.then_every_card_fits_its_row(1);
    chart.then_the_legends_and_dates_remain_inside_their_cards();
    chart.then_all_lines_fit_their_labels();
    chart.when_i_read_the_final_income_statement();
    chart.then_the_final_income_statement_is_complete();
}

pub(super) fn bar_and_candle_grids<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_read_the_bar_and_candle_grids();
    chart.then_the_grid_marks_each_quarter_with_dashes();
    chart.then_each_axis_meets_the_origin();
}

pub(super) fn separate_months<D: super::protocol::Reflow>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_narrow_the_page_to_pairs();
    chart.then_the_gallery_has_the_requested_width(PageSize::Paired);
    chart.then_the_months_are_separate_and_unbroken();
    chart.when_i_resize_just_above_the_pair_threshold();
    chart.then_the_gallery_has_the_requested_width(PageSize::AbovePair);
    chart.then_the_months_are_separate_and_unbroken();
    chart.when_i_narrow_to_a_single_column();
    chart.then_the_gallery_has_the_requested_width(PageSize::Single);
    chart.then_the_months_are_separate_and_unbroken();
    chart.when_i_resize_to_the_reference();
    chart.then_every_card_fits_its_row(2);
    chart.then_the_months_are_separate_and_unbroken();
}
pub(super) fn moving_bars<D: super::protocol::bar_motion::BarMotion>(
    mut chart: GallerySteps<D>,
    examples: &[Example],
) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_follow_the_bar_categories(examples);
    chart.then_the_bands_follow_the_bars(examples, false);
    chart.when_i_switch_the_gallery_theme();
    chart.when_i_follow_the_bar_categories(examples);
    chart.then_the_bands_follow_the_bars(examples, true);
}

pub(super) fn moving_markers<D: super::protocol::hover::HoverPanel>(
    mut chart: GallerySteps<D>,
    examples: &[Example],
) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_move_between_values_and_leave(examples);
    chart.then_the_chart_is_light();
    chart.then_each_score_glides_with_its_ring(examples);
    chart.when_i_switch_the_gallery_theme();
    chart.when_i_move_between_values_and_leave(examples);
    chart.then_the_chart_is_dark();
    chart.then_each_score_glides_with_its_ring(examples);
}

pub(super) fn radar_clearance<
    D: super::protocol::hover::HoverPanel + super::protocol::ReadGallery,
>(
    mut chart: GallerySteps<D>,
) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_visit_the_radar_scores();
    chart.then_the_reading_clears_every_ring(false);
    chart.then_each_grade_and_dimension_remains_visible(PageSize::Reference);
    chart.when_i_switch_the_gallery_theme();
    chart.when_i_visit_the_radar_scores();
    chart.then_the_reading_clears_every_ring(true);
    chart.then_each_grade_and_dimension_remains_visible(PageSize::Reference);
    chart.when_i_set_the_panel_width(608);
    chart.when_i_visit_the_radar_scores();
    chart.then_the_reading_clears_every_ring(true);
    chart.then_each_grade_and_dimension_remains_visible(PageSize::Paired);
    chart.when_i_switch_the_gallery_theme();
    chart.when_i_visit_the_radar_scores();
    chart.then_the_reading_clears_every_ring(false);
    chart.then_each_grade_and_dimension_remains_visible(PageSize::Paired);
}

pub(super) fn point_boundary<D: super::protocol::hover::HoverPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_cross_the_june_july_boundary();
    chart.then_the_later_month_wins_the_tie();
}

pub(super) fn every_pointer<D: ChartPanel>(mut chart: GallerySteps<D>) {
    chart.given_i_find_chart_in_the_component_gallery();
    chart.when_i_open_chart();
    chart.then_chart_opens();
    chart.when_i_revisit_the_first_reading_on_each_card();
    chart.then_every_dismissed_reading_returns();
}
