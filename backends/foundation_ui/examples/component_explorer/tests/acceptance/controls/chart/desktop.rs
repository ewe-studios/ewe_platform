//! Register each scenario for both desktop delivery paths.

use foundation_core::valtron::valtron_test;

use super::{
    infra::drivers::desktop::{SimulatedChart, Viewport},
    protocol::{AnnualReport, Example, Flow, Input},
    spec,
};

macro_rules! register_case {
    ($server:literal, $viewport:ident, $name:ident, $scenario:ident $(, $arg:expr)*) => {
        #[valtron_test]
        async fn $name() {
            let driver = SimulatedChart::setup($server, Viewport::$viewport).await;
            spec::$scenario(crate::chart::dsl::GallerySteps::new(driver) $(, $arg)*);
        }
    };
}

macro_rules! chart_guides {
    ($server:literal, $name:ident, $example:expr) => {
        mod $name {
            use super::*;

            register_case!($server, Narrow, home, home_reads_the_first_guide, $example);
            register_case!($server, Narrow, right, right_changes_the_guide, $example);
            register_case!($server, Narrow, escape, escape_clears_the_guide, $example);
            register_case!(
                $server,
                Narrow,
                hover,
                hover_restores_the_first_guide,
                $example
            );
        }
    };
}

macro_rules! annual_report {
    ($server:literal, $name:ident, $report:ident, $($case:ident => $flow:ident),+ $(,)?) => {
        mod $name {
            use super::*;

            register_case!(
                $server, Default, home_reads_report, home_reads_annual_revenue_and_summary,
                AnnualReport::$report
            );
            $(register_case!(
                $server, Default, $case, right_reads_the_next_revenue_flow,
                AnnualReport::$report, Flow::$flow
            );)+
            register_case!(
                $server, Default, right_reads_automotive_node, right_after_the_last_flow_reads_automotive,
                AnnualReport::$report
            );
        }
    };
}

macro_rules! annual_reports {
    ($server:literal, $($case:ident => $flow:ident),+ $(,)?) => {
        annual_report!($server, annual_2025, Year2025, $($case => $flow),+);
        annual_report!($server, annual_2024, Year2024, $($case => $flow),+);
    };
}

