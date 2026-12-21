//! Compare the visible radii and alpha channels with the Kit samples.
use super::{Example, GallerySteps};
use crate::chart::protocol::sector_motion::{Frame, SectorPanel, SectorVisit};
const CARDS: [Example; 4] = [
    Example::Pie,
    Example::Donut,
    Example::PaddedDonut,
    Example::PieWithLabels,
];

impl<D: SectorPanel> GallerySteps<D> {
    pub(in crate::chart) fn when_i_move_between_sectors_and_return(&mut self) {
        self.sector_motion = CARDS
            .into_iter()
            .map(|card| {
                self.gallery
                    .visit_sectors(card)
                    .expect("Point to the sectors")
            })
            .collect();
    }
    pub(in crate::chart) fn then_the_sectors_rise_and_settle_in_light_mode(&self) {
        self.check_sector_visits(false);
    }
    pub(in crate::chart) fn then_the_sectors_rise_and_settle_in_dark_mode(&self) {
        self.check_sector_visits(true);
    }
    fn check_sector_visits(&self, dark: bool) {
        assert_eq!(self.sector_motion.len(), CARDS.len());
        for (visit, card) in self.sector_motion.iter().zip(CARDS) {
            assert_eq!(visit.chart, card);
            assert_eq!(visit.dark, dark);
            check_travel(visit);
        }
    }
    pub(in crate::chart) fn then_the_holes_and_plan_gaps_stay_inactive(&self) {
        for visit in &self.sector_motion {
            if visit.chart != Example::Pie {
                check_rest(visit, visit.hole.as_ref().expect("Point inside ring hole"));
            }
            if visit.chart == Example::PaddedDonut {
                assert_eq!(visit.gaps.len(), 4);
                for gap in &visit.gaps {
                    check_rest(visit, gap);
                }
            }
        }
    }
    pub(in crate::chart) fn then_reduced_motion_selects_and_releases_immediately(&self) {
        for visit in &self.sector_motion {
            let [first, second] = readings(visit.chart);
            check_frame(visit, &visit.reduced, SELECT_SECOND);
            check_frame(visit, &visit.switched, SELECT_FIRST);
            assert_eq!(visit.reduced.tooltip.as_deref(), Some(second));
            assert_eq!(visit.switched.tooltip.as_deref(), Some(first));
            check_rest(visit, &visit.released);
        }
    }
}

fn readings(chart: Example) -> [&'static str; 2] {
    match chart {
        Example::Pie => ["Visitors 4820 (29.3%)", "Visitors 6930 (42.2%)"],
        Example::Donut => ["Share 63.4 (63.4%)", "Share 19.8 (19.8%)"],
        Example::PaddedDonut => ["Accounts 6420 (69.0%)", "Accounts 1830 (19.7%)"],
        Example::PieWithLabels => ["N. America 128400 (38.4%)", "Europe 96200 (28.8%)"],
        _ => panic!("No sector readings for {chart:?}"),
    }
}

// Each pair gives the extra radius in points and the retained opacity.
// The third pair applies to all other slices.
type State = [(f32, f32); 3];
const REST: State = [(0., 1.); 3];
const SELECT_SECOND: State = [(0., 0.65), (6., 1.), (0., 0.65)];
const SELECT_FIRST: State = [(6., 1.), (0., 0.65), (0., 0.65)];

fn check_rest(visit: &SectorVisit, frame: &Frame) {
    assert_eq!(frame.tooltip, None);
    check_frame(visit, frame, REST);
}
fn check_travel(v: &SectorVisit) {
    let [first, second] = readings(v.chart);
    check_rest(v, &v.rest);
    check_frame(v, &v.entry, REST);
    // At 60 ms the 180 ms spring has travelled 61.9 percent.
    // The entrance curve contributes 97.2 percent of this lift.
    check_frame(v, &v.rising, [(0., 0.660), (3.61, 0.865), (0., 0.660)]);
    check_frame(v, &v.selected, SELECT_SECOND);
    assert_eq!(v.selected.tooltip.as_deref(), Some(second));
    let crossing = [(3.714, 0.867), (2.286, 0.783), (0., 0.65)];
    check_frame(v, &v.crossing, crossing);
    assert_eq!(v.crossing.tooltip.as_deref(), Some(first));
    check_frame(v, &v.reversal, crossing);
    check_frame(
        v,
        &v.returning,
        [(1.814, 0.756), (4.186, 0.894), (0., 0.65)],
    );
    check_frame(v, &v.restored, SELECT_SECOND);
    assert_eq!(v.restored.tooltip.as_deref(), Some(second));
    check_frame(v, &v.leaving, [(0., 0.764), (1.543, 0.825), (0., 0.764)]);
    check_rest(v, &v.outside);
}
fn check_frame(visit: &SectorVisit, frame: &Frame, expected: State) {
    let (outer, inner, count) = match visit.chart {
        Example::Pie => (90., 0., 5),
        Example::Donut => (90., 58., 5),
        Example::PaddedDonut => (90., 56., 4),
        Example::PieWithLabels => (76., 48., 5),
        _ => unreachable!(),
    };
    assert_eq!(frame.slices.len(), count);
    for (i, s) in frame.slices.iter().enumerate() {
        let initial = &visit.rest.slices[i];
        let (lift, opacity) = expected[i.min(2)];
        let alpha = f32::from([255u8, 219, 184, 148, 112][i]) * opacity;
        assert!(
            (s.outer - (outer + lift)).abs() < 0.06,
            "{:?} lift {lift} {s:?}",
            visit.chart
        );
        assert!((s.inner - inner).abs() < 0.01, "{s:?}");
        assert!((s.start - initial.start).abs() < 0.002, "{s:?}");
        assert!((s.sweep - initial.sweep).abs() < 0.002, "{s:?}");
        assert_eq!(s.rgb, 0x0025_63eb);
        assert!(
            (f32::from(s.alpha) - alpha).abs() < 1.2,
            "{:?} alpha {alpha} {s:?}",
            visit.chart
        );
    }
}
