//! Check chart placement, bar directions, radar marks and flow shapes.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size};

use crate::chart::protocol::{AnnualReport, Example, Flow, IncomeItem, Input};
use crate::chart_desktop::{open, reveal};
use crate::simulated_chart::{
    example_name, flow_name, increase_tuesday, node_name, plot_name, reset,
};

const GROUPS: &[&[Example]] = &[
    &[Example::StackedArea],
    &[
        Example::Pie,
        Example::Donut,
        Example::PaddedDonut,
        Example::PieWithLabels,
    ],
    &[
        Example::Radar,
        Example::TwoWeekRadar,
        Example::RadarWithDots,
        Example::RadarWithLines,
    ],
    &[
        Example::Bar,
        Example::SignedBar,
        Example::StackedBar,
        Example::RoundedBar,
        Example::BarFromBottom,
        Example::BarFromTop,
        Example::BarFromLeft,
        Example::BarFromRight,
        Example::NegativeBar,
        Example::GradientBarFromBottom,
        Example::GradientBarFromTop,
        Example::GradientBarFromLeft,
        Example::GradientBarFromRight,
        Example::PerBarGradient,
        Example::DiagonalGradient,
    ],
    &[
        Example::SmoothLine,
        Example::StraightLine,
        Example::SteppedLine,
        Example::LineWithDots,
    ],
    &[
        Example::SmoothArea,
        Example::LinearArea,
        Example::GradientArea,
        Example::PartialArea,
    ],
    &[
        Example::Candles,
        Example::NarrowCandles,
        Example::WideCandles,
        Example::InsetCandles,
    ],
    &[
        Example::Annual(AnnualReport::Year2025),
        Example::Annual(AnnualReport::Year2024),
    ],
];

#[valtron_test]
async fn chart_cards_have_bounds_and_follow_group_order() {
    for server in [false, true] {
        let mut app = open(server).await;
        for width in [1320., 640.] {
            app.resize(size(px(width), px(760.)));
            let mut previous = None;
            for &group in GROUPS {
                let group_name = example_name(group[0]);
                let group_bounds = app
                    .named_bounds(&format!("chart-{group_name}-group"))
                    .expect("Named chart group");
                for &example in group {
                    let plot = plot_name(example);
                    let bounds = app
                        .named_bounds(&plot)
                        .unwrap_or_else(|| panic!("Missing {plot}"));
                    assert!(
                        bounds.size.height > px(0.) && bounds.size.width > px(0.),
                        "{example:?} at {width}"
                    );
                    let case = example_name(example);
                    let card = app
                        .named_bounds(&format!("chart-{case}-card"))
                        .expect("Named chart card");
                    assert!(
                        card.top() >= group_bounds.top() && card.bottom() <= group_bounds.bottom(),
                        "{case} at {width}"
                    );
                    let position = (card.top(), card.left());
                    assert!(
                        previous.is_none_or(|last| last < position),
                        "Order of {case} at {width}"
                    );
                    previous = Some(position);
                }
            }
        }
    }
}

#[valtron_test]
async fn chart_signed_bars_extend_from_the_same_zero() {
    for server in [false, true] {
        let mut app = open(server).await;
        let plot = plot_name(Example::SignedBar);
        reveal(&mut app, &plot);
        let positive = app.plot_mark_points(&plot, "chart-monday").unwrap();
        let negative = app.plot_mark_points(&plot, "chart-adjustment").unwrap();
        assert_eq!(positive[0].x, negative[0].x);
        assert!(positive[1].x > positive[0].x && negative[1].x < negative[0].x);
    }
}

#[valtron_test]
async fn chart_radar_updates_only_tuesday_and_reset_restores_the_series() {
    for server in [false, true] {
        let mut app = open(server).await;
        let radar = plot_name(Example::TwoWeekRadar);
        reveal(&mut app, &radar);
        let current = app.plot_mark_points(&radar, "chart-week").unwrap();
        let prior = app.plot_mark_points(&radar, "chart-prior").unwrap();
        assert_ne!(current, prior);
        for input in [Input::Pointer, Input::Keyboard] {
            assert!(increase_tuesday(&mut app, input), "{input:?}");
            reveal(&mut app, &radar);
            let changed = app.plot_mark_points(&radar, "chart-week").unwrap();
            assert_eq!(current[0], changed[0], "{input:?}");
            assert!(changed[1].x > current[1].x, "{input:?}");
            assert_eq!(current[2], changed[2], "{input:?}");
            assert_eq!(
                app.plot_mark_points(&radar, "chart-prior").as_ref(),
                Some(&prior),
                "{input:?}"
            );
            assert!(reset(&mut app));
            reveal(&mut app, &radar);
            assert_eq!(
                app.plot_mark_points(&radar, "chart-week").as_ref(),
                Some(&current),
                "{input:?}"
            );
        }
    }
}

#[valtron_test]
async fn chart_annual_reports_have_positive_node_and_ribbon_geometry() {
    for server in [false, true] {
        let mut app = open(server).await;
        for report in [AnnualReport::Year2025, AnnualReport::Year2024] {
            let plot = plot_name(Example::Annual(report));
            reveal(&mut app, &plot);
            for item in IncomeItem::ALL {
                let node = node_name(report, item);
                let rect = app
                    .plot_mark_points(&plot, &node)
                    .unwrap_or_else(|| panic!("Missing {node}"));
                assert_eq!(rect.len(), 4, "{node}");
                assert!(rect[2].x > rect[0].x && rect[2].y > rect[0].y, "{node}");
            }
            for flow in Flow::ALL {
                let name = flow_name(report, flow);
                let ribbon = app
                    .plot_mark_points(&plot, &name)
                    .unwrap_or_else(|| panic!("Missing {name}"));
                assert!(ribbon.len() >= 4, "{name}");
            }
        }
    }
}
