//! Verify the six shaded examples from the Kit gallery.
use super::{
    compare, ChartPanel, Direction, GallerySteps, SolidCard, ORDERS, PAGES, PRODUCTS, REFUNDS,
};
const DOWNLOADS: &[(&str, u32, &str)] = &[
    ("Jan", 2051, "2.1K"),
    ("Feb", 1819, "1.8K"),
    ("Mar", 2401, "2.4K"),
    ("Apr", 2082, "2.1K"),
    ("May", 2595, "2.6K"),
    ("Jun", 1872, "1.9K"),
    ("Jul", 2364, "2.4K"),
    ("Aug", 2401, "2.4K"),
    ("Sep", 2638, "2.6K"),
    ("Oct", 2434, "2.4K"),
    ("Nov", 2084, "2.1K"),
    ("Dec", 2360, "2.4K"),
];
const SESSIONS: &[(&str, u32, &str)] = &[
    ("Jan", 29237, "29K"),
    ("Feb", 37784, "38K"),
    ("Mar", 30855, "31K"),
    ("Apr", 36687, "37K"),
    ("May", 34461, "34K"),
    ("Jun", 39670, "40K"),
    ("Jul", 40487, "40K"),
    ("Aug", 37920, "38K"),
    ("Sep", 43989, "44K"),
    ("Oct", 41273, "41K"),
    ("Nov", 41381, "41K"),
    ("Dec", 38768, "39K"),
];
fn shading(card: &SolidCard, angle: f32, radius: f32) {
    let mut prior = None;
    for bar in &card.bars {
        let shade = bar.shade.as_ref().expect("Read the gradient on the bar");
        assert!((shade.angle - angle).abs() < 0.01, "{shade:?}");
        assert!(shade.breadth > 0. && shade.breadth <= 30.1, "{shade:?}");
        assert!(
            shade.radii.iter().all(|r| (r - radius).abs() < 0.1),
            "{shade:?}"
        );
        let [a, b] = shade.stops;
        if (angle - 45.).abs() < 0.01 {
            let [light, dark] = shade.lightness;
            assert!(light > dark && prior.is_none_or(|v| v > light), "{shade:?}");
            assert!(
                shade.hue.iter().all(|h| (209.0..=227.0).contains(h)),
                "{shade:?}"
            );
            assert_eq!([a & 255, b & 255], [255, 255]);
            prior = Some(light);
        } else {
            assert_eq!(Some(a), bar.color);
            assert_eq!(a >> 8, b >> 8);
            assert!((178..=179).contains(&(b & 255)), "{shade:?}");
        }
    }
}
impl<D: ChartPanel> GallerySteps<D> {
    pub(in crate::chart) fn then_i_read_shaded_downloads(&self) {
        let card = self.solid_card(
            "Downloads",
            "2025",
            "Trending up by 13.2% this month",
            "Shaded across the width, not along the length",
        );
        assert_eq!(card.tooltip.as_deref(), Some("Jan\nDownloads 2051"));
        assert_eq!(card.second_tooltip.as_deref(), Some("Feb\nDownloads 1819"));
        compare(card, &Direction::Up, &[0x3b82_f6ff], 4000, DOWNLOADS);
        shading(card, 90., 0.);
    }
    pub(in crate::chart) fn then_i_read_shaded_refunds(&self) {
        let card = self.solid_card(
            "Refunds",
            "2025",
            "Trending down by 41.1% this month",
            "The shading stays with the bar as it hangs",
        );
        assert_eq!(card.tooltip.as_deref(), Some("Jan\nRefunds 49"));
        compare(card, &Direction::Down, &[0x1d4e_d8ff], 80, REFUNDS);
        shading(card, 90., 0.);
    }
    pub(in crate::chart) fn then_i_read_shaded_pages(&self) {
        let card = self.solid_card(
            "Page Views",
            "June 2025",
            "52K views across the top five pages",
            "Horizontal bars shade top to bottom",
        );
        assert_eq!(card.tooltip.as_deref(), Some("/pricing\nViews 18400"));
        compare(card, &Direction::Right, &[0x3b82_f6ff], 20000, PAGES);
        shading(card, 0., 0.);
    }
    pub(in crate::chart) fn then_i_read_shaded_products(&self) {
        let card = self.solid_card(
            "Top Products",
            "Units sold, Q2 2025",
            "9.7K units across the catalogue",
            "The same shading on right-aligned bars",
        );
        assert_eq!(card.tooltip.as_deref(), Some("Pro plan\nUnits 3240"));
        compare(card, &Direction::Left, &[0x1d4e_d8ff], 4000, PRODUCTS);
        shading(card, 0., 0.);
    }
    pub(in crate::chart) fn then_i_read_shaded_sessions(&self) {
        let card = self.solid_card(
            "Sessions",
            "2025",
            "Trending down by 6.3% this month",
            "Fully rounded bars keep their shading",
        );
        assert_eq!(card.tooltip.as_deref(), Some("Jan\nSessions 29237"));
        assert_eq!(card.second_tooltip.as_deref(), Some("Feb\nSessions 37784"));
        compare(card, &Direction::Up, &[0x2563_ebff], 80000, SESSIONS);
        shading(card, 90., 6.);
    }
    pub(in crate::chart) fn then_i_read_shaded_orders(&self) {
        let card = self.solid_card(
            "Orders",
            "2025",
            "Trending down by 11.3% this month",
            "One diagonal gradient across all bars",
        );
        assert_eq!(card.tooltip.as_deref(), Some("Jan\nOrders 1479"));
        compare(card, &Direction::Up, &[0x93c5_fdff], 4000, ORDERS);
        shading(card, 45., 0.);
    }
}
