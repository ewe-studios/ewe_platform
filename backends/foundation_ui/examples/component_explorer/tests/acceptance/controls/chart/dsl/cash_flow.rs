//! Compare Net Cash Flow on either side of the change to two columns.
use super::GallerySteps;
use crate::chart::protocol::{CashPlot, ChartGeometry};

const WIDTHS: [u16; 2] = [607, 608];

impl<D: ChartGeometry> GallerySteps<D> {
    pub(in crate::chart) fn when_i_compare_cash_flow_across_the_column_break(&mut self) {
        self.cash_flow.push(
            self.gallery
                .compare_cash_flow(WIDTHS, false)
                .expect("Compare cash flow"),
        );
    }
    pub(in crate::chart) fn when_i_change_theme_and_repeat_the_comparison(&mut self) {
        self.cash_flow.push(
            self.gallery
                .compare_cash_flow(WIDTHS, true)
                .expect("Compare the other theme"),
        );
    }
    pub(in crate::chart) fn then_surpluses_and_deficits_share_one_zero_line(&self) {
        let observations = self.cash_flow.last().expect("Read the cash flow");
        assert_eq!(observations.len(), WIDTHS.len());
        for ([first, second], width) in observations.iter().zip(WIDTHS) {
            assert_eq!(first, second);
            assert!((first.width - f32::from(width)).abs() < 0.01, "{first:?}");
            check_cash_flow(first);
        }
    }
    pub(in crate::chart) fn then_both_themes_preserve_cash_flow(&self) {
        let [initial, changed] = self.cash_flow.as_slice() else {
            panic!("Compare both themes")
        };
        for ([a, _], [b, _]) in initial.iter().zip(changed) {
            assert_ne!(a.dark, b.dark);
            assert_eq!(a.columns, b.columns);
            assert_eq!(a.summary, b.summary);
        }
    }
}

fn check_cash_flow(plot: &CashPlot) {
    let amounts = [
        ("Jan", 9000_i16),
        ("Feb", 4400),
        ("Mar", 8300),
        ("Apr", 4100),
        ("May", 5500),
        ("Jun", -900),
        ("Jul", 9000),
        ("Aug", -600),
        ("Sep", 7300),
        ("Oct", 12400),
        ("Nov", 13900),
        ("Dec", 16000),
    ];
    assert_eq!(plot.heading.as_deref(), Some("Net Cash Flow"));
    assert!(plot.visible, "{plot:?}");
    assert_eq!(plot.columns.len(), amounts.len(), "{plot:?}");
    let january = &plot.columns[0];
    assert!(january.rise > 0., "{plot:?}");
    let mut summary = String::from("Net Cash Flow");
    for (column, (month, amount)) in plot.columns.iter().zip(amounts) {
        let sign = if amount < 0 { "-" } else { "" };
        let label = format!("{month} {sign}${}: {amount}", amount.abs());
        assert_eq!(column.reading.as_ref(), Some(&label));
        assert!(
            (column.origin - january.origin).abs() < 0.01,
            "{month} has a different zero line: {plot:?}"
        );
        assert!(column.rise * f32::from(amount) > 0., "{month} {plot:?}");
        assert!(
            (column.rise - january.rise * f32::from(amount) / 9000.).abs() < 0.01,
            "{month} {plot:?}"
        );
        summary.push_str(". ");
        summary.push_str(&label);
    }
    assert_eq!(plot.summary.as_ref(), Some(&summary));
    assert!(
        plot.accessible && plot.columns.iter().all(|column| column.accessible),
        "{plot:?}"
    );
}
