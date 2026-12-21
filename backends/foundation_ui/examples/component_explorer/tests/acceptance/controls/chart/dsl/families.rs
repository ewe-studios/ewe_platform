//! Compare completed drawings with the replayed frames from the same open gallery.
use super::{ChartPanel, Example, GallerySteps};
use crate::chart::protocol::{FamilyDrawing, FamilyFrame, Motion};

impl<D: ChartPanel> GallerySteps<D> {
    pub(in crate::chart) fn when_i_replay_the_visible_example(&mut self, example: Example) {
        self.family = Some((
            example,
            self.gallery
                .replay_visible_chart(example, Motion::Normal)
                .expect("Replay the chart"),
        ));
    }
    pub(in crate::chart) fn when_i_replay_away_from_products_and_return(&mut self) {
        let example = Example::BarFromLeft;
        self.family = Some((
            example,
            self.gallery
                .replay_visible_chart(example, Motion::ReturnToChart)
                .expect("Replay while Top Products is outside the viewport"),
        ));
    }
    pub(in crate::chart) fn when_i_replay_with_reduced_motion(&mut self, example: Example) {
        self.family = Some((
            example,
            self.gallery
                .replay_visible_chart(example, Motion::Reduced)
                .expect("Replay with reduced motion"),
        ));
    }
    pub(in crate::chart) fn then_the_replay_arrow_leads_on_the_fixed_toolbar(&self) {
        let (_, run) = self.family.as_ref().unwrap();
        let button = &run.original;
        assert_eq!(button.label.as_deref(), Some("Replay"));
        assert_eq!(
            button.icon.as_deref(),
            Some("/explorer-media/rotate-cw.svg")
        );
        assert!(button.icon_leads);
        assert_eq!(button, &run.settled.control);
        for frame in &run.frames {
            assert_eq!(button, &frame.control);
        }
    }
    pub(in crate::chart) fn then_the_chart_keeps_its_values_and_position(&self) {
        let (_, run) = self.family.as_ref().unwrap();
        assert_ne!(run.settled.summary, "");
        for frame in &run.frames {
            assert_eq!(frame.summary, run.settled.summary);
            assert_eq!(frame.position, run.settled.position);
        }
    }
    pub(in crate::chart) fn then_the_drawing_and_labels_repeat_the_opening(&self) {
        let (example, run) = self.family.as_ref().unwrap();
        assert_eq!(run.frames.len(), 4);
        verify(*example, &run.settled, &run.settled, 1.);
        for (frame, progress) in run.frames.iter().zip([0., 0.683_593_75, 0.9375, 1.]) {
            verify(*example, &run.settled, frame, progress);
        }
        assert_eq!(run.frames.last().unwrap().drawing, run.settled.drawing);
    }
    pub(in crate::chart) fn then_replay_finishes_immediately(&self) {
        self.then_the_replay_arrow_leads_on_the_fixed_toolbar();
        self.then_the_chart_keeps_its_values_and_position();
        let (example, run) = self.family.as_ref().unwrap();
        assert_eq!(run.frames.len(), 1);
        let immediate = run.frames.first().unwrap();
        assert_eq!(immediate.drawing, run.settled.drawing);
        verify(*example, &run.settled, immediate, 1.);
    }
}

fn near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < 0.005,
        "observed {actual}, expected {expected}"
    );
}
fn grows(before: &[f32], after: &[f32], progress: f32) {
    assert_eq!(before.len(), 6);
    assert_eq!(after.len(), before.len());
    for (full, current) in before.iter().zip(after) {
        assert!(*full > 0.);
        near(current / full, progress);
    }
}
fn verify(example: Example, settled: &FamilyFrame, current: &FamilyFrame, progress: f32) {
    use FamilyDrawing::{Columns, Radial, Reveal, Sweep};
    let fade = ((progress - 0.7) / 0.3).max(0.);
    match (&settled.drawing, &current.drawing) {
        (
            Radial { distances, grid },
            Radial {
                distances: profile,
                grid: now,
            },
        ) => {
            assert_eq!(grid.len(), 10);
            assert_eq!(grid, now, "The six spokes and four rings must stay fixed");
            grows(distances, profile, progress);
        }
        (
            Sweep { starts, .. },
            Sweep {
                starts: now,
                leaders,
            },
        ) => {
            assert_eq!(starts.len(), 5);
            assert_eq!(starts.len(), now.len());
            for (start, visible) in starts.iter().zip(now) {
                near(*visible, start.min(progress));
            }
            assert_eq!(current.opacity.len(), 5);
            assert_eq!(leaders.len(), 5);
            for &[red, green, blue, alpha] in leaders {
                assert_eq!([red, green, blue], [0x88; 3]);
                near(f32::from(alpha), (85. * fade).floor());
            }
        }
        (Columns { lengths }, Columns { lengths: now }) => {
            grows(lengths, now, progress);
            assert_eq!(current.opacity.len(), 6);
        }
        (
            Reveal { .. },
            Reveal {
                fraction,
                dates,
                future,
            },
        ) => {
            near(*fraction, progress);
            match example {
                Example::Candles => assert_eq!(*dates, 40),
                Example::PartialArea => {
                    assert_eq!(*dates, 312);
                    near(future.unwrap(), 1. - (0.04 + 0.92 * 311. / 390.));
                }
                Example::Annual(_) => assert!(current.opacity.len() >= 26),
                _ => {}
            }
        }
        _ => panic!("The chart family changed"),
    }
    let opacity = if example == Example::PieWithLabels {
        fade
    } else {
        progress
    };
    assert_eq!(current.opacity.len(), settled.opacity.len());
    for (actual, full) in current.opacity.iter().zip(&settled.opacity) {
        near(*full, 1.);
        near(*actual, opacity);
    }
}
