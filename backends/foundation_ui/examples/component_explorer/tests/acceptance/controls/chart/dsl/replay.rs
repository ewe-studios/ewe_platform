//! Compare the replay with the user's settled gallery.
use super::{ChartPanel, Example, GallerySteps};
use crate::chart::protocol::{Motion, ReplayFrame};
use std::time::Duration;

pub(super) struct Playback {
    example: Example,
    control: crate::chart::protocol::ReplayControl,
    before: ReplayFrame,
    current: Option<ReplayFrame>,
}
impl<D: ChartPanel> GallerySteps<D> {
    fn settle(&mut self, example: Example, motion: Motion) {
        let before = self
            .gallery
            .settle(example, motion)
            .expect("Settle the visible chart");
        let control = self.gallery.replay_control().expect("Find Replay");
        self.playback = Some(Playback {
            example,
            control,
            before,
            current: None,
        });
    }
    pub(in crate::chart) fn then_the_chart_is_ready_to_replay(&self) {
        let state = self.playback.as_ref().expect("Read the settled plot");
        let control = &state.control;
        let before = &state.before;
        let example = state.example;
        assert_eq!(control.label.as_deref(), Some("Replay"));
        assert_eq!(
            control.icon.as_deref(),
            Some("/explorer-media/rotate-cw.svg")
        );
        assert!(control.icon_leads);
        assert!(before.offset.abs() > 0.);
        if !matches!(example, Example::Annual(_)) {
            assert_eq!(before.columns.len(), 12);
            assert!(before.columns.iter().all(|n| n.abs() > 0.));
        }
    }
    pub(in crate::chart) fn when_i_view_the_last_card(&mut self) {
        self.settle(
            Example::Annual(crate::chart::protocol::AnnualReport::Year2024),
            Motion::Normal,
        );
    }
    pub(in crate::chart) fn then_the_last_card_keeps_its_position_and_values(&self) {
        let (before, _) = self.comparison();
        assert!(before.summary.contains("2024 Annual (FY 2024)"));
        assert_eq!(before.reports.len(), 2);
        self.then_both_statements_are_visible();
    }
    fn then_both_statements_are_visible(&self) {
        let (a, b) = self.comparison();
        assert_eq!(b.reports.len(), 2);
        for (before, after) in a.reports.iter().zip(&b.reports) {
            assert!(
                after.card_visible && (after.card_height - 400.).abs() < 1.,
                "{after:?}"
            );
            assert_eq!(before.location, after.location);
            assert_eq!(before.summary, after.summary);
            assert!((after.bottom - 855.).abs() <= 2., "{after:?}");
        }
    }
    pub(in crate::chart) fn when_i_let_both_statements_settle(&mut self) {
        self.settle(
            Example::Annual(crate::chart::protocol::AnnualReport::Year2025),
            Motion::Normal,
        );
    }
    pub(in crate::chart) fn then_both_statements_are_complete(&self) {
        let reports = &self
            .playback
            .as_ref()
            .expect("Read both statements")
            .before
            .reports;
        assert_eq!(reports.len(), 2);
        assert!(
            reports.iter().all(|r| (r.bottom - 1354.).abs() <= 2.),
            "{reports:?}"
        );
        assert_ne!(reports[0].summary, reports[1].summary);
        assert!(reports.iter().all(|r| (r.revealed - 1.).abs() < 0.001));
    }
    pub(in crate::chart) fn then_both_statements_are_revealed_to(&self, fraction: f32) {
        let (a, b) = self.comparison();
        assert_eq!(b.reports.len(), 2);
        for report in &b.reports {
            assert!(
                report.card_visible && (report.card_height - 400.).abs() < 1.,
                "{report:?}"
            );
        }
        for (before, after) in a.reports.iter().zip(&b.reports) {
            assert_eq!(before.summary, after.summary);
            assert_eq!(before.location, after.location);
            assert!((before.width - after.width).abs() < 0.001);
            assert!((after.revealed - fraction).abs() < 0.002, "{after:?}");
        }
    }
    pub(in crate::chart) fn when_i_let_signups_and_devices_settle(&mut self) {
        self.settle(Example::RoundedBar, Motion::Normal);
    }
    pub(in crate::chart) fn then_signups_and_all_device_segments_are_visible(&self) {
        let frame = &self.playback.as_ref().unwrap().before;
        assert_eq!(
            frame.device_row_offset,
            Some(0.),
            "Both plots must be visible on the same row"
        );
        assert_eq!(frame.stack.len(), 32);
        assert!(frame.stack.iter().all(|height| *height > 0.));
        assert!(frame.summary.contains("Jan: 437"));
    }
    pub(in crate::chart) fn when_i_view_revenue_with_reduced_motion(&mut self) {
        self.settle(Example::Bar, Motion::Reduced);
    }
    pub(in crate::chart) fn then_january_revenue_is_visible(&self) {
        assert!(self
            .playback
            .as_ref()
            .unwrap()
            .before
            .summary
            .contains("Jan: 38400"));
    }
    pub(in crate::chart) fn when_i_let_cash_flow_settle(&mut self) {
        self.settle(Example::NegativeBar, Motion::Normal);
    }
    pub(in crate::chart) fn when_i_choose_replay(&mut self) {
        let state = self.playback.as_mut().expect("Settle a chart");
        state.current = Some(self.gallery.replay(state.example).expect("Activate Replay"));
    }
    fn advance(&mut self, time: Duration) {
        let state = self.playback.as_mut().expect("Settle a chart");
        state.current = Some(
            self.gallery
                .advance(state.example, time)
                .expect("Wait for the drawing"),
        );
    }
    pub(in crate::chart) fn when_a_quarter_second_passes(&mut self) {
        self.advance(Duration::from_millis(250));
    }
    pub(in crate::chart) fn when_half_a_second_passes(&mut self) {
        self.advance(Duration::from_millis(500));
    }
    fn comparison(&self) -> (&ReplayFrame, &ReplayFrame) {
        let state = self.playback.as_ref().expect("Settle a chart");
        let a = &state.before;
        let b = state.current.as_ref().expect("Observe Replay");
        assert_eq!(a.control, b.control);
        assert!(a.scroll_change(b) < 0.1);
        assert_eq!(a.location, b.location);
        assert_eq!(a.summary, b.summary);
        assert_eq!(a.total, b.total);
        assert_eq!(a.stack, b.stack);
        assert_eq!(a.device_row_offset, b.device_row_offset);
        for (report, period, amount) in b
            .reports
            .iter()
            .zip(["FY 2025", "FY 2024"])
            .zip(["$82056.0M", "$87604.0M"])
            .map(|((r, p), m)| (r, p, m))
        {
            assert_eq!(report.heading, "TSLA Income Statement");
            assert_eq!(report.period, period);
            assert!(report.finding.starts_with(amount));
        }
        (a, b)
    }
    pub(in crate::chart) fn then_signups_start_from_zero(&self) {
        self.then_signups_reach(0.);
    }
    pub(in crate::chart) fn then_signups_reach(&self, fraction: f32) {
        let (a, b) = self.comparison();
        let phases = b.relative_heights(a);
        assert_eq!(phases.len(), 12);
        for phase in phases {
            assert!(
                (phase - fraction).abs() < 0.002,
                "{phase} instead of {fraction}"
            );
        }
    }
    pub(in crate::chart) fn then_all_columns_return(&self) {
        let (a, b) = self.comparison();
        assert_eq!(a.columns, b.columns);
    }
    pub(in crate::chart) fn then_losses_extend_downward(&self) {
        let (_, frame) = self.comparison();
        for (month, height) in frame.columns.iter().enumerate() {
            assert_eq!(*height < 0., matches!(month, 5 | 7));
        }
        assert!(frame.summary.contains("Jun -$900"));
        assert!(frame.summary.contains("Aug -$600"));
        assert_eq!(frame.total.as_deref(), Some("$88K"));
    }
}
