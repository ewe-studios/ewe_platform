//! Compare the settled cards with the independent Story 102 input tables.
use super::{ChartPanel, Example, GallerySteps};
use crate::chart::protocol::{Direction, SolidCard};

impl<D: ChartPanel> GallerySteps<D> {
    pub(in crate::chart) fn when_i_read_solid_bars(&mut self, example: Example) {
        self.solid = Some(
            self.gallery
                .inspect_solid_card(example)
                .expect("Inspect the solid bars"),
        );
    }

    fn solid_card(&self, title: &str, period: &str, finding: &str, note: &str) -> &SolidCard {
        let card = self.solid.as_ref().expect("Read the bar card");
        assert_eq!(card.title.as_deref(), Some(title));
        assert_eq!(card.period.as_deref(), Some(period));
        assert_eq!(card.finding.as_deref(), Some(finding));
        assert_eq!(card.note.as_deref(), Some(note));
        card
    }
}
fn compare(
    card: &SolidCard,
    direction: &Direction,
    palette: &[u32],
    axis: u32,
    rows: &[(&str, u32, &str)],
) {
    let summary = card.summary.as_deref().expect("Read the whole chart");
    assert_eq!(card.bars.len(), rows.len());
    let mut previous = None;
    for (index, (bar, (name, value, compact))) in card.bars.iter().zip(rows).enumerate() {
        let reading = format!("{name}: {value}");
        assert_eq!(bar.reading.as_ref(), Some(&reading));
        assert!(summary.contains(&reading));
        assert_eq!(&bar.direction, direction);
        assert!((bar.baseline - card.bars[0].baseline).abs() < 0.1);
        assert!(
            (f64::from(bar.fraction) - f64::from(*value) / f64::from(axis)).abs() < 0.002,
            "{reading}: {}",
            bar.fraction
        );
        if let Some(band) = previous {
            assert!(bar.band > band);
        }
        previous = Some(bar.band);
        let ink = palette[index % palette.len()];
        assert_eq!(bar.color, Some(ink));
        assert_eq!(bar.axis_label.as_deref(), Some(*name));
        assert_eq!(bar.value_label.as_deref(), Some(*compact));
        if palette.len() > 1 {
            assert_eq!(bar.legend, Some(((*name).to_owned(), ink)));
            assert!(bar.outline_size > 4);
        }
        if index == 0 {
            assert_eq!(card.pointer.as_ref(), Some(&reading));
        }
    }
}
impl<D: ChartPanel> GallerySteps<D> {
    pub(in crate::chart) fn then_i_read_regional_bars(&self) {
        let card = self.solid_card(
            "Revenue by Region",
            "Q2 2025",
            "N. America ahead of Europe by $32K",
            "One shade per region",
        );
        assert_eq!(card.tooltip.as_deref(), Some("N. America\nRevenue 128400"));
        compare(
            card,
            &Direction::Up,
            &[
                0x2563_ebff,
                0x2563_ebdb,
                0x2563_ebb8,
                0x2563_eb94,
                0x2563_eb70,
            ],
            200_000,
            &[
                ("N. America", 128_400, "$128K"),
                ("Europe", 96200, "$96K"),
                ("APAC", 71500, "$72K"),
                ("LatAm", 23800, "$24K"),
                ("Middle East", 14100, "$14K"),
            ],
        );
    }
    pub(in crate::chart) fn then_i_read_monthly_orders(&self) {
        let card = self.solid_card(
            "Orders",
            "2025",
            "Trending down by 11.3% this month",
            "Bottom aligned: bars grow up from the axis",
        );
        assert_eq!(card.tooltip.as_deref(), Some("Jan\nOrders 1479"));
        compare(
            card,
            &Direction::Up,
            &[0x3b82_f6ff],
            4000,
            &[
                ("Jan", 1479, "1.5K"),
                ("Feb", 1672, "1.7K"),
                ("Mar", 1585, "1.6K"),
                ("Apr", 1760, "1.8K"),
                ("May", 1812, "1.8K"),
                ("Jun", 1703, "1.7K"),
                ("Jul", 1461, "1.5K"),
                ("Aug", 1670, "1.7K"),
                ("Sep", 1883, "1.9K"),
                ("Oct", 1703, "1.7K"),
                ("Nov", 2014, "2.0K"),
                ("Dec", 1787, "1.8K"),
            ],
        );
    }
    pub(in crate::chart) fn then_i_read_monthly_refunds(&self) {
        let card = self.solid_card(
            "Refunds",
            "2025",
            "Trending down by 41.1% this month",
            "Top aligned: bars hang from the axis",
        );
        assert_eq!(card.tooltip.as_deref(), Some("Jan\nRefunds 49"));
        compare(
            card,
            &Direction::Down,
            &[0x2563_ebff],
            80,
            &[
                ("Jan", 49, "49"),
                ("Feb", 73, "73"),
                ("Mar", 44, "44"),
                ("Apr", 69, "69"),
                ("May", 49, "49"),
                ("Jun", 68, "68"),
                ("Jul", 56, "56"),
                ("Aug", 54, "54"),
                ("Sep", 76, "76"),
                ("Oct", 55, "55"),
                ("Nov", 73, "73"),
                ("Dec", 43, "43"),
            ],
        );
    }
    pub(in crate::chart) fn then_i_read_product_units(&self) {
        let card = self.solid_card(
            "Top Products",
            "Units sold, Q2 2025",
            "Pro plan outsells the next product by 830",
            "Left aligned: labels beside horizontal bars",
        );
        assert_eq!(card.tooltip.as_deref(), Some("Pro plan\nUnits 3240"));
        compare(
            card,
            &Direction::Right,
            &[0x3b82_f6ff],
            4000,
            &[
                ("Pro plan", 3240, "3.2K"),
                ("Team plan", 2410, "2.4K"),
                ("Starter plan", 1980, "2.0K"),
                ("Add-on storage", 1120, "1.1K"),
                ("Priority support", 640, "640"),
                ("Training", 310, "310"),
            ],
        );
    }
    pub(in crate::chart) fn then_i_read_page_views(&self) {
        let card = self.solid_card(
            "Page Views",
            "June 2025",
            "/pricing is the most visited page",
            "Right aligned: bars grow leftward",
        );
        assert_eq!(card.tooltip.as_deref(), Some("/pricing\nViews 18400"));
        compare(
            card,
            &Direction::Left,
            &[0x1d4e_d8ff],
            20_000,
            &[
                ("/pricing", 18400, "18K"),
                ("/docs", 15200, "15K"),
                ("/blog", 9800, "9.8K"),
                ("/changelog", 6100, "6.1K"),
                ("/about", 2900, "2.9K"),
            ],
        );
    }
}
