//! Compare both annual statements with the approved values and label hierarchy.
use super::{ChartPanel, GallerySteps};
use crate::chart::protocol::{IncomeItem, IncomePage};

impl<D: ChartPanel> GallerySteps<D> {
    pub(in crate::chart) fn when_i_compare_the_statements_in_both_appearances(&mut self) {
        self.statements = self.gallery.read_statements().expect("Compare appearances");
    }
    pub(in crate::chart) fn when_i_reduce_the_statement_width(&mut self) {
        self.statements = self
            .gallery
            .read_compact_statements()
            .expect("Read narrow reports");
    }
    pub(in crate::chart) fn when_i_replay_the_statements(&mut self) {
        self.statements = self
            .gallery
            .replay_statements()
            .expect("Replay the reports");
    }
    pub(in crate::chart) fn then_both_years_have_their_own_labels(&self) {
        assert_eq!(self.statements.len(), 4);
        assert_ne!(self.statements[0].dark, self.statements[2].dark);
        for pair in self.statements.as_chunks::<2>().0 {
            assert_eq!(pair[0].dark, pair[1].dark);
            compare(&pair[0], true, false);
            compare(&pair[1], false, false);
        }
    }
    pub(in crate::chart) fn then_the_captions_stay_inside_each_plot(&self) {
        assert_eq!(self.statements.len(), 4);
        for (i, page) in self.statements.iter().enumerate() {
            if i < 2 {
                assert!(
                    (page.width - 291.).abs() <= 1.,
                    "Reference width {}",
                    page.width
                );
            } else {
                assert!(page.width < 300., "Observed width {}", page.width);
            }
            assert!(page
                .accounts
                .iter()
                .any(|node| node.lines.iter().any(|line| line.text.ends_with('…'))));
            compare(page, i % 2 == 0, true);
        }
    }
    pub(in crate::chart) fn then_the_same_compact_captions_return(&self) {
        assert_eq!(self.statements.len(), 4);
        for (index, page) in self.statements.iter().enumerate() {
            assert!(
                (page.width - 246.).abs() <= 1.,
                "Narrow plot width {}",
                page.width
            );
            assert!(
                (page.height - 264.).abs() <= 0.5,
                "Annual plot height {}",
                page.height
            );
            compare(page, index % 2 == 0, true);
        }
        assert_eq!(self.statements[..2], self.statements[2..]);
    }
    pub(in crate::chart) fn then_the_same_captions_return(&self) {
        assert_eq!(self.statements.len(), 4);
        compare(&self.statements[0], true, false);
        compare(&self.statements[1], false, false);
        assert_eq!(self.statements[..2], self.statements[2..]);
    }
}

fn compare(page: &IncomePage, current: bool, compact: bool) {
    let accounts = [
        ("Automotive", "82.06", "▼ -6.33%", "87.60"),
        (
            "Energy Generation and Storage",
            "12.77",
            "▲ +26.62%",
            "10.09",
        ),
        ("Total Revenue", "94.83", "▼ -2.93%", "97.69"),
        ("Gross Profit", "17.09", "▼ -2.04%", "17.45"),
        ("Cost Of Revenues", "77.73", "▼ -3.12%", "80.24"),
        ("Other", "0.86", "", "1.27"),
        ("Operating Income", "4.36", "▼ -43.14%", "7.66"),
        ("Operating Exp.", "12.74", "▲ +30.11%", "9.79"),
        ("Net Income", "3.79", "▼ -46.50%", "7.09"),
        ("Income Tax Exp.", "1.42", "▼ -22.54%", "1.84"),
        ("SG& A Exp.", "5.83", "▲ +13.28%", "5.15"),
        ("R&D Exp.", "6.41", "▲ +41.21%", "4.54"),
        ("Other", "0.49", "", "0.10"),
    ];
    let (ink, muted, up, down) = if page.dark {
        (0xfafa_faff, 0xa3a3_a3ff, 0x4ade_80ff, 0xf871_71ff)
    } else {
        (0x0a0a_0aff, 0x7373_73ff, 0x22c5_5eff, 0xef44_44ff)
    };
    check_columns(page, current);
    let count = page
        .accounts
        .iter()
        .map(|node| node.lines.len())
        .sum::<usize>();
    assert_eq!(
        count,
        if current { 37 } else { 26 },
        "Visible caption lines"
    );
    for (i, ((name, now, change, prior), account)) in
        accounts.into_iter().zip(&page.accounts).enumerate()
    {
        let amount = format!("${}B", if current { now } else { prior });
        let mut expected = vec![(amount.as_str(), ink)];
        if current && !change.is_empty() {
            expected.push((change, if change.starts_with('▲') { up } else { down }));
        }
        expected.push((name, muted));
        assert_eq!(account.lines.len(), expected.len(), "{name}");
        let [left, top, right, bottom] = account.bounds;
        assert!(
            (right - left - 10.).abs() < 0.1,
            "{name} {:?}",
            account.bounds
        );
        assert!(bottom - top >= 0.99, "{name}");
        for (line, (value, color)) in account.lines.iter().zip(expected) {
            let [x, y, end, base] = line.rect;
            assert!(
                x >= -0.01
                    && end <= page.width + 0.01
                    && end > x
                    && y >= -0.01
                    && base <= page.height + 0.01
                    && base > y,
                "{line:?} outside {} × {}",
                page.width,
                page.height
            );
            assert_eq!(line.ink, color, "{line:?}");
            if let Some(prefix) = line.text.strip_suffix('…') {
                assert!(
                    !prefix.is_empty() && value.starts_with(prefix) && (compact || value == name),
                    "{line:?} vs {value}"
                );
            } else {
                assert_eq!(line.text, value);
            }
            match i {
                0 | 1 => assert!((end + 6. - left).abs() < 0.1, "{name} {line:?}"),
                8..=12 => assert!((x - 6. - right).abs() < 0.1, "{name} {line:?}"),
                _ => assert!(
                    (x + end - left - right).abs() < 0.1 && base <= top,
                    "{name} {line:?}"
                ),
            }
        }
        for pair in account.lines.windows(2) {
            assert!((pair[1].rect[1] - pair[0].rect[1] - 12.).abs() < 0.1);
        }
    }
}

fn check_columns(page: &IncomePage, current: bool) {
    assert_eq!(page.accounts.len(), 13);
    assert_eq!(
        page.visual_order,
        [
            IncomeItem::Automotive,
            IncomeItem::EnergyGenerationAndStorage,
            IncomeItem::TotalRevenue,
            IncomeItem::GrossProfit,
            IncomeItem::CostOfRevenue,
            IncomeItem::OtherGrossProfit,
            IncomeItem::OperatingIncome,
            IncomeItem::OperatingExpenses,
            IncomeItem::NetIncome,
            IncomeItem::SalesAndAdministration,
            IncomeItem::IncomeTax,
            IncomeItem::ResearchAndDevelopment,
            IncomeItem::OtherOperatingExpenses
        ]
    );
    assert_eq!(page.column_centers.len(), 5);
    assert_eq!(page.row_gaps.len(), 8);
    for center in &page.column_centers {
        let expected = if current { 150. } else { 144. };
        assert!((center - expected).abs() < 0.1, "Column center {center}");
    }
    for gap in &page.row_gaps {
        assert!((gap - 40.).abs() < 0.1, "Row gap {gap}");
    }
}
