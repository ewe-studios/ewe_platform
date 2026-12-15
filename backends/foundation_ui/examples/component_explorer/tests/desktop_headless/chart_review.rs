//! Check the eight Chart groups through desktop input and painted paths.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::{explorer, type_into};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

const GROUPS: &[&[&str]] = &[
    &["area-stacked"],
    &["pie", "pie-donut", "pie-pad-angle", "pie-label"],
    &["radar", "radar-multiple", "radar-dots", "radar-lines-only"],
    &[
        "bar",
        "signed",
        "stacked",
        "bar-rounded",
        "bar-bottom",
        "bar-top",
        "bar-left",
        "bar-right",
        "bar-negative",
        "bar-gradient-bottom",
        "bar-gradient-top",
        "bar-gradient-left",
        "bar-gradient-right",
        "bar-gradient-per-bar",
        "bar-gradient-diagonal",
    ],
    &["line", "line-linear", "line-step-after", "line-dots"],
    &["area", "area-linear", "area-gradient", "area-in-progress"],
    &[
        "candles",
        "candles-narrow",
        "candles-wide",
        "candles-tick-margin",
    ],
    &["flows", "flows-2024"],
];

async fn open(server: bool) -> HeadlessDesktop {
    let mut app = explorer(server).await;
    assert!(app.enter_named("catalog-components"));
    type_into(&mut app, "component-search", "chart");
    assert!(app.enter_named("Chart"));
    app.redraw();
    app
}

fn reveal(app: &mut HeadlessDesktop, name: &str) {
    let viewport = app.named_bounds("panel-detail-scroll").unwrap();
    let bounds = app
        .named_bounds(name)
        .unwrap_or_else(|| panic!("Missing {name}"));
    app.scroll_event(ScrollEvent {
        position: viewport.center(),
        delta: ScrollDelta::Pixels(point(px(0.), viewport.center().y - bounds.center().y)),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Pointer,
    });
    app.redraw();
    let shown = app.named_bounds(name).unwrap();
    assert!(
        shown.top() >= viewport.top() && shown.bottom() <= viewport.bottom(),
        "{name} {shown:?} {viewport:?}"
    );
    assert!(
        shown.left() >= viewport.left() && shown.right() <= viewport.right(),
        "{name}"
    );
}

#[valtron_test]
async fn chart_groups_keep_reading_order_and_interactive_guides() {
    for server in [false, true] {
        let mut app = open(server).await;
        let tree = app.current_accessibility_tree().unwrap();
        for width in [1320., 640.] {
            app.resize(size(px(width), px(760.)));
            let mut previous = None;
            for &group in GROUPS {
                let group_bounds = app
                    .named_bounds(&format!("chart-{}-group", group[0]))
                    .expect("Named chart group");
                for &case in group {
                    let plot = format!("chart-{case}-plot");
                    let bounds = app
                        .named_bounds(&plot)
                        .unwrap_or_else(|| panic!("Missing {plot}"));
                    assert!(bounds.size.height > px(0.) && bounds.size.width > px(0.));
                    let card = app
                        .named_bounds(&format!("chart-{case}-card"))
                        .expect("Named chart card");
                    assert!(
                        card.top() >= group_bounds.top() && card.bottom() <= group_bounds.bottom(),
                        "{case}"
                    );
                    let position = (card.top(), card.left());
                    assert!(
                        previous.is_none_or(|last| last < position),
                        "Order of {case}"
                    );
                    previous = Some(position);
                }
            }
        }
        for &case in GROUPS.iter().copied().flatten() {
            let plot = format!("chart-{case}-plot");
            reveal(&mut app, &plot);
            assert!(app.focus_named(&plot), "{case}");
            app.press_key("home");
            let label = app
                .plot_guide_label(&plot)
                .unwrap_or_else(|| panic!("Guide for {case}"));
            let summary = if case == "signed" {
                "chart-visit-summary".to_owned()
            } else {
                format!("chart-{case}-summary")
            };
            let text = app.named_text(&summary).unwrap();
            if case.starts_with("candles") {
                assert!(text.contains("Monday: Open 3, High 9, Low 1, Close 7"));
            }
            assert!(
                text.contains(&label) && tree.contains(&label),
                "{case} {label}"
            );
            let point = app.plot_mark_points(&plot, "$guide").unwrap()[0];
            app.press_key("right");
            assert_ne!(app.plot_guide_label(&plot).as_ref(), Some(&label), "{case}");
            app.press_key("escape");
            assert!(app.plot_guide_label(&plot).is_none());
            app.pointer_hover(point);
            assert_eq!(app.plot_guide_label(&plot), Some(label), "{case}");
        }
    }
}

