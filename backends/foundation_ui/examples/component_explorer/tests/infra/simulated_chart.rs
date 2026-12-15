//! Identify Chart targets and send shared desktop input.

use foundation_ui_native::desktop::HeadlessDesktop;

use crate::chart::protocol::{AnnualReport, Example, Flow, IncomeItem, Input};
use crate::chart_desktop::reveal;

pub(crate) fn example_name(example: Example) -> &'static str {
    match example {
        Example::StackedArea => "area-stacked",
        Example::Pie => "pie",
        Example::Donut => "pie-donut",
        Example::PaddedDonut => "pie-pad-angle",
        Example::PieWithLabels => "pie-label",
        Example::Radar => "radar",
        Example::TwoWeekRadar => "radar-multiple",
        Example::RadarWithDots => "radar-dots",
        Example::RadarWithLines => "radar-lines-only",
        Example::Bar => "bar",
        Example::SignedBar => "signed",
        Example::StackedBar => "stacked",
        Example::RoundedBar => "bar-rounded",
        Example::BarFromBottom => "bar-bottom",
        Example::BarFromTop => "bar-top",
        Example::BarFromLeft => "bar-left",
        Example::BarFromRight => "bar-right",
        Example::NegativeBar => "bar-negative",
        Example::GradientBarFromBottom => "bar-gradient-bottom",
        Example::GradientBarFromTop => "bar-gradient-top",
        Example::GradientBarFromLeft => "bar-gradient-left",
        Example::GradientBarFromRight => "bar-gradient-right",
        Example::PerBarGradient => "bar-gradient-per-bar",
        Example::DiagonalGradient => "bar-gradient-diagonal",
        Example::SmoothLine => "line",
        Example::StraightLine => "line-linear",
        Example::SteppedLine => "line-step-after",
        Example::LineWithDots => "line-dots",
        Example::SmoothArea => "area",
        Example::LinearArea => "area-linear",
        Example::GradientArea => "area-gradient",
        Example::PartialArea => "area-in-progress",
        Example::Candles => "candles",
        Example::NarrowCandles => "candles-narrow",
        Example::WideCandles => "candles-wide",
        Example::InsetCandles => "candles-tick-margin",
        Example::Annual(AnnualReport::Year2025) => "flows",
        Example::Annual(AnnualReport::Year2024) => "flows-2024",
    }
}

pub(crate) fn plot_name(example: Example) -> String {
    format!("chart-{}-plot", example_name(example))
}

pub(crate) fn summary_name(example: Example) -> String {
    if example == Example::SignedBar {
        return "chart-visit-summary".to_owned();
    }
    format!("chart-{}-summary", example_name(example))
}

pub(crate) fn node_name(report: AnnualReport, item: IncomeItem) -> String {
    let key = match item {
        IncomeItem::Automotive => "bus_119884",
        IncomeItem::EnergyGenerationAndStorage => "bus_130929",
        IncomeItem::TotalRevenue => "total_rev",
        IncomeItem::GrossProfit => "gp",
        IncomeItem::CostOfRevenue => "cost_rev",
        IncomeItem::OtherGrossProfit => "other_f41",
        IncomeItem::OperatingIncome => "oper_inc",
        IncomeItem::OperatingExpenses => "oper_fee",
        IncomeItem::NetIncome => "ni",
        IncomeItem::IncomeTax => "inc_tax",
        IncomeItem::SalesAndAdministration => "sga",
        IncomeItem::ResearchAndDevelopment => "rd_exp",
        IncomeItem::OtherOperatingExpenses => "other_f42",
    };
    format!("chart-{}-{key}", example_name(Example::Annual(report)))
}

pub(crate) fn flow_name(report: AnnualReport, flow: Flow) -> String {
    format!(
        "chart-{}-flow-{}",
        example_name(Example::Annual(report)),
        flow.offset()
    )
}

pub(crate) fn increase_tuesday(host: &mut HeadlessDesktop, input: Input) -> bool {
    let name = "chart-update";
    reveal(host, name);
    let activated = match input {
        Input::Pointer => {
            let point = host
                .named_bounds(name)
                .expect("Find the update button")
                .center();
            host.pointer_press(point);
            host.pointer_release(point);
            true
        }
        Input::Keyboard => host.enter_named(name),
    };
    host.redraw();
    activated
}

pub(crate) fn reset(host: &mut HeadlessDesktop) -> bool {
    host.enter_named("chart-reset")
}
