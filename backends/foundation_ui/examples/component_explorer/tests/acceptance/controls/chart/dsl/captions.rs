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
            compare(&pair[0], true);
            compare(&pair[1], false);
        }
    }
    pub(in crate::chart) fn then_the_captions_stay_inside_each_plot(&self) {
        assert_eq!(self.statements.len(), 10);
        let (reference, compact) = self.statements.split_at(2);
        for (index, page) in reference.iter().enumerate() {
            compare(page, index == 0);
        }
        for (i, page) in compact.iter().enumerate() {
            let width = [291., 300., 295., 246.][i / 2];
            assert!(
                (page.width - width).abs() <= 1.,
                "Observed width {}",
                page.width
            );
            assert!(page
                .accounts
                .iter()
                .any(|node| node.lines.iter().any(|line| line.text.ends_with('…'))));
            compare(page, i % 2 == 0);
            check_type(&reference[i % 2], page);
        }
    }
    pub(in crate::chart) fn then_the_energy_change_uses_the_largest_fitting_size(&self) {
        let expected = [(54., 10.), (53., 9.81), (43.2, 8.)];
        assert_eq!(self.statements.len(), 10);
        for (page, (width, size)) in self.statements[4..].iter().step_by(2).zip(expected) {
            let line = page
                .accounts
                .iter()
                .flat_map(|a| &a.lines)
                .find(|line| line.text == "▲ +26.62%")
                .expect("Read the full energy change");
            assert!((line.available - width).abs() <= 0.001, "{line:?}");
            assert!((line.point_size - size).abs() <= 0.001, "{line:?}");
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
            compare(page, index % 2 == 0);
        }
        assert_eq!(self.statements[..2], self.statements[2..]);
    }
    pub(in crate::chart) fn when_i_point_to_every_compact_account(&mut self) {
        self.account_readings = self
            .gallery
            .inspect_statement_accounts()
            .expect("Read both compact statements");
    }
    pub(in crate::chart) fn then_the_readings_identify_each_account_and_amount(&self) {
        let expected = [" ", "\n"]
            .into_iter()
            .flat_map(|separator| {
                ACCOUNTS.map(move |(name, now, _, prior)| {
                    let amount = if separator == " " { now } else { prior };
                    Some(format!("{name}{separator}${amount}B"))
                })
            })
            .collect::<Vec<_>>();
        let readings = self
            .account_readings
            .iter()
            .map(|reading| reading.text.clone())
            .collect::<Vec<_>>();
        assert_eq!(readings, expected);
    }
    pub(in crate::chart) fn then_the_same_captions_return(&self) {
        assert_eq!(self.statements.len(), 4);
        compare(&self.statements[0], true);
        compare(&self.statements[1], false);
        assert_eq!(self.statements[..2], self.statements[2..]);
    }
}

const ACCOUNTS: [(&str, &str, &str, &str); 13] = [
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
fn floor_overflow(line: &crate::chart::protocol::AccountLabel) -> f32 {
    if line.text.starts_with(['▲', '▼'])
        && (line.point_size - 8.).abs() <= 0.001
        && line.arrow_gap.is_some_and(|gap| gap <= 0.001)
    {
        (line.width - line.available).clamp(0., 1.)
    } else {
        0.
    }
}

fn check_type(full: &IncomePage, compact: &IncomePage) {
    for (before, after) in full.accounts.iter().zip(&compact.accounts) {
        for (natural, actual) in before.lines.iter().zip(&after.lines) {
            let overflow = floor_overflow(actual);
            assert!((natural.point_size - 10.).abs() <= 0.001, "{natural:?}");
            assert!(
                actual.width <= actual.available + 0.01 + overflow,
                "{actual:?}"
            );
            if actual.text.starts_with(['▲', '▼']) {
                let gap = actual.arrow_gap.expect("Read the post-arrow gap");
                let removed = actual
                    .removed_space
                    .expect("Compare the original glyph positions");
                if overflow > 0. {
                    assert!((0.0..=0.001).contains(&gap), "{actual:?}");
                    assert!(
                        (removed + overflow - actual.overflow).abs() <= 0.002,
                        "{actual:?}"
                    );
                    assert!((actual.point_size - 8.).abs() <= 0.001, "{actual:?}");
                } else {
                    assert!(gap > 0., "{actual:?}");
                    assert!((removed - actual.overflow).abs() <= 0.002, "{actual:?}");
                    if removed > 0.002 {
                        assert!((actual.point_size - 8.).abs() <= 0.001, "{actual:?}");
                    }
                }
            }
            let name = after.lines.last() == Some(actual);
            if name || natural.width <= actual.available + 0.001 {
                assert!((actual.point_size - 10.).abs() <= 0.001, "{actual:?}");
            } else {
                assert!((7.999..10.).contains(&actual.point_size), "{actual:?}");
                assert!(actual.next_width > actual.available, "{actual:?}");
                assert!(
                    actual.available - actual.width < 0.1,
                    "Unused numeric space: {actual:?}"
                );
            }
        }
    }
}

fn compare(page: &IncomePage, current: bool) {
    let (ink, muted, up, down) = if page.dark {
        (0xfafa_faff, 0xa3a3_a3ff, 0x4ade_80ff, 0xf871_71ff)
    } else {
        (0x0a0a_0aff, 0x7373_73ff, 0x22c5_5eff, 0xef44_44ff)
    };
    check_columns(page, current);
    assert_eq!(
        page.intersections,
        [] as [(String, String); 0],
        "Intersecting captions at width {}",
        page.width
    );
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
        ACCOUNTS.into_iter().zip(&page.accounts).enumerate()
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
            let overflow = floor_overflow(line);
            assert!(
                x >= -0.01 - overflow
                    && end <= page.width + 0.01 + overflow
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
                    !prefix.is_empty() && value.starts_with(prefix) && value == name,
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
