//! Compare the visible daily series with the independently reviewed story table.
use super::{ChartPanel, GallerySteps};
impl<D: ChartPanel> GallerySteps<D> {
    pub(in crate::chart) fn when_i_read_visitors(&mut self) {
        self.daily = Some(self.gallery.daily_visits(false).expect("Read Visitors"));
    }
    pub(in crate::chart) fn when_i_compare_visitors_in_the_other_theme(&mut self) {
        self.initial_dark = self.daily.as_ref().map(|day| day.dark);
        self.daily = Some(
            self.gallery
                .daily_visits(true)
                .expect("Read Visitors after changing the theme"),
        );
    }
    pub(in crate::chart) fn then_the_appearance_changes(&self) {
        assert_eq!(self.initial_dark, Some(!self.daily.as_ref().unwrap().dark));
    }
    pub(in crate::chart) fn then_visitors_uses_the_theme_surface(&self) {
        let data = self.daily.as_ref().expect("Read Visitors");
        let ink = if data.dark { 0x0a0a_0aff } else { 0xffff_ffff };
        assert_eq!(data.card_ink, Some(ink));
    }
    pub(in crate::chart) fn then_the_curves_span_the_ruled_plot(&self) {
        let data = self.daily.as_ref().unwrap();
        for curve in [&data.desktop, &data.mobile] {
            assert!(
                (curve.stroke_points - 1.).abs() < f32::EPSILON,
                "stroke {} pt",
                curve.stroke_points
            );
            assert_eq!(curve.marker_colors.len(), 91);
            assert!(
                curve
                    .marker_colors
                    .iter()
                    .all(|color| color.to_be_bytes()[3] == 0),
                "Visible permanent marker"
            );
            assert!(
                (curve.radius - 4.).abs() < 0.5,
                "radius {} in {data:?}",
                curve.radius
            );
            assert!((curve.width - 1.).abs() < 0.005, "fraction {}", curve.width);
        }
        assert!((data.range - 212.).abs() < 1., "sample span {}", data.range);
        assert!(
            (data.tick_gap - 3.).abs() <= 1.,
            "tick gap {}",
            data.tick_gap
        );
        assert_eq!(data.grid.len(), 5, "{:?}", data.grid);
        for ((height, count), expected) in data.grid.iter().zip([81., 137., 192., 247., 303.]) {
            assert!((height - expected).abs() <= 2., "{:?}", data.grid);
            if expected < 303. {
                assert!(*count > 1);
            } else {
                assert_eq!(*count, 1);
            }
        }
        assert_eq!(data.tick_errors.len(), 11);
        assert!(
            data.tick_errors.iter().all(|v| v.abs() < 2.),
            "{:?}",
            data.tick_errors
        );
        for (measured, wanted) in [
            (data.period_top, 44.),
            (data.trend_top, 339.),
            (data.note_top, 362.),
        ] {
            assert!(
                (measured - wanted).abs() <= 3.,
                "{measured} versus {wanted}"
            );
        }
    }
    pub(in crate::chart) fn then_each_day_has_two_independent_values(&self) {
        let data = self.daily.as_ref().unwrap();
        let summary = self.opening.as_ref().unwrap().visitors.as_deref().unwrap();
        let table = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../.workbenches/foundation_ui_platforms/stories/102-chart/checks/04-acceptance/values.md"
        ));
        let records = table
            .split("## Daily Devices")
            .nth(1)
            .unwrap()
            .split("## Traffic Sources")
            .next()
            .unwrap()
            .lines()
            .filter(|line| {
                ["| Apr ", "| May ", "| Jun "]
                    .iter()
                    .any(|s| line.starts_with(s))
            })
            .collect::<Vec<_>>();
        assert_eq!(records.len(), 91);
        for (name, curve, col) in [("Desktop", &data.desktop, 2), ("Mobile", &data.mobile, 3)] {
            assert_eq!(curve.relative_heights.len(), 91);
            let [a, b, c] = [0, 1, 2].map(|i| {
                records[i]
                    .split('|')
                    .nth(col)
                    .unwrap()
                    .trim()
                    .parse::<f32>()
                    .unwrap()
            });
            // Repeating the left endpoint gives the first tangent half the forward difference.
            let midpoint = (8. * a + 9. * b - c) / 16.;
            assert!((curve.first_midpoint * 499. - midpoint).abs() < 0.1);
            for (row, ratio) in records.iter().zip(&curve.relative_heights) {
                let fields = row.split('|').map(str::trim).collect::<Vec<_>>();
                let count = fields[col].parse::<u16>().expect("Read daily count");
                let value = format!("{name} · {}: {count}", fields[1]);
                assert!(summary.split(". ").any(|part| part == value), "{value}");
                assert!(
                    (ratio - f32::from(count) / 499.).abs() < 0.001,
                    "{value} height ratio {ratio}"
                );
            }
        }
    }
    pub(in crate::chart) fn then_the_legend_identifies_both_curves(&self) {
        let data = self.daily.as_ref().unwrap();
        for (name, curve, rgb) in [
            ("Desktop", &data.desktop, 0x003b_82f6_u32),
            ("Mobile", &data.mobile, 0x001d_4ed8_u32),
        ] {
            assert_eq!(curve.label.as_deref(), Some(name));
            assert_eq!(curve.swatch, Some(rgb));
            assert_eq!(curve.stroke, Some(rgb << 8 | 0xff));
            assert_eq!(curve.fill, Some(rgb << 8 | 0x73));
            assert!((curve.angle - 180.).abs() < f32::EPSILON);
            assert_eq!(curve.fade, Some(rgb << 8));
        }
    }
    pub(in crate::chart) fn then_i_see_the_period_and_weekly_change(&self) {
        let data = self.daily.as_ref().unwrap();
        assert_eq!(data.title.as_deref(), Some("Visitors"));
        assert_eq!(data.period.as_deref(), Some("April – June 2025"));
        assert_eq!(
            data.trend.as_deref(),
            Some("Trending down by 19.4% this week")
        );
        assert_eq!(
            data.icon.as_deref(),
            Some("/explorer-media/trending-down.svg")
        );
        assert!(data.follows);
        assert_eq!(
            data.note.as_deref(),
            Some("37K visitors over the last three months")
        );
        assert_eq!(
            data.ticks,
            [
                "Apr 8", "Apr 16", "Apr 24", "May 2", "May 10", "May 18", "May 26", "Jun 3",
                "Jun 11", "Jun 19", "Jun 27"
            ]
        );
    }
    pub(in crate::chart) fn when_i_point_to_may_16(&mut self) {
        self.point_to_date("May 16");
    }

    pub(in crate::chart) fn when_i_point_to_april_first(&mut self) {
        self.point_to_date("Apr 1");
    }

    fn point_to_date(&mut self, date: &str) {
        self.visitor_guide = Some(self.gallery.inspect_visits(date).expect("Point at a date"));
    }

    pub(in crate::chart) fn then_i_read_both_values_for_may_16(&self) {
        self.check_guide([338., 169.], "May 16\nDesktop 338\nMobile 169");
    }

    pub(in crate::chart) fn then_i_read_both_values_for_april_first(&self) {
        self.check_guide([222., 111.], "Apr 1\nDesktop 222\nMobile 111");
    }

    fn check_guide(&self, counts: [f32; 2], tooltip: &str) {
        let guide = self.visitor_guide.as_ref().unwrap();
        assert_eq!(guide.heights.len(), 2);
        assert_eq!(guide.visible_dots, 2);
        assert!(guide.guide_offset.abs() < 0.5);
        assert!(guide.horizontal_spread < 0.5);
        for (height, value) in guide.heights.iter().zip(counts) {
            assert!((height - value / 499.).abs() < 0.001);
        }
        assert_eq!(guide.tooltip, tooltip);
    }
}
