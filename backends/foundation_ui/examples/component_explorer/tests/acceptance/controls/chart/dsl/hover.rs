//! Expectations for the visible score rings and moving point markers.
use super::{Example, GallerySteps};
use crate::chart::protocol::hover::{Circle, HoverPanel, HoverTrace, Snapshot};

const BLUE: u32 = 0x003b_82f6;
const DEEP: u32 = 0x001d_4ed8;

fn series(chart: Example) -> &'static [u32] {
    match chart {
        Example::TwoWeekRadar | Example::StackedArea => &[BLUE, DEEP],
        Example::GradientArea => &[0x0093_c5fd, BLUE],
        Example::RadarWithLines | Example::StraightLine | Example::LinearArea => &[DEEP],
        Example::LineWithDots => &[0x001e_40af],
        Example::SmoothLine
        | Example::SteppedLine
        | Example::SmoothArea
        | Example::PartialArea
        | Example::Radar
        | Example::RadarWithDots => &[BLUE],
        _ => panic!("No moving marker on {chart:?}"),
    }
}

#[derive(Clone, Copy, Debug)]
enum Place {
    Start,
    Moving,
    End,
}

fn check_position(circle: &Circle, index: usize, place: Place) {
    let path = &circle.passage[index];
    match place {
        Place::Start => assert!(path.from < 1., "{path:?}"),
        Place::End => assert!(path.to < 1., "{path:?}"),
        Place::Moving => assert!(
            (path.progress - 0.821).abs() < 0.03 && path.deviation < 1.,
            "{path:?}"
        ),
    }
}

fn check_markers(trace: &HoverTrace, frame: &Snapshot, place: Place, opacity: f32) {
    let background = if trace.dark { 0x000a_0a0a } else { 0x00ff_ffff };
    for (i, &ink) in series(trace.chart).iter().enumerate() {
        // The tooltip also shows a solid key away from the marker path.
        let layers: Vec<_> = frame
            .circles
            .iter()
            .filter(|c| c.ink == ink && c.passage[i].deviation < 1.)
            .collect();
        let [ring, dot] = layers.as_slice() else {
            panic!("{:?} {place:?}: {frame:?}", trace.chart)
        };
        assert!(dot.size.iter().all(|d| (*d - 8.).abs() < 0.51), "{dot:?}");
        assert!((dot.radius - 4.).abs() < 0.01, "{dot:?}");
        assert!((dot.border - 1.).abs() < 0.1, "{dot:?}");
        assert_eq!(dot.stroke, background, "{dot:?}");
        assert!((dot.alpha - opacity).abs() < 0.025, "{dot:?}");
        assert!((ring.alpha - opacity * 0.2).abs() < 0.008, "{ring:?}");
        assert!((ring.radius - opacity * 10.).abs() < 0.02, "{ring:?}");
        assert!(
            ring.size
                .iter()
                .all(|d| (*d - 2. * ring.radius).abs() <= ring.pixel),
            "{ring:?}"
        );
        check_position(ring, i, place);
        check_position(dot, i, place);
    }
}

fn no_marker(trace: &HoverTrace, frame: &Snapshot) {
    assert!(
        !frame
            .circles
            .iter()
            .any(|c| series(trace.chart).contains(&c.ink)
                && c.passage.iter().any(|track| track.deviation < 1.)),
        "{:?} {frame:?}",
        trace.chart
    );
}

fn check_trace(t: &HoverTrace) {
    no_marker(t, &t.entry);
    check_markers(t, &t.growing, Place::Start, 0.972);
    check_markers(t, &t.first, Place::Start, 1.);
    check_markers(t, &t.moving, Place::Moving, 1.);
    check_markers(t, &t.reverse, Place::Moving, 1.);
    check_markers(t, &t.returned, Place::Start, 1.);
    check_markers(t, &t.second, Place::End, 1.);
    check_markers(t, &t.shrinking, Place::End, 0.675);
    check_markers(t, &t.returning, Place::End, 0.675);
    check_markers(t, &t.restored, Place::Start, 1.);
    no_marker(t, &t.outside);
    assert!(t.outside.tooltip.is_none());
    check_markers(t, &t.reduced_start, Place::Start, 1.);
    check_markers(t, &t.reduced_end, Place::End, 1.);
    no_marker(t, &t.reduced_exit);
    assert!(t.reduced_exit.tooltip.is_none());
    assert_eq!(t.reduced_start.tooltip, t.first.tooltip);
    assert_eq!(t.reduced_end.tooltip, t.second.tooltip);
    assert!(t.first.tooltip.is_some() && t.second.tooltip.is_some());
    assert_ne!(t.first.tooltip, t.second.tooltip);
    let count = match t.chart {
        Example::RadarWithDots => 6,
        Example::LineWithDots => 12,
        _ => 0,
    };
    assert_eq!(t.fixed_before.len(), count);
    assert_eq!(t.fixed_before, t.fixed_after);
    for dot in &t.fixed_after {
        assert!(dot.iter().all(|side| (*side - 8.).abs() < 0.5), "{dot:?}");
    }
    if t.chart == Example::RadarWithDots {
        assert_eq!(t.fixed, ["A", "B", "B", "A", "B", "C"]);
    }
    let Some(tips) = radar_labels(t.chart) else {
        return;
    };
    assert_eq!(t.first.tooltip.as_deref(), Some(tips[0]));
    assert_eq!(t.second.tooltip.as_deref(), Some(tips[1]));
}

