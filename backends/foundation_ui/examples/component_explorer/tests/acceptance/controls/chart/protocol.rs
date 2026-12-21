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

/// Distances from each edge of a plot to its viewport.
#[derive(Debug)]
pub(crate) struct Margins {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

pub(crate) trait ChartPanel: ChartGallery {
    fn scroll_to_chart(&mut self, example: Example) -> Option<Margins>;
    fn prepare_guide(&mut self, example: Example) -> Result<Margins, String>;
    fn press(&mut self, key: GuideKey);
    fn dismiss_first_mark(&mut self, example: Example) -> Result<FirstMark, String>;
    fn revisit_first_mark(&mut self) -> Result<(), String>;
    fn guide(&mut self, example: Example) -> Option<String>;
    fn summary(&mut self, example: Example) -> Option<String>;
    fn accessibility_tree(&mut self) -> Option<String>;
    fn adjustment(&mut self) -> Option<String>;
    fn income_item(&mut self, report: AnnualReport, item: IncomeItem) -> Option<String>;
    fn report_flow(&mut self, report: AnnualReport, flow: Flow) -> Option<String>;
}

/// What a reader can see after opening Chart.
pub(crate) struct Opening {
    pub title: Option<String>,
    pub visitors: Option<String>,
    pub desktop: Vec<f32>,
    pub mobile: Vec<f32>,
    pub update_present: bool,
    pub reset_present: bool,
}

pub(crate) struct Preview {
    pub tuesday: Option<String>,
    pub summary: Option<String>,
    pub accessible: String,
}

pub(crate) trait ChartGallery {
    fn search_components(&mut self, query: &str) -> Result<Option<String>, String>;
    fn preview(&mut self) -> Result<Preview, String>;
    fn change_preview(&mut self, input: Input) -> Result<(), String>;
    fn reset_preview(&mut self) -> Result<(), String>;
    fn return_to_gallery(&mut self) -> Result<(), String>;
    fn open_chart(&mut self) -> Result<Opening, String>;
}

pub(crate) struct FirstMark {
    pub margins: Margins,
    pub first: Option<String>,
    pub after_escape: Option<String>,
}
#[derive(Debug, Clone, Copy)]
pub(crate) enum Mark {
    Slice,
    Leader,
    Fill,
    CurrentMonday,
    Current,
    Monday,
    Tuesday,
    MondayBand,
    TuesdayBand,
    Series,
    SeriesMonday,
    SeriesBand,
    Wick,
    Positive,
    Adjustment,
    ThisWeek,
    LastWeek,
    Node(AnnualReport, IncomeItem),
    Ribbon(AnnualReport, Flow),
}
#[derive(Debug, PartialEq)]
pub(crate) struct Position {
    pub x: f32,
    pub y: f32,
}
pub(crate) struct CardPosition {
    pub height: f32,
    pub width: f32,
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub group_top: f32,
    pub group_bottom: f32,
}
pub(crate) trait ChartGeometry: ChartPanel {
    fn change_width(&mut self, width: f32);
    fn card_position(&mut self, group: Example, example: Example) -> Option<CardPosition>;
    fn shape(&mut self, example: Example, mark: Mark) -> Option<Vec<Position>>;
}
