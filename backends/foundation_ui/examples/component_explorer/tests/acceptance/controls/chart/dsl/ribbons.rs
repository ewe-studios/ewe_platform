//! Compare the annual flow readings without driving the desktop.
use super::{AnnualReport, ChartPanel, Flow, GallerySteps, IncomeItem};
use crate::chart::protocol::FlowReading;

impl<D: ChartPanel> GallerySteps<D> {
    pub(in crate::chart) fn when_i_view_both_income_statements(&mut self) {
        self.original_flows = Some(
            self.gallery
                .view_statements()
                .expect("Show the income statements"),
        );
    }
    pub(in crate::chart) fn when_i_inspect_current_automotive(&mut self) {
        self.traced_flows = Some(
            self.gallery
                .inspect_automotive(AnnualReport::Year2025)
                .expect("Inspect 2025 Automotive"),
        );
    }
    pub(in crate::chart) fn when_i_point_to_prior_automotive(&mut self) {
        self.traced_flows = Some(
            self.gallery
                .inspect_automotive(AnnualReport::Year2024)
                .expect("Inspect 2024 Automotive"),
        );
    }
    pub(in crate::chart) fn when_i_move_into_its_revenue_ribbon(&mut self) {
        self.traced_flows = Some(
            self.gallery
                .follow_automotive_link()
                .expect("Follow Automotive revenue"),
        );
    }
    fn original(&self) -> &FlowReading {
        self.original_flows
            .as_ref()
            .expect("Observe the original statement")
    }
    fn tracing(&self) -> &FlowReading {
        self.traced_flows
            .as_ref()
            .expect("Observe the pointer result")
    }
    pub(in crate::chart) fn then_the_current_nodes_stay_in_place(&self) {
        assert_eq!(self.original().nodes.len(), 13);
        assert_eq!(self.original().nodes, self.tracing().nodes);
    }
    pub(in crate::chart) fn then_only_its_revenue_band_stays_at_full_strength(&self) {
        check_joins(self.tracing());
        let links = self
            .tracing()
            .joins
            .iter()
            .filter(|(_, src, _)| matches!(src, Some(IncomeItem::Automotive)))
            .collect::<Vec<_>>();
        assert!(
            matches!(
                links.as_slice(),
                [(
                    Flow::AutomotiveRevenue,
                    Some(IncomeItem::Automotive),
                    Some(IncomeItem::TotalRevenue)
                )]
            ),
            "{links:?}"
        );
        assert_eq!(self.original().bands.len(), 12);
        for (flow, alpha) in &self.original().bands {
            check_opacity(*flow, *alpha, 0.30);
        }
        assert_eq!(self.tracing().bands.len(), 12);
        assert!(
            self.tracing().swatches.contains(&0x5a74_ffff),
            "{:?}",
            self.tracing()
        );
        for (flow, alpha) in &self.tracing().bands {
            check_opacity(
                *flow,
                *alpha,
                if *flow == Flow::AutomotiveRevenue {
                    0.30
                } else {
                    0.09
                },
            );
        }
    }
    pub(in crate::chart) fn then_the_current_reading_excludes_growth(&self) {
        assert_eq!(
            self.tracing().tooltip.as_deref(),
            Some("Automotive $82.06B")
        );
    }
    pub(in crate::chart) fn then_the_reading_clears_and_the_bands_recover(&self) {
        assert_eq!(self.tracing().tooltip, None);
        assert_eq!(self.tracing().guide, None);
        check_gradient(self.original());
        check_gradient(self.tracing());
        assert_eq!(self.tracing().bands, self.original().bands);
    }
    pub(in crate::chart) fn then_the_prior_reading_replaces_the_current_reading(&self) {
        let reading = self.tracing();
        check_joins(reading);
        assert_eq!(reading.other_tooltip, None);
        assert_eq!(reading.tooltip.as_deref(), Some("Automotive\n$87.60B"));
        assert!(reading.swatches.contains(&0x5a74_ffff), "{reading:?}");
    }
}
fn check_opacity(flow: Flow, alpha: u8, expected: f32) {
    assert!(
        (f32::from(alpha) / 255. - expected).abs() <= 0.5 / 255. + f32::EPSILON,
        "{flow:?} alpha {alpha}, expected {expected}"
    );
}

fn check_gradient(reading: &FlowReading) {
    use IncomeItem as Item;
    for (item, node) in IncomeItem::ALL.into_iter().zip(&reading.nodes) {
        let ink = match item {
            Item::Automotive | Item::EnergyGenerationAndStorage | Item::TotalRevenue => 0x5a74_ffff,
            Item::GrossProfit
            | Item::OtherGrossProfit
            | Item::OperatingIncome
            | Item::NetIncome => 0x35c1_5cff,
            Item::CostOfRevenue
            | Item::OperatingExpenses
            | Item::IncomeTax
            | Item::SalesAndAdministration
            | Item::ResearchAndDevelopment
            | Item::OtherOperatingExpenses => 0xffa6_1fff,
        };
        assert_eq!(node.ink, ink, "{item:?}");
    }

    let color = |account: IncomeItem| {
        IncomeItem::ALL
            .into_iter()
            .zip(&reading.nodes)
            .find(|(item, _)| *item == account)
            .expect("Find the account")
            .1
            .ink
            & 0xffff_ff00
    };
    assert_eq!(reading.gradients.len(), 12);
    for (((flow, source, target), gradient), (_, alpha)) in reading
        .joins
        .iter()
        .zip(&reading.gradients)
        .zip(&reading.bands)
    {
        let (angle, start, end) =
            gradient.unwrap_or_else(|| panic!("Missing two-color band for {flow:?}"));
        assert!((angle - 90.).abs() < 0.01);
        assert_eq!(
            start,
            color(source.expect("Find source")) | u32::from(*alpha)
        );
        assert_eq!(end, color(target.expect("Find target")) | u32::from(*alpha));
    }
}
fn check_joins(reading: &FlowReading) {
    use IncomeItem as Account;
    check_gradient(reading);
    let expected = [
        (
            Flow::AutomotiveRevenue,
            Account::Automotive,
            Account::TotalRevenue,
        ),
        (
            Flow::EnergyRevenue,
            Account::EnergyGenerationAndStorage,
            Account::TotalRevenue,
        ),
        (
            Flow::RevenueToGrossProfit,
            Account::TotalRevenue,
            Account::GrossProfit,
        ),
        (
            Flow::RevenueToCost,
            Account::TotalRevenue,
            Account::CostOfRevenue,
        ),
        (
            Flow::ProfitToOperatingIncome,
            Account::GrossProfit,
            Account::OperatingIncome,
        ),
        (
            Flow::ProfitToExpenses,
            Account::GrossProfit,
            Account::OperatingExpenses,
        ),
        (
            Flow::OtherToNetIncome,
            Account::OtherGrossProfit,
            Account::NetIncome,
        ),
        (
            Flow::OperatingToNetIncome,
            Account::OperatingIncome,
            Account::NetIncome,
        ),
        (
            Flow::OperatingToTax,
            Account::OperatingIncome,
            Account::IncomeTax,
        ),
        (
            Flow::ExpensesToSales,
            Account::OperatingExpenses,
            Account::SalesAndAdministration,
        ),
        (
            Flow::ExpensesToResearch,
            Account::OperatingExpenses,
            Account::ResearchAndDevelopment,
        ),
        (
            Flow::ExpensesToOther,
            Account::OperatingExpenses,
            Account::OtherOperatingExpenses,
        ),
    ];
    assert_eq!(
        reading.joins,
        expected.map(|(flow, source, target)| (flow, Some(source), Some(target)))
    );
}