fn radar_labels(chart: Example) -> Option<[&'static str; 2]> {
    Some(match chart {
        Example::Radar => ["Performance\nAlpha 88 / 100", "Reliability\nAlpha 81 / 100"],
        Example::TwoWeekRadar => [
            "Performance\nAlpha 88\nBeta 72",
            "Reliability\nAlpha 81\nBeta 90",
        ],
        Example::RadarWithDots => ["Alpha 88", "Alpha 81"],
        Example::RadarWithLines => ["Performance\nBeta 72", "Reliability\nBeta 90"],
        _ => return None,
    })
}
impl<D: HoverPanel> GallerySteps<D> {
    pub(in crate::chart) fn when_i_move_between_values_and_leave(&mut self, charts: &[Example]) {
        self.markers = charts
            .iter()
            .map(|&chart| {
                self.gallery
                    .follow_markers(chart)
                    .expect("Move between visible values")
            })
            .collect();
    }
    pub(in crate::chart) fn when_i_switch_the_gallery_theme(&mut self) {
        self.gallery
            .switch_marker_theme()
            .expect("Switch appearance");
    }
    pub(in crate::chart) fn then_each_score_glides_with_its_ring(&self, charts: &[Example]) {
        assert_eq!(self.markers.len(), charts.len());
        for (t, chart) in self.markers.iter().zip(charts) {
            assert_eq!(t.chart, *chart);
            check_trace(t);
        }
    }
    pub(in crate::chart) fn then_the_chart_is_dark(&self) {
        assert!(self.markers.iter().all(|t| t.dark));
    }
    pub(in crate::chart) fn then_the_chart_is_light(&self) {
        assert!(self.markers.iter().all(|t| !t.dark));
    }
}
impl<D: HoverPanel> GallerySteps<D> {
    pub(in crate::chart) fn when_i_visit_the_radar_scores(&mut self) {
        self.readings = [
            Example::Radar,
            Example::TwoWeekRadar,
            Example::RadarWithDots,
            Example::RadarWithLines,
        ]
        .into_iter()
        .flat_map(|card| {
            self.gallery
                .inspect_radar_scores(card)
                .expect("Point at radar scores")
        })
        .collect();
    }
    pub(in crate::chart) fn then_the_reading_clears_every_ring(&self, dark: bool) {
        assert_eq!(self.readings.len(), 12);
        for (tip, spoke) in self.readings.iter().zip([0, 1].into_iter().cycle()) {
            assert_eq!(tip.dark, dark);
            if tip.chart != Example::RadarWithDots {
                assert_eq!(
                    tip.label.as_deref(),
                    Some(radar_labels(tip.chart).expect("Radar label")[spoke])
                );
            }
            assert_eq!(tip.rings.len(), series(tip.chart).len(), "{tip:?}");
            for &(radius, clearance) in &tip.rings {
                assert!((radius - 10.).abs() < 0.01, "{tip:?}");
                assert!(clearance >= 0., "{tip:?}");
            }
        }
    }
    pub(in crate::chart) fn then_each_grade_and_dimension_remains_visible(
        &self,
        size: crate::chart::protocol::PageSize,
    ) {
        use crate::chart::protocol::PageSize;
        let expected = match size {
            PageSize::Reference => 886.,
            PageSize::Paired => 608.,
            _ => panic!("Unexpected radar page"),
        };
        let grades: Vec<_> = self
            .readings
            .iter()
            .filter(|tip| tip.chart == Example::RadarWithDots)
            .collect();
        assert_eq!(grades.len(), 6);
        for (tip, score) in grades.into_iter().zip([88, 81, 76, 92, 70, 64]) {
            assert!((tip.panel_width - expected).abs() < 0.5, "{tip:?}");
            assert_eq!(tip.label.as_ref(), Some(&format!("Alpha {score}")));
            for gaps in [&tip.label_gaps, &tip.badge_gaps] {
                assert_eq!(gaps.len(), 6, "{tip:?}");
                assert!(gaps.iter().all(|gap| *gap >= 0.), "{tip:?}");
            }
        }
    }
    pub(in crate::chart) fn when_i_cross_the_june_july_boundary(&mut self) {
        self.boundary = self
            .gallery
            .cross_midpoint()
            .expect("Point between June and July");
    }
    pub(in crate::chart) fn then_the_later_month_wins_the_tie(&self) {
        assert_eq!(
            self.boundary.each_ref().map(Option::as_deref),
            [
                Some("Jun\nConversion % 3.01"),
                Some("Jul\nConversion % 2.84"),
                Some("Jul\nConversion % 2.84")
            ]
        );
    }
}
impl<D: super::ChartPanel> GallerySteps<D> {
    pub(in crate::chart) fn when_i_revisit_the_first_reading_on_each_card(&mut self) {
        self.revisited = super::geometry::GROUPS
            .iter()
            .flat_map(|group| group.iter())
            .map(|&example| {
                let first = self
                    .gallery
                    .dismiss_first_mark(example)
                    .expect("Dismiss first reading");
                let after = self
                    .gallery
                    .revisit_first_mark(example)
                    .expect("Revisit first reading");
                (example, first, after)
            })
            .collect();
    }
    pub(in crate::chart) fn then_every_dismissed_reading_returns(&self) {
        assert_eq!(self.revisited.len(), 38);
        for (example, first, after) in &self.revisited {
            assert!(
                first.visible && first.first.is_some() && first.after_escape.is_none(),
                "{example:?}"
            );
            assert_eq!(first.first, after.label, "{example:?}");
        }
    }
}
