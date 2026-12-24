//! Compare painted prices with the approved story tables.
use super::GallerySteps;
use crate::chart::protocol::{ChartPanel, Example, Prices, Session};

fn table(heading: &str) -> impl Iterator<Item = Vec<&'static str>> {
    let text=include_str!(concat!(env!("CARGO_MANIFEST_DIR"),"/../../../../.workbenches/foundation_ui_platforms/stories/102-chart/checks/04-acceptance/values.md"));
    text.split_once(heading)
        .expect("Price table")
        .1
        .split("## ")
        .next()
        .unwrap()
        .lines()
        .filter(|s| s.starts_with("| "))
        .skip(2)
        .map(|s| s.trim_matches('|').split('|').map(str::trim).collect())
}
fn near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < 0.0001,
        "observed {actual}, expected {expected}"
    );
}
fn check_session_bands(prices: &Prices) {
    let spacing = prices.plot_width / 40.;
    let foreground = if prices.dark { 250. } else { 23. };
    for (bands, slot) in prices.bands.iter().zip([0.5, 4.5, 39.5]) {
        let [band] = bands.as_slice() else {
            panic!("Expected one session band at {slot}, got {bands:?}")
        };
        assert!((band.center - slot * spacing).abs() <= 0.5, "{band:?}");
        assert!(
            (band.width - (spacing * 0.6).min(30.)).abs() <= 0.5,
            "{band:?}"
        );
        assert!((band.opacity - 0.08).abs() <= 0.002, "{band:?}");
        assert!(
            (band.foreground * 255. - foreground).abs() <= 1.,
            "{band:?}"
        );
    }
    assert!(
        prices.bands[3].is_empty(),
        "Session band remains after exit"
    );
}
fn check_day(s: &Session, row: &[&str], slot: u16, width: f32) {
    let vertical = |label: &str| {
        0.04 + 0.92 * (206.92 - label.parse::<f32>().expect("Day value")) / (206.92 - 180.87)
    };
    near(s.center, (f32::from(slot) + 0.5) / 40.);
    near(s.width, width / 40.);
    near(s.open, vertical(row[1]));
    near(s.high, vertical(row[2]));
    near(s.low, vertical(row[3]));
    near(s.close, vertical(row[4]));
    let [red, green, _, _] = s.color.expect("Body fill").to_be_bytes();
    assert_eq!(
        green > red,
        vertical(row[4]) < vertical(row[1]),
        "{}",
        row[0]
    );
}
impl<D: ChartPanel> GallerySteps<D> {
    fn inspect_prices(&mut self, example: Example) {
        self.prices = Some(self.gallery.inspect_prices(example).expect("Read prices"));
    }
    fn prices(&self) -> &Prices {
        self.prices.as_ref().expect("Inspect prices")
    }
    pub(in crate::chart) fn when_i_read_the_intraday_prices(&mut self) {
        self.inspect_prices(Example::PartialArea);
    }
    pub(in crate::chart) fn when_i_read_the_daily_prices(&mut self) {
        self.inspect_prices(Example::Candles);
    }
    pub(in crate::chart) fn when_i_read_the_narrow_prices(&mut self) {
        self.inspect_prices(Example::NarrowCandles);
    }
    pub(in crate::chart) fn when_i_read_the_wide_prices(&mut self) {
        self.inspect_prices(Example::WideCandles);
    }
    pub(in crate::chart) fn when_i_read_the_sparse_prices(&mut self) {
        self.inspect_prices(Example::InsetCandles);
    }
    pub(in crate::chart) fn then_the_intraday_prices_match(&self) {
        let p = self.prices();
        let ink = if p.dark { 0x0a0a_0aff } else { 0xffff_ffff };
        assert_eq!(p.card_ink, Some(ink));
        assert_eq!(p.heading.as_deref(), Some("Intraday Price"));
        assert_eq!(p.period.as_deref(), Some("Today, in progress"));
        assert_eq!(
            p.finding.as_deref(),
            Some("Trending up by 1.1% since the open")
        );
        assert_eq!(
            p.note.as_deref(),
            Some("A pinned y axis, and room for the minutes still to come")
        );
        assert_eq!(p.ticks, ["09:30", "11:40", "13:50"]);
        assert!(p
            .trend
            .as_deref()
            .is_some_and(|s| s.ends_with("trending-up.svg")));
        assert!((p.grid_bottom - 3.).abs() <= 1., "bottom {}", p.grid_bottom);
        assert!(
            (p.tick_gap.expect("Opening time") - 3.).abs() <= 1.,
            "gap {:?}",
            p.tick_gap
        );
        assert_eq!(p.grid.len(), 5);
        assert!((p.grid[0].0 - 9.).abs() <= 1.);
        assert!(p.grid_pitch_difference <= 1.);
        assert!(p.grid[..4].iter().all(|(_, marks)| *marks > 1));
        assert_eq!(p.grid[4].1, 1);
        assert_eq!(p.width, Some(1.));
        assert_eq!(p.line.len(), 312);
        assert_eq!(p.resting_alpha.len(), 312);
        assert_eq!(
            p.resting_alpha.iter().filter(|&&alpha| alpha != 0).count(),
            0,
            "Permanent intraday markers"
        );
        let minutes = table("## Intraday Prices").collect::<Vec<_>>();
        assert_eq!(minutes.len(), 391);
        for (slot, (&(x, y), row)) in (0u16..).zip(p.line.iter().zip(minutes)) {
            near(x, f32::from(slot) / 390.);
            near(
                y,
                (19. + 212. * (150. - row[1].parse::<f32>().unwrap()) / (150. - 146.725)) / 234.,
            );
        }
        assert_eq!(p.first.as_deref(), Some("09:30\nPrice 148.39"));
        assert_eq!(p.last.as_deref(), Some("14:41\nPrice 150"));
        near(p.final_guide_x.expect("Last available minute"), 311. / 390.);
    }
    fn check_sessions(&self, variant: &str, width: f32, stride: usize) {
        let p = self.prices();
        assert_eq!(p.heading.as_deref(), Some("ACME Daily"));
        assert_eq!(
            p.period.as_deref(),
            Some(format!("Jun 2 – Jul 25 2025 · {variant}").as_str())
        );
        assert_eq!(
            p.finding.as_deref(),
            Some("Trending up by 2.5% over 40 sessions")
        );
        assert_eq!(
            p.note.as_deref(),
            Some("Closed at $185.97; ranged $180.87 – $206.92")
        );
        let rows = table("## Stock Prices").collect::<Vec<_>>();
        assert_eq!(rows.len(), 40);
        assert_eq!(p.sessions.len(), 40);
        check_session_bands(p);
        for (slot, (session, row)) in (0u16..).zip(p.sessions.iter().zip(&rows)) {
            check_day(session, row, slot, width);
        }
        assert_eq!(
            p.ticks,
            rows.iter()
                .skip(stride - 1)
                .step_by(stride)
                .map(|r| r[0])
                .collect::<Vec<_>>()
        );
        assert_eq!(
            p.first.as_deref(),
            Some("Jun 2\nOpen $181.36\nHigh $185.18\nLow $180.87\nClose $184.10")
        );
        assert_eq!(
            p.between.as_deref(),
            Some("Jun 6\nOpen $189.83\nHigh $190.63\nLow $188.50\nClose $190.42")
        );
        assert_eq!(
            p.last.as_deref(),
            Some("Jul 25\nOpen $187.45\nHigh $188.32\nLow $185.14\nClose $185.97")
        );
    }
    pub(in crate::chart) fn then_the_daily_prices_match(&self) {
        self.check_sessions("Daily", 0.8, 5);
    }
    pub(in crate::chart) fn then_the_narrow_prices_match(&self) {
        self.check_sessions("Narrow bodies", 0.5, 5);
    }
    pub(in crate::chart) fn then_the_wide_prices_match(&self) {
        self.check_sessions("Wide bodies", 1., 5);
    }
    pub(in crate::chart) fn then_the_sparse_prices_match(&self) {
        self.check_sessions("Every tenth label", 0.8, 10);
    }
}
