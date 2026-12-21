//! Check the four Kit examples against the approved category tables.
use super::{ChartPanel, Example, GallerySteps};
use crate::chart::protocol::RoundCard;

impl<D: ChartPanel> GallerySteps<D> {
    pub(in crate::chart) fn when_i_point_inside_organic_search(&mut self) {
        self.channel_move = Some(
            self.gallery
                .point_inside_channel("Organic Search")
                .expect("Point inside Organic Search"),
        );
    }
    pub(in crate::chart) fn then_only_the_organic_search_box_remains(&self) {
        let change = self.channel_move.as_ref().unwrap();
        assert_eq!(change.visitors_box, None);
        assert_eq!(change.traffic_box.as_deref(), Some("Visitors 6930 (42.2%)"));
    }
    pub(in crate::chart) fn then_the_sector_extends_and_its_neighbors_fade(&self) {
        let change = self.channel_move.as_ref().unwrap();
        assert_eq!(change.before.len(), 5);
        assert_eq!(change.after.len(), 5);
        let active = change
            .after
            .iter()
            .find(|s| s.channel == "Organic Search")
            .unwrap();
        for ((before, after), expected) in change.before.iter().zip(&change.after).zip([
            "Direct",
            "Organic Search",
            "Social",
            "Referral",
            "Email",
        ]) {
            assert_eq!(before.channel, expected);
            assert_eq!(after.channel, expected);
            if expected == "Organic Search" {
                assert!((after.radius - before.radius - 6.).abs() < 0.5);
                assert_eq!(after.opacity, before.opacity);
            } else {
                assert!(active.radius > after.radius, "{expected}");
                assert!(
                    after.opacity > 0 && after.opacity < before.opacity,
                    "{expected}"
                );
            }
        }
    }

    fn inspect_round(&mut self, example: Example) {
        self.round = Some(
            self.gallery
                .inspect_round_card(example)
                .expect("Inspect the round chart"),
        );
    }
    pub(in crate::chart) fn when_i_inspect_traffic_sources(&mut self) {
        self.inspect_round(Example::Pie);
    }
    pub(in crate::chart) fn when_i_inspect_browser_share(&mut self) {
        self.inspect_round(Example::Donut);
    }
    pub(in crate::chart) fn when_i_inspect_plan_mix(&mut self) {
        self.inspect_round(Example::PaddedDonut);
    }
    pub(in crate::chart) fn when_i_inspect_regional_revenue(&mut self) {
        self.inspect_round(Example::PieWithLabels);
    }
    pub(in crate::chart) fn then_i_read_traffic_sources(&self) {
        let card = self.check_round(
            "Traffic Sources",
            "Organic Search brings 42% of traffic",
            "16K visitors across five channels",
            "Visitors 4820 (29.3%)",
        );
        assert_eq!(card.center, Vec::<String>::new());
        check_slices(
            card,
            &[
                ("Direct", 4820.),
                ("Organic Search", 6930.),
                ("Social", 2140.),
                ("Referral", 1580.),
                ("Email", 960.),
            ],
            0.,
            90.,
            0.,
        );
    }
    pub(in crate::chart) fn then_i_read_browser_share(&self) {
        let card = self.check_round(
            "Browser Share",
            "Chrome leads by 44 points",
            "Share of sessions by browser family",
            "Share 63.4 (63.4%)",
        );
        assert_eq!(card.center, ["63%", "Chrome"]);
        assert_eq!(
            card.center_tooltip, None,
            "The ring hole must clear the guide"
        );
        check_slices(
            card,
            &[
                ("Chrome", 63.4),
                ("Safari", 19.8),
                ("Edge", 7.6),
                ("Firefox", 5.9),
                ("Other", 3.3),
            ],
            58.,
            90.,
            0.,
        );
    }
    pub(in crate::chart) fn then_i_read_plan_mix(&self) {
        let card = self.check_round(
            "Plan Mix",
            "31% of accounts are on a paid plan",
            "9.3K accounts in total",
            "Accounts 6420 (69.0%)",
        );
        assert_eq!(card.center, Vec::<String>::new());
        check_slices(
            card,
            &[
                ("Free", 6420.),
                ("Starter", 1830.),
                ("Pro", 940.),
                ("Enterprise", 120.),
            ],
            56.,
            90.,
            0.04,
        );
    }
    pub(in crate::chart) fn then_i_read_regional_revenue(&self) {
        let card = self.check_round(
            "Revenue by Region",
            "$225K of $334K comes from the two largest regions",
            "Recognized revenue, in US dollars",
            "N. America 128400 (38.4%)",
        );
        assert_eq!(card.center, Vec::<String>::new());
        check_slices(
            card,
            &[
                ("N. America", 128_400.),
                ("Europe", 96200.),
                ("APAC", 71500.),
                ("LatAm", 23800.),
                ("Middle East", 14100.),
            ],
            48.,
            76.,
            0.,
        );
    }
    fn check_round(&self, title: &str, finding: &str, note: &str, tooltip: &str) -> &RoundCard {
        let card = self.round.as_ref().unwrap();
        assert_eq!(card.title.as_deref(), Some(title));
        assert_eq!(
            card.period.as_deref(),
            Some(if title == "Revenue by Region" {
                "Q2 2025"
            } else {
                "June 2025"
            })
        );
        assert_eq!(card.finding.as_deref(), Some(finding));
        assert_eq!(card.note.as_deref(), Some(note));
        assert_eq!(card.pointer.as_deref(), Some(tooltip));
        assert!((card.lift - 6.).abs() < 0.5, "{} lift", card.lift);
        assert!(card.neighbor.is_some_and(|color| color & 0xff < 0xdb));
        card
    }
}

fn check_slices(card: &RoundCard, items: &[(&str, f32)], inner: f32, outer: f32, gap: f32) {
    let total = items.iter().map(|x| x.1).sum::<f32>();
    assert_eq!(card.wedges.len(), items.len());
    let mut angle = gap / 2.;
    for ((w, (name, value)), ink) in card.wedges.iter().zip(items).zip([
        0x2563_ebff,
        0x2563_ebdb,
        0x2563_ebb8,
        0x2563_eb94,
        0x2563_eb70,
    ]) {
        assert_eq!(w.reading, Some(format!("{name}: {value}")));
        assert_eq!(w.legend.as_deref(), Some(*name));
        assert_eq!(w.fill, Some(ink));
        if card.title.as_deref() == Some("Revenue by Region") {
            assert!(w.leader >= 3);
            assert_eq!(w.swatch, None);
        } else {
            assert_eq!(w.swatch, Some(ink));
        }
        let arc = std::f32::consts::TAU * value / total;
        assert!((w.outer - outer).abs() < 0.5, "{name} outer {}", w.outer);
        assert!((w.inner - inner).abs() < 0.5, "{name} inner {}", w.inner);
        assert!((w.start - angle).abs() < 0.002, "{name} start {}", w.start);
        assert!(
            (w.sweep + gap - arc).abs() < 0.002,
            "{name} sweep {}",
            w.sweep
        );
        angle += arc;
    }
}