#[valtron_test]
async fn chart_signed_bars_and_radar_keep_prior_week_on_update_and_reset() {
    for server in [false, true] {
        let mut app = open(server).await;
        reveal(&mut app, "chart-signed-plot");
        let pos = app
            .plot_mark_points("chart-signed-plot", "chart-monday")
            .unwrap();
        let neg = app
            .plot_mark_points("chart-signed-plot", "chart-adjustment")
            .unwrap();
        assert_eq!(pos[0].x, neg[0].x);
        assert!(pos[1].x > pos[0].x && neg[1].x < neg[0].x);
        assert_eq!(
            app.named_text("chart-adjustment").as_deref(),
            Some("Adjustment: -3")
        );
        let radar = "chart-radar-multiple-plot";
        reveal(&mut app, radar);
        let current = app.plot_mark_points(radar, "chart-week").unwrap();
        let prior = app.plot_mark_points(radar, "chart-prior").unwrap();
        let summary = app.named_text("chart-radar-multiple-summary").unwrap();
        assert!(summary.contains("Current week") && summary.contains("Prior week"));
        assert_ne!(current, prior);
        for pointer in [true, false] {
            reveal(&mut app, "chart-update");
            if pointer {
                let p = app.named_bounds("chart-update").unwrap().center();
                app.pointer_press(p);
                app.pointer_release(p);
            } else {
                assert!(app.enter_named("chart-update"));
            }
            app.redraw();
            reveal(&mut app, radar);
            let changed = app.plot_mark_points(radar, "chart-week").unwrap();
            assert_eq!(current[0], changed[0]);
            assert!(changed[1].x > current[1].x);
            assert_eq!(current[2], changed[2]);
            assert_eq!(
                app.plot_mark_points(radar, "chart-prior").as_ref(),
                Some(&prior)
            );
            for name in [
                "chart-visit-summary",
                "chart-radar-multiple-summary",
                "chart-area-stacked-summary",
                "chart-line-summary",
            ] {
                let summary = app.named_text(name).unwrap();
                assert!(summary.contains("Tuesday: 9"), "{summary}");
                assert!(
                    app.current_accessibility_tree().unwrap().contains(&summary),
                    "{summary}"
                );
            }
            assert!(app.enter_named("chart-reset"));
            reveal(&mut app, radar);
            assert_eq!(
                app.plot_mark_points(radar, "chart-week").as_ref(),
                Some(&current)
            );
            assert!(app
                .named_text("chart-radar-multiple-summary")
                .unwrap()
                .contains("Tuesday: 7"));
        }
        assert!(app.enter_named("panel-back"));
        assert_eq!(
            app.named_text("gallery-chart-tuesday").as_deref(),
            Some("Tuesday: 7")
        );
    }
}

#[valtron_test]
async fn chart_annual_flow_guides_use_the_matching_report() {
    for server in [false, true] {
        let mut app = open(server).await;
        for (name, year, amount) in [
            ("chart-flows", 2025, 82056000000_u64),
            ("chart-flows-2024", 2024, 87604000000),
        ] {
            let plot = format!("{name}-plot");
            reveal(&mut app, &plot);
            assert!(app.focus_named(&plot));
            app.press_key("home");
            assert_eq!(
                app.plot_guide_label(&plot),
                Some(format!("Automotive to Total Revenue: {amount}"))
            );
            let summary = app.named_text(&format!("{name}-summary")).unwrap();
            assert!(summary.contains(&format!("{year} Annual (FY {year})")));
            for key in [
                "bus_119884",
                "bus_130929",
                "total_rev",
                "gp",
                "cost_rev",
                "other_f41",
                "oper_inc",
                "oper_fee",
                "ni",
                "inc_tax",
                "sga",
                "rd_exp",
                "other_f42",
            ] {
                let node = format!("{name}-{key}");
                let rect = app
                    .plot_mark_points(&plot, &node)
                    .unwrap_or_else(|| panic!("Missing {node}"));
                assert_eq!(rect.len(), 4);
                assert!(rect[2].x > rect[0].x && rect[2].y > rect[0].y);
                assert!(summary.contains(&app.named_text(&node).unwrap()));
            }
            for index in 0..12 {
                let flow = format!("{name}-flow-{index}");
                let ribbon = app
                    .plot_mark_points(&plot, &flow)
                    .unwrap_or_else(|| panic!("Missing {flow}"));
                assert!(ribbon.len() >= 4);
                assert_eq!(app.plot_guide_label(&plot), app.named_text(&flow));
                app.press_key("right");
            }
            assert_eq!(app.plot_guide_label(&plot).as_deref(), Some("Automotive"));
        }
    }
}

