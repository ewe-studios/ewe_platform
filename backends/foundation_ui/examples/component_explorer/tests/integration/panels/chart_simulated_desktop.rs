//! Check painted Chart styles in the simulated desktop host.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size};

use crate::chart_desktop::{open, reveal};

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
