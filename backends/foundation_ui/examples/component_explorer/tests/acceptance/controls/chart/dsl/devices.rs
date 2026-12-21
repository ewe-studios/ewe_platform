//! Compare saved observations to the Kit device example.
use super::{ChartPanel, GallerySteps};
impl<D: ChartPanel> GallerySteps<D> {
    pub(in crate::chart) fn when_i_point_inside_april_first(&mut self) {
        self.device = Some(
            self.gallery
                .read_device_band(false)
                .expect("Point inside the first band"),
        );
    }
    pub(in crate::chart) fn then_i_read_all_devices_and_the_total(&self) {
        let reading = self.device.as_ref().expect("First band");
        assert_eq!(
            reading.tooltip.as_deref(),
            Some("Apr 1\ndesktop 222\nmobile 111\ntablet 67\nwatch 28\ntotal 428")
        );
    }
    pub(in crate::chart) fn then_the_guide_centers_on_april_first(&self) {
        let reading = self.device.as_ref().expect("First band");
        assert!(
            !reading.guide_offsets.is_empty() && reading.guide_offsets.iter().all(|v| v.abs() < 1.),
            "{reading:?}"
        );
    }
    pub(in crate::chart) fn when_i_move_to_the_date_strip(&mut self) {
        self.device = Some(
            self.gallery
                .read_device_band(true)
                .expect("Point to the date strip"),
        );
    }
    pub(in crate::chart) fn then_the_device_guide_and_box_clear(&self) {
        let reading = self.device.as_ref().expect("Date strip");
        assert!(
            reading.tooltip.is_none() && reading.guide_offsets.is_empty(),
            "{reading:?}"
        );
    }
    pub(in crate::chart) fn when_i_view_the_wide_device_card(&mut self) {
        self.legends.push(
            self.gallery
                .read_device_legend(false)
                .expect("Read wide legend"),
        );
    }
    pub(in crate::chart) fn when_i_narrow_the_device_card(&mut self) {
        self.legends.push(
            self.gallery
                .read_device_legend(true)
                .expect("Read narrow legend"),
        );
    }
    pub(in crate::chart) fn then_the_device_legend_keeps_its_order_and_colors(&self) {
        let first = self.legends.first().expect("Observe the initial legend");
        for (i, legend) in self.legends.iter().enumerate() {
            assert_eq!(legend.keys.len(), 4, "{legend:?}");
            if i == 0 {
                assert!((legend.width - 30.).abs() < 0.01, "{legend:?}");
            } else {
                assert!(legend.card_width < first.card_width, "{legend:?}");
            }
            assert_eq!(
                legend.dates,
                ["Apr 1", "Apr 2", "Apr 3", "Apr 4", "Apr 5", "Apr 6", "Apr 7", "Apr 8"]
            );
            assert!(legend.width > 0. && legend.width <= 30.01, "{legend:?}");
            for (item, (name, color)) in legend.keys.iter().zip([
                ("Desktop", 0x1d4e_d8ff),
                ("Mobile", 0x2563_ebff),
                ("Tablet", 0x3b82_f6ff),
                ("Watch", 0x93c5_fdff),
            ]) {
                assert!(item.spacing >= 0., "Clipping or overlap: {legend:?}");
                assert_eq!(item.text, name);
                assert_eq!(item.swatch, Some(color));
                assert_eq!(item.segment, Some(color));
                assert!(
                    item.rise.abs() <= 1. && (0.0..=8.0).contains(&item.gap),
                    "{item:?}"
                );
            }
            assert_eq!(
                legend.keys.iter().any(|k| k.row > legend.keys[0].row + 1.),
                i > 0,
                "{legend:?}"
            );
            assert!((first.heading - legend.heading).abs() < 1., "{legend:?}");
        }
    }
}