macro_rules! chart_examples {
    ($server:literal) => {
        register_case!($server, Kit, radar_clearance, radar_clearance);
        register_case!(
            $server, Kit, monthly_bands, moving_bars,
            &[Example::Bar, Example::RegionalBars, Example::RoundedBar, Example::NegativeBar]
        );
        register_case!(
            $server, Kit, solid_bands, moving_bars,
            &[Example::BarFromBottom, Example::BarFromTop, Example::BarFromLeft, Example::BarFromRight]
        );
        register_case!(
            $server, Kit, gradient_bands, moving_bars,
            &[Example::GradientBarFromBottom, Example::GradientBarFromTop, Example::GradientBarFromLeft, Example::GradientBarFromRight]
        );
        register_case!(
            $server, Kit, custom_bands, moving_bars,
            &[Example::PerBarGradient, Example::DiagonalGradient]
        );
        register_case!(
            $server, Kit, stack_band, moving_bars,
            &[Example::StackedBar]
        );
        register_case!($server, Kit, point_boundary, point_boundary);
        register_case!($server, Narrow, every_pointer, every_pointer);
        register_case!(
            $server, Kit, moving_radar, moving_markers,
            &[
                Example::Radar, Example::TwoWeekRadar, Example::RadarWithDots, Example::RadarWithLines
            ]
        );
        register_case!(
            $server, Kit, moving_lines, moving_markers,
            &[
                Example::SmoothLine, Example::StraightLine, Example::SteppedLine, Example::LineWithDots
            ]
        );
        register_case!(
            $server, Kit, moving_areas, moving_markers,
            &[
                Example::SmoothArea, Example::LinearArea, Example::GradientArea
            ]
        );
        register_case!(
            $server, Kit, moving_traffic, moving_markers,
            &[
                Example::StackedArea, Example::PartialArea
            ]
        );
        register_case!($server, Kit, annual_captions, annual_captions);
        register_case!($server, Kit, annual_narrow_captions, annual_narrow_captions);
        register_case!($server, Kit, annual_numeric_fit, annual_numeric_fit);
        register_case!($server, PlatformText, annual_platform_captions, annual_narrow_captions);
        register_case!($server, Kit, annual_replayed_captions, annual_replayed_captions);
        register_case!($server, Kit, cash_flow_colors, cash_flow_colors);
        register_case!($server, Default, cash_flow_at_both_widths, cash_flow_at_both_widths);
        register_case!($server, Default, chart_card_heights, chart_card_heights);
        register_case!($server, Narrow, visitors_to_traffic, visitors_to_traffic);
        register_case!($server, Kit, chart_introduction, chart_introduction);
        register_case!($server, Default, chart_two_columns, chart_two_columns);
        register_case!($server, Default, chart_rows_607, scroll_chart_rows, 607, 38);
        register_case!($server, Default, chart_rows_608, scroll_chart_rows, 608, 20);
        register_case!($server, Default, chart_rows_904, scroll_chart_rows, 904, 17);
        register_case!($server, Default, chart_rows_1200, scroll_chart_rows, 1200, 11);
        register_case!($server, Kit, january_signups, january_signups);
        register_case!($server, Kit, revenue_scale, revenue_scale);
        register_case!($server, Kit, signup_corners, signup_corners);
        register_case!($server, Kit, downloads_emphasis, downloads_emphasis);
        register_case!($server, Kit, january_revenue, january_revenue);
        register_case!($server, Kit, january_cash_flow, january_cash_flow);
        register_case!($server, Kit, june_cash_flow, june_cash_flow);
        register_case!($server, Kit, trace_automotive, trace_automotive);
        register_case!($server, Kit, leave_for_ribbon, leave_for_ribbon);
        register_case!($server, Kit, switch_automotive, switch_automotive);
        register_case!($server, Kit, automotive_2025, automotive_tooltip, AnnualReport::Year2025);
        register_case!($server, Kit, automotive_2024, automotive_tooltip, AnnualReport::Year2024);
        register_case!($server, Kit, intraday_prices, intraday_prices);
        register_case!($server, Kit, bar_and_candle_grids, bar_and_candle_grids);
        register_case!($server, Kit, daily_prices, daily_prices);
        register_case!($server, Narrow, daily_prices_compact, daily_prices);
        register_case!($server, Kit, narrow_daily_prices, narrow_daily_prices);
        register_case!($server, Narrow, narrow_daily_prices_compact, narrow_daily_prices);
        register_case!($server, Kit, wide_daily_prices, wide_daily_prices);
        register_case!($server, Narrow, wide_daily_prices_compact, wide_daily_prices);
        register_case!($server, Kit, sparse_daily_prices, sparse_daily_prices);
        register_case!($server, Narrow, sparse_daily_prices_compact, sparse_daily_prices);
        register_case!($server, Kit, visitors_to_organic_search, visitors_to_organic_search);
        register_case!($server, Kit, moving_sectors, moving_sectors);
        register_case!($server, Kit, traffic_sources, traffic_sources);
        register_case!($server, Kit, browser_share, browser_share);
        register_case!($server, Kit, plan_mix, plan_mix);
        register_case!($server, Kit, regional_revenue, regional_revenue);
        register_case!($server, Kit, shaded_downloads, shaded_downloads);
        register_case!($server, Kit, shaded_refunds, shaded_refunds);
        register_case!($server, Kit, shaded_pages, shaded_pages);
        register_case!($server, Kit, shaded_products, shaded_products);
        register_case!($server, Kit, shaded_sessions, shaded_sessions);
        register_case!($server, Kit, shaded_orders, shaded_orders);
        register_case!($server, Kit, monthly_recurring, monthly_recurring);
        register_case!($server, Kit, monthly_conversion, monthly_conversion);
        register_case!($server, Kit, monthly_subscriptions, monthly_subscriptions);
        register_case!($server, Kit, monthly_deploys, monthly_deploys);
        register_case!($server, Kit, monthly_active_users, monthly_active_users);
        register_case!($server, Kit, monthly_sessions, monthly_sessions);
        register_case!($server, Kit, monthly_year_change, monthly_year_change);
        register_case!($server, Kit, solid_regional_bars, solid_regional_bars);
        register_case!($server, Kit, solid_monthly_orders, solid_monthly_orders);
        register_case!($server, Kit, solid_monthly_refunds, solid_monthly_refunds);
        register_case!($server, Kit, solid_product_units, solid_product_units);
        register_case!($server, Kit, solid_page_views, solid_page_views);
        register_case!($server, Kit, radar_grid_colors, radar_grid_colors);
        register_case!($server, Kit, beta_profile, beta_profile);
        register_case!($server, Kit, review_grades, review_grades);
        register_case!($server, Kit, alpha_vs_beta, alpha_vs_beta);
        register_case!($server, Kit, product_score, product_score);
        register_case!($server, Kit, visitors_series, visitors_series);
        register_case!($server, Kit, visitors_guide, visitors_guide);
        register_case!($server, Kit, visitors_guide_april_first, visitors_guide_april_first);
        register_case!($server, Kit, replay_visitors, replay_family, Example::StackedArea);
        register_case!($server, Kit, replay_line, replay_family, Example::SmoothLine);
        register_case!($server, Kit, replay_area, replay_family, Example::SmoothArea);
        register_case!($server, Kit, replay_intraday, replay_family, Example::PartialArea);
        register_case!($server, Kit, replay_candles, replay_family, Example::Candles);
        register_case!($server, Kit, replay_sweep, replay_family, Example::PieWithLabels);
        register_case!($server, Kit, replay_radar, replay_family, Example::Radar);
        register_case!($server, Kit, replay_amounts, replay_family, Example::BarFromLeft);
        register_case!($server, Kit, replay_captions, replay_family, Example::Annual(AnnualReport::Year2025));
        register_case!($server, Kit, replay_after_scrolling, replay_after_scrolling);
        register_case!($server, Kit, replay_without_motion, replay_without_motion);
        register_case!($server, Kit, replay, replay);
        register_case!($server, Tall, replay_at_the_final_pair, replay_at_the_final_pair);
        register_case!($server, Default, replay_at_the_bottom, replay_at_the_bottom);
        register_case!($server, Default, replay_reduced_motion, replay_reduced_motion);
        register_case!($server, Default, replay_cash_flow, replay_cash_flow);
        register_case!($server, Default, opening_chart_shows_april_visits, opening_chart_shows_april_visits);
        register_case!($server, Default, update_with_pointer, updating_preview, Input::Pointer);
        register_case!($server, Default, update_with_keyboard, updating_preview, Input::Keyboard);
        register_case!($server, Default, reset_after_pointer_update, resetting_preview, Input::Pointer);
        register_case!($server, Default, reset_after_keyboard_update, resetting_preview, Input::Keyboard);
        register_case!($server, Default, back_after_reset, returning_to_preview);

        chart_guides!($server, stacked_area, Example::StackedArea);
        chart_guides!($server, pie, Example::Pie);
        chart_guides!($server, donut, Example::Donut);
        chart_guides!($server, padded_donut, Example::PaddedDonut);
        chart_guides!($server, pie_with_labels, Example::PieWithLabels);
        chart_guides!($server, radar, Example::Radar);
        chart_guides!($server, two_week_radar, Example::TwoWeekRadar);
        chart_guides!($server, radar_with_dots, Example::RadarWithDots);
        chart_guides!($server, radar_with_lines, Example::RadarWithLines);
        chart_guides!($server, bar, Example::Bar);
        chart_guides!($server, signed_bar, Example::RegionalBars);
        register_case!($server, PlatformText, narrow_the_gallery, narrow_the_gallery);
        register_case!($server, PlatformText, separate_months, separate_months);
        register_case!($server, Kit, compare_bar_cards, compare_bar_cards);
        register_case!($server, Kit, device_week, device_week);
        register_case!($server, Kit, device_last_stack, device_last_stack);
        register_case!($server, Kit, device_tooltip, device_tooltip);
        register_case!($server, Kit, device_band, device_band);
        register_case!($server, Kit, device_exit, device_exit);
        register_case!($server, Kit, device_legend, device_legend);
        chart_guides!($server, stacked_bar, Example::StackedBar);
        chart_guides!($server, rounded_bar, Example::RoundedBar);
        chart_guides!($server, bar_from_bottom, Example::BarFromBottom);
        chart_guides!($server, bar_from_top, Example::BarFromTop);
        chart_guides!($server, bar_from_left, Example::BarFromLeft);
        chart_guides!($server, bar_from_right, Example::BarFromRight);
        chart_guides!($server, negative_bar, Example::NegativeBar);
        chart_guides!($server, gradient_bar_from_bottom, Example::GradientBarFromBottom);
        chart_guides!($server, gradient_bar_from_top, Example::GradientBarFromTop);
        chart_guides!($server, gradient_bar_from_left, Example::GradientBarFromLeft);
        chart_guides!($server, gradient_bar_from_right, Example::GradientBarFromRight);
        chart_guides!($server, per_bar_gradient, Example::PerBarGradient);
        chart_guides!($server, diagonal_gradient, Example::DiagonalGradient);
        chart_guides!($server, smooth_line, Example::SmoothLine);
        chart_guides!($server, straight_line, Example::StraightLine);
        chart_guides!($server, stepped_line, Example::SteppedLine);
        chart_guides!($server, line_with_dots, Example::LineWithDots);
        chart_guides!($server, smooth_area, Example::SmoothArea);
        chart_guides!($server, linear_area, Example::LinearArea);
        chart_guides!($server, gradient_area, Example::GradientArea);
        chart_guides!($server, partial_area, Example::PartialArea);
        chart_guides!($server, candles, Example::Candles);
        chart_guides!($server, narrow_candles, Example::NarrowCandles);
        chart_guides!($server, wide_candles, Example::WideCandles);
        chart_guides!($server, inset_candles, Example::InsetCandles);
        chart_guides!($server, flows_2025, Example::Annual(AnnualReport::Year2025));
        chart_guides!($server, flows_2024, Example::Annual(AnnualReport::Year2024));

        register_case!($server, Default, signed_adjustment, signed_bar_reports_the_negative_adjustment);
        register_case!($server, Default, radar_week_names, radar_summary_names_both_profiles);

        register_case!($server, Kit, candles_to_statements, candles_to_statements);
        register_case!($server, Kit, annual_headlines, annual_headlines);
        register_case!($server, Kit, chart_headline_styles, chart_headline_styles);
        annual_reports!(
            $server,
            right_reads_energy_revenue => EnergyRevenue,
            right_reads_revenue_to_gross_profit => RevenueToGrossProfit,
            right_reads_revenue_to_cost => RevenueToCost,
            right_reads_profit_to_operating_income => ProfitToOperatingIncome,
            right_reads_profit_to_expenses => ProfitToExpenses,
            right_reads_other_to_net_income => OtherToNetIncome,
            right_reads_operating_to_net_income => OperatingToNetIncome,
            right_reads_operating_to_tax => OperatingToTax,
            right_reads_expenses_to_sales => ExpensesToSales,
            right_reads_expenses_to_research => ExpensesToResearch,
            right_reads_expenses_to_other => ExpensesToOther,
        );
    };
}

mod desktop_local {
    use super::*;

    chart_examples!(false);
}

mod desktop_in_process_server {
    use super::*;

    chart_examples!(true);
}
