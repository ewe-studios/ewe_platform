//! Define the chart examples, input and observations.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Example {
    StackedArea,
    Pie,
    Donut,
    PaddedDonut,
    PieWithLabels,
    Radar,
    TwoWeekRadar,
    RadarWithDots,
    RadarWithLines,
    Bar,
    SignedBar,
    StackedBar,
    RoundedBar,
    BarFromBottom,
    BarFromTop,
    BarFromLeft,
    BarFromRight,
    NegativeBar,
    GradientBarFromBottom,
    GradientBarFromTop,
    GradientBarFromLeft,
    GradientBarFromRight,
    PerBarGradient,
    DiagonalGradient,
    SmoothLine,
    StraightLine,
    SteppedLine,
    LineWithDots,
    SmoothArea,
    LinearArea,
    GradientArea,
    PartialArea,
    Candles,
    NarrowCandles,
    WideCandles,
    InsetCandles,
    Annual(AnnualReport),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AnnualReport {
    Year2025,
    Year2024,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum IncomeItem {
    Automotive,
    EnergyGenerationAndStorage,
    TotalRevenue,
    GrossProfit,
    CostOfRevenue,
    OtherGrossProfit,
    OperatingIncome,
    OperatingExpenses,
    NetIncome,
    IncomeTax,
    SalesAndAdministration,
    ResearchAndDevelopment,
    OtherOperatingExpenses,
}

impl IncomeItem {
    pub(crate) const ALL: [Self; 13] = [
        Self::Automotive,
        Self::EnergyGenerationAndStorage,
        Self::TotalRevenue,
        Self::GrossProfit,
        Self::CostOfRevenue,
        Self::OtherGrossProfit,
        Self::OperatingIncome,
        Self::OperatingExpenses,
        Self::NetIncome,
        Self::IncomeTax,
        Self::SalesAndAdministration,
        Self::ResearchAndDevelopment,
        Self::OtherOperatingExpenses,
    ];
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Flow {
    AutomotiveRevenue,
    EnergyRevenue,
    RevenueToGrossProfit,
    RevenueToCost,
    ProfitToOperatingIncome,
    ProfitToExpenses,
    OtherToNetIncome,
    OperatingToNetIncome,
    OperatingToTax,
    ExpensesToSales,
    ExpensesToResearch,
    ExpensesToOther,
}

impl Flow {
    pub(crate) const ALL: [Self; 12] = [
        Self::AutomotiveRevenue,
        Self::EnergyRevenue,
        Self::RevenueToGrossProfit,
        Self::RevenueToCost,
        Self::ProfitToOperatingIncome,
        Self::ProfitToExpenses,
        Self::OtherToNetIncome,
        Self::OperatingToNetIncome,
        Self::OperatingToTax,
        Self::ExpensesToSales,
        Self::ExpensesToResearch,
        Self::ExpensesToOther,
    ];

    pub(crate) fn offset(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy)]
pub(crate) enum GuideKey {
    Home,
    Right,
    Escape,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Input {
    Pointer,
    Keyboard,
}

pub(crate) trait ChartPanel {
    async fn show(&mut self, example: Example);
    async fn focus(&mut self, example: Example) -> bool;
    async fn press(&mut self, key: GuideKey);
    async fn remember_pointer_target(&mut self, example: Example);
    async fn hover_over_remembered_target(&mut self);
    async fn guide(&mut self, example: Example) -> Option<String>;
    async fn summary(&mut self, example: Example) -> Option<String>;
    async fn accessible_text_contains(&mut self, text: &str) -> bool;
    async fn adjustment(&mut self) -> Option<String>;
    async fn income_item(&mut self, report: AnnualReport, item: IncomeItem) -> Option<String>;
    async fn report_flow(&mut self, report: AnnualReport, flow: Flow) -> Option<String>;
    async fn increase_tuesday(&mut self, input: Input) -> bool;
    async fn reset(&mut self) -> bool;
    async fn go_back(&mut self) -> bool;
    async fn preview_tuesday(&mut self) -> Option<String>;
}
