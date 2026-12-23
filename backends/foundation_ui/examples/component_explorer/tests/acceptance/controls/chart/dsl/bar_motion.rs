//! Compare category movement, mark paint and tooltips with the bar examples.
use super::{Example, GallerySteps};
use crate::chart::protocol::bar_motion::{Band, BarMotion, BarTrace, Frame};

fn first_label(chart: Example) -> &'static str {
    match chart {
        Example::Bar => "Jan\nRevenue 38400",
        Example::RegionalBars => "N. America\nRevenue 128400",
        Example::RoundedBar => "Jan\nSignups 437",
        Example::NegativeBar => "Jan 2025\nNet $9.0K",
        Example::StackedBar => "Apr 1\ndesktop 222\nmobile 111\ntablet 67\nwatch 28\ntotal 428",
        Example::BarFromBottom | Example::DiagonalGradient => "Jan\nOrders 1479",
        Example::BarFromTop | Example::GradientBarFromTop => "Jan\nRefunds 49",
        Example::BarFromLeft | Example::GradientBarFromRight => "Pro plan\nUnits 3240",
        Example::BarFromRight | Example::GradientBarFromLeft => "/pricing\nViews 18400",
        Example::GradientBarFromBottom => "Jan\nDownloads 2051",
        Example::PerBarGradient => "Jan\nSessions 29237",
        _ => panic!("No bar on {chart:?}"),
    }
}

fn band<'a>(t: &BarTrace, f: &'a Frame) -> &'a Band {
    let found = &f.bands;
    assert_eq!(
        found.len(),
        1,
        "{:?}: {:?}, {:?}",
        t.chart,
        f.bands,
        f.tooltip
    );
    let b = &found[0];
    let (top, bottom) = match t.chart {
        Example::Bar => (34., 20.),
        Example::RoundedBar => (36., 20.),
        _ => (0., 0.),
    };
    assert!(
        (b.length - (t.length - top - bottom)).abs() < 1.1,
        "{:?} {b:?}",
        t.chart
    );
    assert!(
        (b.across - (t.across + (top - bottom) / 2.)).abs() < 1.1,
        "{:?} {b:?}",
        t.chart
    );
    let stack = t.chart == Example::StackedBar;
    let width = if stack {
        t.stack_width
    } else {
        (t.pitch * 0.6).min(30.)
    };
    assert!((b.width - width).abs() < 1.1, "{b:?}, want {width}");
    let rgb = match (stack, t.dark) {
        (false, false) => 0x0017_1717,
        (false, true) => 0x00fa_fafa,
        (true, false) => 0,
        (true, true) => 0x00ff_ffff,
    };
    assert_eq!(b.rgb, rgb, "{b:?}");
    b
}

fn compare_ink(t: &BarTrace, frame: &Frame, focus: Option<(&Band, f32)>) {
    assert_eq!(frame.inks.len(), t.centers.len());
    for ((base, ink), at) in t.rest.inks.iter().zip(&frame.inks).zip(&t.centers) {
        let ratio = focus.map_or(1., |(b, weight)| {
            1. - 0.45 * weight * ((at - b.center).abs() / t.pitch).min(1.)
        });
        assert!(!base.stops.is_empty());
        assert_eq!(ink.stops.len(), base.stops.len());
        assert_eq!(ink.angle, base.angle);
        for (before, after) in base.stops.iter().zip(&ink.stops) {
            assert_eq!(before.rgb, after.rgb);
            assert!(
                (after.alpha - before.alpha * ratio).abs() < 0.024,
                "{:?} {at} {base:?} -> {ink:?}, ratio {ratio}",
                t.chart
            );
        }
    }
}
fn selected(t: &BarTrace, frame: &Frame, index: usize) {
    let b = band(t, frame);
    assert!(
        (b.center - t.centers[index]).abs() < 1.1,
        "{:?} {b:?} {:?}",
        t.chart,
        t.centers
    );
    let stack = t.chart == Example::StackedBar;
    let alpha = if stack {
        if t.dark {
            32. / 255.
        } else {
            16. / 255.
        }
    } else {
        0.08
    };
    assert!((b.alpha - alpha).abs() < 0.004);
    compare_ink(t, frame, (!stack).then_some((b, 1.)));
    let label = frame.tooltip.as_deref().expect("Read selected bar");
    if index == 0 {
        assert_eq!(label, first_label(t.chart));
    } else {
        assert_ne!(label, first_label(t.chart));
        match t.chart {
            Example::NegativeBar => assert_eq!(label, "Jun 2025\nNet -$900"),
            Example::StackedBar => assert_eq!(
                label,
                "Apr 2\ndesktop 97\nmobile 48\ntablet 29\nwatch 12\ntotal 186"
            ),
            Example::GradientBarFromBottom => assert_eq!(label, "Feb\nDownloads 1819"),
            _ => {}
        }
    }
}

fn check_bars(t: &BarTrace) {
    assert!(t.pitch > 0.);
    if matches!(
        t.chart,
        Example::GradientBarFromBottom
            | Example::GradientBarFromTop
            | Example::GradientBarFromLeft
            | Example::GradientBarFromRight
            | Example::PerBarGradient
            | Example::DiagonalGradient
    ) {
        assert!(t
            .rest
            .inks
            .iter()
            .all(|paint| paint.stops.len() == 2 && paint.angle.is_some()));
    }
    for f in [&t.rest, &t.outside, &t.cleared] {
        assert!(f.bands.is_empty(), "{:?} {f:?}", t.chart);
        assert!(f.tooltip.is_none());
        compare_ink(t, f, None);
    }
    for f in [&t.first, &t.returned, &t.instant] {
        selected(t, f, 0);
    }
    for f in [&t.second, &t.jumped] {
        selected(t, f, t.destination);
    }
    if t.chart != Example::StackedBar {
        for f in [&t.entering, &t.leaving] {
            let b = band(t, f);
            assert!(b.alpha > 0. && b.alpha < 0.08, "{b:?}");
            compare_ink(t, f, Some((b, b.alpha / 0.08)));
        }
        let moving = band(t, &t.moving);
        assert!(
            moving.center > t.centers[0] && moving.center < t.centers[t.destination],
            "{moving:?} {:?}",
            t.centers
        );
        compare_ink(t, &t.moving, Some((moving, 1.)));
        let reverse = band(t, &t.reversal);
        let returning = band(t, &t.returning);
        assert!(
            (reverse.center - moving.center).abs() < 1.1,
            "{reverse:?} {moving:?}"
        );
        assert!(
            returning.center < reverse.center && returning.center > t.centers[0],
            "{returning:?} {reverse:?}"
        );
        compare_ink(t, &t.returning, Some((returning, 1.)));
    }
}
impl<D: BarMotion> GallerySteps<D> {
    pub(in crate::chart) fn when_i_follow_the_bar_categories(&mut self, charts: &[Example]) {
        self.bands = charts
            .iter()
            .map(|&c| self.gallery.follow_bars(c).expect("Follow the bars"))
            .collect();
    }
    pub(in crate::chart) fn then_the_bands_follow_the_bars(&self, charts: &[Example], dark: bool) {
        assert_eq!(self.bands.len(), charts.len());
        for (trace, chart) in self.bands.iter().zip(charts) {
            assert_eq!(trace.chart, *chart);
            assert_eq!(trace.dark, dark);
            check_bars(trace);
        }
    }
}