#[valtron_test]
async fn chart_styles_change_the_painted_geometry() {
    for server in [false, true] {
        let mut app = open(server).await;
        app.resize(size(px(640.), px(760.)));
        let mut points = |case: &str, mark: &str| {
            let plot = format!("chart-{case}-plot");
            reveal(&mut app, &plot);
            let origin = app.named_bounds(&plot).unwrap().origin;
            app.plot_mark_points(&plot, &format!("chart-{case}-{mark}"))
                .unwrap_or_else(|| panic!("Missing {case} {mark}"))
                .into_iter()
                .map(|p| p - origin)
                .collect::<Vec<_>>()
        };
        let pie = points("pie", "0");
        let ring = points("pie-donut", "0");
        assert!(ring.len() > pie.len());
        assert_ne!(ring[0], points("pie-pad-angle", "0")[0]);
        assert!(points("pie-label", "0-leader").len() >= 2);
        assert!(points("radar", "current-fill").len() >= 3);
        assert!(points("radar-dots", "current-mon").len() > 4);
        assert_eq!(points("radar-lines-only", "current").len(), 3);
        assert!(points("bar-rounded", "mon").len() > 4);
        for (case, vertical, positive) in [
            ("top", true, true),
            ("bottom", true, false),
            ("left", false, true),
            ("right", false, false),
        ] {
            for prefix in ["bar", "bar-gradient"] {
                let name = format!("{prefix}-{case}");
                let bar = points(&name, "mon");
                assert_eq!(
                    if vertical {
                        bar[2].y > bar[0].y
                    } else {
                        bar[2].x > bar[0].x
                    },
                    positive,
                    "{name}"
                );
                if prefix == "bar-gradient" {
                    assert!(points(&name, "mon-band-1").len() >= 3);
                }
            }
        }
        assert!(points("bar-negative", "tue")[1].x < points("bar-negative", "tue")[0].x);
        assert!(points("bar-gradient-per-bar", "tue-band-1").len() >= 3);
        let diagonal = points("bar-gradient-diagonal", "mon-band-1");
        assert!(diagonal
            .windows(2)
            .any(|p| p[0].x != p[1].x && p[0].y != p[1].y));
        let straight = points("line-linear", "series");
        assert!(points("line", "series").len() > straight.len());
        let stepped = points("line-step-after", "series");
        assert_eq!(stepped[0].y, stepped[1].y);
        assert_eq!(stepped[1].x, stepped[2].x);
        assert!(points("line-dots", "series-mon").len() > 4);
        assert!(points("area", "series").len() > points("area-linear", "series").len());
        assert!(points("area-gradient", "series-band-1").len() >= 3);
        assert!(
            points("area-in-progress", "series")
                .iter()
                .map(|p| p.x)
                .max()
                < points("area-linear", "series").iter().map(|p| p.x).max()
        );
        let mut candle_width = |case: &str| {
            let p = points(case, "mon");
            p[1].x - p[0].x
        };
        let normal = candle_width("candles");
        assert!(candle_width("candles-narrow") < normal);
        assert!(candle_width("candles-wide") > normal);
        assert!(
            points("candles-tick-margin", "mon-wick")[0].x > points("candles", "mon-wick")[0].x
        );
        assert!(app
            .plot_mark_points(
                "chart-radar-lines-only-plot",
                "chart-radar-lines-only-current-fill"
            )
            .is_none());
    }
}

// The desktop exposes painted positions. Check the color and opacity in its public drawing input.
#[test]
fn chart_gradients_change_opacity_and_preserve_per_bar_color() {
    use foundation_ui::components::{
        charts::{BarFill, BarOrigin},
        visuals::{BarChart, BarValue},
    };
    use foundation_ui_wire::drawing::Drawing;
    let render = |fill| {
        let chart = BarChart::new("visits", "summary", "Visits")
            .with_style(BarOrigin::Bottom, fill, false)
            .render(&[
                BarValue::new("mon", "Monday", 4),
                BarValue::new("tue", "Tuesday", 7),
            ]);
        chart
            .children
            .iter()
            .flat_map(|child| child.attributes.iter())
            .find_map(|(key, value)| {
                (key.name() == Some("drawing"))
                    .then(|| Drawing::from_attribute(value))
                    .flatten()
            })
            .expect("Valid bar geometry")
    };
    for fill in [BarFill::Gradient, BarFill::PerBar, BarFill::Diagonal] {
        let drawing = render(fill);
        let color = |name: &str| {
            drawing
                .marks
                .iter()
                .find(|mark| mark.name == name)
                .unwrap()
                .color
        };
        assert!(color("mon-band-0") & 0xff < color("mon-band-15") & 0xff);
        assert_eq!(
            color("mon-band-1") >> 8 != color("tue-band-1") >> 8,
            matches!(fill, BarFill::PerBar)
        );
    }
}
