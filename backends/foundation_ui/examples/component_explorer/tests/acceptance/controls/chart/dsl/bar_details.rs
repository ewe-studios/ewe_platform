//! Check the two monthly scales and the settled opacity after each pointer move.
use super::GallerySteps;
use crate::chart::protocol::{BarDetails, DownloadPaint};

impl<D: BarDetails> GallerySteps<D> {
    pub(in crate::chart) fn when_i_compare_regions_devices_and_signups(&mut self) {
        self.when_i_read_the_bars(crate::chart::protocol::Example::RegionalBars);
        self.when_i_inspect_the_eight_daily_stacks();
        self.measured_columns = self
            .gallery
            .signup_columns()
            .expect("Read each Signups column");
    }
    pub(in crate::chart) fn then_the_note_starts_below_the_finding(&self) {
        let position = self
            .solid
            .as_ref()
            .and_then(|card| card.note_position.as_ref())
            .expect("Observe the regional finding and its note");
        assert!(
            position.left_offset.abs() < 1.,
            "Left offset {}",
            position.left_offset
        );
        assert!(
            position.gap_below >= 0.,
            "Vertical gap {}",
            position.gap_below
        );
    }
    pub(in crate::chart) fn then_every_signup_column_has_rounded_ends(&self) {
        assert_eq!(self.measured_columns.len(), 12);
        for column in &self.measured_columns {
            compare_corners(column, [8.; 4]);
        }
        for pair in self.measured_columns.windows(2) {
            assert!(pair[0].center < pair[1].center);
        }
    }
    pub(in crate::chart) fn when_i_compare_january_and_february_revenue(&mut self) {
        self.measured_columns = self.gallery.revenue_pair().expect("Read both revenue bars");
    }
    pub(in crate::chart) fn then_both_months_use_the_same_revenue_scale(&self) {
        let [jan, feb] = self.measured_columns.as_slice() else {
            panic!("Read January and February")
        };
        assert_eq!(jan.tooltip.as_deref(), Some("Jan\nRevenue 38400"));
        assert_eq!(feb.tooltip.as_deref(), Some("Feb\nRevenue 40100"));
        assert!(jan.center < feb.center);
        assert!((jan.baseline - feb.baseline).abs() < 0.5);
        for (bar, amount) in [(jan, 38_400.), (feb, 40_100.)] {
            assert!(
                (bar.height - 210. * amount / 100_000.).abs() <= 1.,
                "{bar:?}"
            );
            compare_corners(bar, [6., 6., 0., 0.]);
        }
    }
    pub(in crate::chart) fn when_i_inspect_the_january_signup_column(&mut self) {
        self.measured_columns = vec![self.gallery.january_signup().expect("Read the signup bar")];
    }
    pub(in crate::chart) fn then_the_rounded_column_represents_january_signups(&self) {
        let jan = &self.measured_columns[0];
        assert_eq!(jan.tooltip.as_deref(), Some("Jan\nSignups 437"));
        assert!((jan.height - 208. * 437. / 800.).abs() <= 1., "{jan:?}");
        compare_corners(jan, [8.; 4]);
    }
    pub(in crate::chart) fn given_i_highlight_january_downloads(&mut self) {
        self.downloads = Some(self.gallery.start_downloads().expect("Focus January"));
    }
    pub(in crate::chart) fn when_i_move_to_february_downloads(&mut self) {
        let next = self.gallery.move_to_february().expect("Move to February");
        self.downloads
            .as_mut()
            .expect("Start with January")
            .february = Some(next);
    }
    pub(in crate::chart) fn then_only_february_keeps_its_original_strength(&self) {
        let moves = self.downloads.as_ref().expect("Inspect Downloads");
        assert_eq!(moves.resting.stops.len(), 12);
        let feb = moves.february.as_ref().expect("Inspect February");
        assert_eq!(
            moves.january.tooltip.as_deref(),
            Some("Jan\nDownloads 2051")
        );
        assert_eq!(feb.tooltip.as_deref(), Some("Feb\nDownloads 1819"));
        compare_stops(&moves.resting, &moves.january, 0);
        compare_stops(&moves.resting, feb, 1);
    }
}
fn compare_corners(bar: &crate::chart::protocol::ColumnReading, expected: [f32; 4]) {
    let radii = bar.radii.expect("Read the painted column");
    for (corner, wanted) in radii.into_iter().zip(expected) {
        assert!((corner - wanted).abs() <= 0.1, "{bar:?}");
    }
}

fn compare_stops(rest: &DownloadPaint, active: &DownloadPaint, month: usize) {
    assert_eq!(active.stops.len(), rest.stops.len());
    for (index, (before, after)) in rest.stops.iter().zip(&active.stops).enumerate() {
        assert_eq!(before[0] & 255, 255);
        assert!((178..=179).contains(&(before[1] & 255)));
        if index == month {
            assert_eq!(before, after);
            continue;
        }
        for (&full, &dim) in before.iter().zip(after) {
            assert_eq!(full >> 8, dim >> 8);
            let alpha = |c: u32| f32::from(c.to_be_bytes()[3]);
            assert!(
                (alpha(dim) - alpha(full) * 0.55).abs() <= 1.,
                "Column {index}: {full:08x} became {dim:08x}"
            );
        }
    }
}
