//! Compare monthly examples with the independent Story 102 tables.
use super::{ChartPanel, Example, GallerySteps};
use crate::chart::protocol::{MonthlyCard, MonthlyCurve};
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn compare(curve: &MonthlyCurve, name: &str, values: [f32; 12], maximum: f32, ink: u32) {
    assert_eq!(curve.outline, Some(ink));
    assert_eq!(curve.values.len(), 12);
    assert_eq!(curve.heights.len(), 12);
    assert!(
        (curve.span - 1.).abs() < 0.001,
        "{name} span {}",
        curve.span
    );
    for (((month, amount), reading), height) in MONTHS
        .into_iter()
        .zip(values)
        .zip(&curve.values)
        .zip(&curve.heights)
    {
        assert_eq!(reading, &format!("{name} · {month}: {amount}"));
        assert!(
            (height - (2. + 212. * amount / maximum) / 240.).abs() < 0.004,
            "{reading} had height {height}"
        );
    }
}

pub(super) fn check_grid(grid: &[(f32, usize)], positions: [f32; 5]) {
    assert_eq!(grid.len(), 5, "{grid:?}");
    for (i, ((y, count), target)) in grid.iter().zip(positions).enumerate() {
        assert!((y - target).abs() <= 1., "{grid:?}");
        if i == 4 {
            assert_eq!(*count, 1);
        } else {
            assert!(*count > 1, "{grid:?}");
        }
    }
}
fn check_stroke(line: &MonthlyCurve, width: f32) {
    assert_eq!(line.point_centers.len(), 12);
    for (slot, center) in (0u16..).zip(&line.point_centers) {
        assert!(
            (center - f32::from(slot) / 11.).abs() < 0.001,
            "Month {slot} at {center}"
        );
    }
    assert!(
        (line.last_tick_height.expect("December tick") - 14.).abs() <= 1.,
        "{:?}",
        line.last_tick_height
    );
    assert!((line.stroke.expect("Line width") - width).abs() < 0.05);
    check_grid(&line.grid, [16., 71.5, 127., 182.5, 238.]);
}
fn check_area(curve: &MonthlyCurve, fill: u32) {
    check_stroke(curve, 1.);
    assert_eq!(curve.gradient, [] as [u32; 0]);
    assert!(curve.fade_angle.is_none());
    assert_eq!(curve.fill, Some(fill));
    assert!((curve.baseline.expect("Read baseline") - 2. / 240.).abs() < 0.004);
}
impl<D: ChartPanel> GallerySteps<D> {
    pub(in crate::chart) fn when_i_compare_the_months(&mut self, example: Example) {
        self.monthly = Some(
            self.gallery
                .inspect_month(example)
                .expect("Read monthly card"),
        );
    }
    fn month_card(
        &self,
        title: &str,
        period: &str,
        trend: &str,
        note: &str,
        january: &str,
        december: &str,
    ) -> &MonthlyCard {
        let card = self.monthly.as_ref().expect("Inspect a monthly card");
        assert_eq!(card.title.as_deref(), Some(title));
        if title != "Revenue vs Last Year" {
            assert!((card.december_x.expect("December guide") - 1.).abs() < 0.001);
        }
        assert_eq!(card.period.as_deref(), Some(period));
        assert_eq!(card.trend.as_deref(), Some(trend));
        let icon = if trend.contains("down") {
            "/explorer-media/trending-down.svg"
        } else {
            "/explorer-media/trending-up.svg"
        };
        assert_eq!(card.trend_icon.as_deref(), Some(icon));
        assert_eq!(card.footer_after, card.trend);
        assert_eq!(card.icon_after, card.trend_icon);
        assert_eq!(
            card.icon_color.as_deref(),
            Some(if trend.contains("down") {
                "#EF4444"
            } else {
                "#16A34A"
            })
        );
        assert!(
            (card.note_gap.expect("Read note spacing") - 3.).abs() <= 1.,
            "{title} note gap {:?}",
            card.note_gap
        );
        assert_eq!(card.note.as_deref(), Some(note));
        assert_eq!(card.january.as_deref(), Some(january));
        assert_eq!(card.december.as_deref(), Some(december));
        card
    }
    pub(in crate::chart) fn then_i_read_recurring(&self) {
        let card = self.month_card(
            "Monthly Recurring Revenue",
            "2025",
            "Trending up by 3.7% this month",
            "$53K MRR in December, up from $39K in January",
            "Jan\nMRR $39K",
            "Dec\nMRR $53K",
        );
        assert_eq!(card.ticks, ["Jan", "May", "Aug", "Dec"]);
        assert_eq!(card.amounts, ["$0", "$14K", "$28K", "$42K", "$56K"]);
        let line = single_curve(card);
        compare(
            line,
            "MRR",
            [
                39206., 40124., 41932., 43389., 44912., 46249., 47094., 48372., 49234., 50233.,
                51547., 53464.,
            ],
            53464.,
            0x3b82_f6ff,
        );
        assert_eq!(line.stroke_offsets.len(), MONTHS.len());
        for (month, (offset, expected)) in MONTHS.iter().zip(line.stroke_offsets.iter().zip([
            82.537, 78.897, 71.728, 65.950, 59.911, 54.610, 51.259, 46.191, 42.773, 38.812, 33.601,
            26.000,
        ])) {
            assert!(
                (offset - expected).abs() < 0.1,
                "{month} stroke at {offset}, expected {expected}"
            );
        }
        check_stroke(line, 2.);
        assert!(line.vertices > 12);
    }
    pub(in crate::chart) fn then_i_read_conversion(&self) {
        let line = single(self.month_card(
            "Conversion Rate",
            "2025",
            "Trending down by 3.2% this month",
            "Visitors who signed up; straight segments",
            "Jan\nConversion % 2.33",
            "Dec\nConversion % 3.31",
        ));
        compare(
            line,
            "Conversion %",
            [
                2.33, 2.56, 2.74, 2.65, 3., 3.01, 2.84, 2.89, 3.3, 3.25, 3.42, 3.31,
            ],
            3.42,
            0x1d4e_d8ff,
        );
        check_stroke(line, 2.);
        assert_eq!(line.vertices, 12);
    }
    pub(in crate::chart) fn then_i_read_subscriptions(&self) {
        let line = single(self.month_card(
            "Active Subscriptions",
            "2025",
            "Trending up by 1.7% this month",
            "Counts change on renewal day; step after",
            "Jan\nSubscriptions 1208",
            "Dec\nSubscriptions 1707",
        ));
        compare(
            line,
            "Subscriptions",
            [
                1208., 1270., 1306., 1360., 1392., 1438., 1499., 1542., 1584., 1625., 1679., 1707.,
            ],
            1707.,
            0x3b82_f6ff,
        );
        check_stroke(line, 2.);
        assert_eq!(line.vertices, 23);
        for (n, step) in (1_u16..).zip(line.path.windows(3).step_by(2)) {
            let x = f32::from(n) / 11.;
            assert!((step[0].0 - (x - 1. / 11.)).abs() < 0.001);
            assert!((step[1].0 - x).abs() < 0.001 && (step[2].0 - x).abs() < 0.001);
            assert!((step[1].1 - step[0].1).abs() < 0.05 && step[2].1 < step[1].1);
        }
    }
    pub(in crate::chart) fn then_i_read_deploys(&self) {
        let line = single(self.month_card(
            "Deploys",
            "Per month, 2025",
            "Trending up by 16.7% this month",
            "360 production deploys this year",
            "Jan\nDeploys 19",
            "Dec\nDeploys 35",
        ));
        compare(
            line,
            "Deploys",
            [19., 19., 29., 23., 42., 36., 27., 30., 39., 31., 30., 35.],
            42.,
            0x1e40_afff,
        );
        assert!(line.vertices > 12);
        assert_eq!(line.point_sizes.len(), 12);
        assert!(line.point_sizes.iter().all(|vertices| *vertices > 4));
        check_stroke(line, 2.);
        assert_eq!(line.point_extents.len(), 12);
        assert!(line.path.first().expect("January").0.abs() < 0.001);
        assert!((line.path.last().expect("December").0 - 1.).abs() < 0.001);
        for &(width, height) in &line.point_extents {
            assert!(
                (width - 8.).abs() < 0.1 && (height - 8.).abs() < 0.1,
                "Deploys dot {width} by {height}"
            );
        }
        assert!(line.fill.is_none());
    }
    pub(in crate::chart) fn then_i_read_active_users(&self) {
        let line = single(self.month_card(
            "Active Users",
            "2025",
            "Trending up by 1.3% this month",
            "Monthly active users; a flat fill",
            "Jan\nActive users 8921",
            "Dec\nActive users 11779",
        ));
        compare(
            line,
            "Active users",
            [
                8921., 9264., 9385., 9581., 9824., 10127., 10530., 10676., 11009., 11212., 11627.,
                11779.,
            ],
            11779.,
            0x3b82_f6ff,
        );
        check_area(line, 0x3b82_f64d);
        assert!(line.vertices > 24);
    }
    pub(in crate::chart) fn then_i_read_sessions(&self) {
        let line = single(self.month_card(
            "Sessions",
            "2025",
            "Trending down by 6.3% this month",
            "Straight segments between months",
            "Jan\nSessions 29237",
            "Dec\nSessions 38768",
        ));
        compare(
            line,
            "Sessions",
            [
                29237., 37784., 30855., 36687., 34461., 39670., 40487., 37920., 43989., 41273.,
                41381., 38768.,
            ],
            43989.,
            0x1d4e_d8ff,
        );
        check_area(line, 0x1d4e_d84d);
        assert_eq!(line.vertices, 24);
    }
    pub(in crate::chart) fn then_i_read_year_change(&self) {
        let card = self.month_card(
            "Revenue vs Last Year",
            "2025",
            "Trending up by 37.2% year over year",
            "Gradient fills fade to the baseline",
            "Jan\n2025 $38K\n2024 $32K\nChange +20.4%",
            "Dec\n2025 $62K\n2024 $41K\nChange +50.0%",
        );
        assert_eq!(
            card.years,
            [
                ("2025".to_owned(), 0x3b82_f6ff),
                ("2024".to_owned(), 0x93c5_fdff)
            ]
        );
        assert_eq!(card.december_dots, 2);
        assert_eq!(card.change_ink, Some(0x16a3_4aff));
        assert_eq!(card.curves.len(), 2);
        assert_eq!(card.ticks, MONTHS);
        compare(
            &card.curves[0],
            "2025",
            [
                38400., 40100., 43600., 46000., 47200., 47200., 45700., 47900., 52200., 54800.,
                57700., 61500.,
            ],
            61500.,
            0x3b82_f6ff,
        );
        compare(
            &card.curves[1],
            "2024",
            [
                31900., 32800., 33600., 34900., 35200., 34100., 33500., 34400., 36100., 37800.,
                39200., 41000.,
            ],
            61500.,
            0x93c5_fdff,
        );
        for (curve, ink) in card.curves.iter().zip([0x3b82_f600, 0x93c5_fd00]) {
            assert_eq!(curve.fill, Some(ink | 0x73));
            assert!((curve.baseline.unwrap() - 2. / 240.).abs() < 0.004);
            assert!((curve.stroke.unwrap() - 1.).abs() < 0.01);
            assert!((curve.fade_angle.unwrap() - 180.).abs() < 0.01);
            assert!((curve.span - 1.).abs() < 0.001);
            check_grid(&curve.grid, [16., 71.5, 127., 182.5, 238.]);
            assert_eq!(curve.gradient.first(), Some(&(ink | 0x73)));
            assert_eq!(curve.gradient.last(), Some(&ink));
            assert!(curve.gradient.windows(2).all(|pair| pair[0] > pair[1]));
        }
    }
}
fn single(card: &MonthlyCard) -> &MonthlyCurve {
    assert_eq!(card.amounts, [] as [String; 0]);
    assert_eq!(card.ticks, MONTHS);
    single_curve(card)
}
fn single_curve(card: &MonthlyCard) -> &MonthlyCurve {
    assert_eq!(card.december_dots, 1);
    assert_eq!(card.curves.len(), 1);
    &card.curves[0]
}
