//! Check the order, text and separators that readers encounter while scrolling.
use super::GallerySteps;
use crate::chart::protocol::{ChartScroll, Example, RowWalk};

impl<D: ChartScroll> GallerySteps<D> {
    pub(in crate::chart) fn when_i_scroll_from_visitors_to_traffic_sources(&mut self) {
        self.traffic = Some(
            self.gallery
                .scroll_to_traffic()
                .expect("Scroll to Traffic Sources"),
        );
    }
    pub(in crate::chart) fn then_traffic_sources_follows_the_visitors_area(&self) {
        self.then_i_read_the_first_two_days_of_april();
        let trip = self.traffic.as_ref().expect("Read both charts");
        assert_eq!(trip.first_title, "Visitors");
        assert_eq!(trip.first_period, "April – June 2025");
        assert!(trip.travel > 0., "The gallery must move down");
        assert!((trip.gap - 16.).abs() <= 1., "Gap {}", trip.gap);
        assert!(trip.pie_visible);
        assert_eq!(trip.pie_title.as_deref(), Some("Traffic Sources"));
        assert_eq!(trip.wedges.len(), 5);
        assert!(trip
            .wedges
            .iter()
            .all(|w| w.inner < 1. && w.outer > 0. && w.sweep > 0.));
    }
    pub(in crate::chart) fn when_i_scroll_through_the_panel_at(&mut self, width: u16) {
        let (layout, walk) = self
            .gallery
            .read_rows(width)
            .expect("Scroll through the gallery");
        self.cards = Some(layout);
        self.walk = Some(walk);
    }
    fn journey(&self) -> &RowWalk {
        self.walk.as_ref().expect("Read the gallery")
    }
    pub(in crate::chart) fn then_i_can_read_each_row(&self, width: u16, count: usize) {
        let walk = self.journey();
        assert!(
            (walk.width - f32::from(width)).abs() < 0.5,
            "Measured {}",
            walk.width
        );
        assert_eq!(walk.rows.len(), count);
        assert_eq!(walk.rows.iter().flatten().count(), 38);
        assert!(
            walk.positions.windows(2).all(|pair| pair[0] > pair[1]),
            "Scroll offsets {:?}",
            walk.positions
        );
        assert!(walk
            .rows
            .iter()
            .flatten()
            .all(|label| !label.title.is_empty()));
    }
    pub(in crate::chart) fn then_the_last_bars_precede_the_first_line(&self, width: u16) {
        let walk = self.journey();
        let sequence = walk
            .rows
            .windows(2)
            .find(|pair| pair[1][0].example == Example::SmoothLine)
            .expect("Find the first line after the final bar row");
        let titles: Vec<_> = sequence[0].iter().map(|card| card.title.as_str()).collect();
        match width {
            607 | 608 => assert_eq!(titles, ["Orders"]),
            904 | 1200 => assert_eq!(titles, ["Top Products", "Sessions", "Orders"]),
            _ => panic!("No row example at {width}"),
        }
        assert_eq!(sequence[1][0].title, "Monthly Recurring Revenue");
        assert_eq!(walk.rules.len(), 1, "Paint between groups {:?}", walk.rules);
        let rule = &walk.rules[0];
        assert!(
            (rule.width - (f32::from(width) - 32.)).abs() <= 1.,
            "{rule:?}"
        );
        assert!((rule.height - 1.).abs() < 0.5, "{rule:?}");
        assert!(
            (rule.above - 16.).abs() <= 1. && (rule.below - 16.).abs() <= 1.,
            "{rule:?}"
        );
        assert_eq!(rule.ink, if walk.dark { 0x4040_40ff } else { 0xe5e5_e5ff });
    }
    pub(in crate::chart) fn then_the_newer_statement_comes_first(&self) {
        let reports: Vec<_> = self
            .journey()
            .rows
            .iter()
            .flatten()
            .filter(|card| matches!(card.example, Example::Annual(_)))
            .map(|r| (r.title.as_str(), r.period.as_deref()))
            .collect();
        assert_eq!(
            reports,
            [
                ("TSLA Income Statement", Some("FY 2025")),
                ("TSLA Income Statement", Some("FY 2024"))
            ]
        );
    }
}
