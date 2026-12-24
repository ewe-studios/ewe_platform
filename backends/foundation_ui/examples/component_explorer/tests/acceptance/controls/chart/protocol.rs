//! Define the chart examples, input and observations.

pub(crate) mod bar_motion;
pub(crate) mod hover;
pub(crate) mod sector_motion;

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
    RegionalBars,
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

impl Margins {
    pub(crate) fn fully_visible(&self) -> bool {
        self.top >= 0. && self.bottom >= 0. && self.left >= 0. && self.right >= 0.
    }
}
pub(crate) struct Guide {
    pub label: Option<String>,
    pub summary: Option<String>,
    pub accessible: Option<String>,
    pub incomes: Vec<(IncomeItem, Option<String>)>,
    pub flows: Vec<(Flow, Option<String>)>,
}
pub(crate) struct Signed {
    pub visible: bool,
    pub adjustment: Option<String>,
    pub common_origin: bool,
    pub positive: std::cmp::Ordering,
    pub correction: std::cmp::Ordering,
}
pub(crate) struct Profiles {
    pub visible: bool,
    pub summary: Option<String>,
    pub alpha: Vec<(f32, f32)>,
    pub beta: Vec<(f32, f32)>,
}
pub(crate) struct RadarCard {
    pub title: Option<String>,
    pub period: Option<String>,
    pub finding: Option<String>,
    pub note: Option<String>,
    pub rings: Vec<f32>,
    pub spokes: Vec<Spoke>,
    pub series: Vec<Profile>,
}
pub(crate) struct Profile {
    pub legend: Option<String>,
    pub swatch: Option<u32>,
    pub outline: Option<u32>,
    pub fill: Option<u32>,
    pub scores: Vec<(f32, f32)>,
}
pub(crate) struct Spoke {
    pub label: Option<String>,
    pub grade: Option<String>,
    pub badge: Option<(f32, f32, f32)>,
    pub angle: f32,
    pub guide: Option<String>,
    pub dots: Vec<(f32, f32)>,
    pub marker: Option<f32>,
}
#[derive(Debug)]
pub(crate) struct Curve {
    pub stroke_points: f32,
    pub first_midpoint: f32,
    pub angle: f32,
    pub marker_colors: Vec<u32>,
    pub radius: f32,
    pub width: f32,
    pub label: Option<String>,
    pub swatch: Option<u32>,
    pub stroke: Option<u32>,
    pub fill: Option<u32>,
    pub fade: Option<u32>,
    pub relative_heights: Vec<f32>,
}
#[derive(Debug)]
pub(crate) struct DailyVisits {
    pub card_ink: Option<u32>,
    pub tick_gap: f32,
    pub range: f32,
    pub dark: bool,
    pub grid: Vec<(f32, usize)>,
    pub period_top: f32,
    pub trend_top: f32,
    pub note_top: f32,
    pub tick_errors: Vec<f32>,
    pub desktop: Curve,
    pub mobile: Curve,
    pub ticks: Vec<String>,
    pub title: Option<String>,
    pub period: Option<String>,
    pub trend: Option<String>,
    pub icon: Option<String>,
    pub note: Option<String>,
    pub follows: bool,
}
pub(crate) struct VisitorGuide {
    pub guide_offset: f32,
    pub visible_dots: usize,
    pub heights: Vec<f32>,
    pub horizontal_spread: f32,
    pub tooltip: String,
}

pub(crate) struct ChannelPaint {
    pub channel: String,
    pub radius: f32,
    pub opacity: u8,
}

pub(crate) struct ChannelMove {
    pub before: Vec<ChannelPaint>,
    pub after: Vec<ChannelPaint>,
    pub visitors_box: Option<String>,
    pub traffic_box: Option<String>,
}

pub(crate) struct Wedge {
    pub reading: Option<String>,
    pub legend: Option<String>,
    pub fill: Option<u32>,
    pub swatch: Option<u32>,
    pub start: f32,
    pub sweep: f32,
    pub inner: f32,
    pub outer: f32,
    pub leader: usize,
}
pub(crate) struct RoundCard {
    pub wedges: Vec<Wedge>,
    pub title: Option<String>,
    pub period: Option<String>,
    pub finding: Option<String>,
    pub note: Option<String>,
    pub center: Vec<String>,
    pub center_tooltip: Option<String>,
    pub pointer: Option<String>,
    pub lift: f32,
    pub neighbor: Option<u32>,
}

pub(crate) struct Session {
    pub center: f32,
    pub width: f32,
    pub open: f32,
    pub high: f32,
    pub low: f32,
    pub close: f32,
    pub color: Option<u32>,
}
#[derive(Debug)]
pub(crate) struct SessionBand {
    pub center: f32,
    pub width: f32,
    pub opacity: f32,
    pub foreground: f32,
}
pub(crate) struct Prices {
    pub plot_width: f32,
    pub bands: [Vec<SessionBand>; 4],
    pub card_ink: Option<u32>,
    pub dark: bool,
    pub tick_gap: Option<f32>,
    pub width: Option<f32>,
    pub grid_bottom: f32,
    pub grid_pitch_difference: f32,
    pub trend: Option<String>,
    pub grid: Vec<(f32, usize)>,
    pub heading: Option<String>,
    pub period: Option<String>,
    pub finding: Option<String>,
    pub note: Option<String>,
    pub ticks: Vec<String>,
    pub line: Vec<(f32, f32)>,
    pub sessions: Vec<Session>,
    pub first: Option<String>,
    pub last: Option<String>,
    pub between: Option<String>,
    pub final_guide_x: Option<f32>,
    pub resting_alpha: Vec<u8>,
}
pub(crate) struct GridPalette {
    pub dark: bool,
    pub charts: Vec<GridInks>,
}

pub(crate) struct GridInks {
    pub example: Example,
    pub rings: Vec<u32>,
    pub spokes: Vec<u32>,
    pub outlines: Vec<u32>,
    pub fills: Vec<u32>,
}

#[derive(Clone, Copy)]
pub(crate) enum MonthlyReading {
    JanuarySignups,
    JanuaryRevenue,
    JanuaryNet,
    JuneNet,
}
pub(crate) struct PaintedTooltip {
    pub text: Option<String>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct AccountBox {
    pub ink: u32,
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}
#[derive(Debug)]
pub(crate) struct FlowReading {
    pub gradients: Vec<Option<(f32, u32, u32)>>,
    pub joins: Vec<(Flow, Option<IncomeItem>, Option<IncomeItem>)>,
    pub nodes: Vec<AccountBox>,
    pub bands: Vec<(Flow, u8)>,
    pub guide: Option<String>,
    pub tooltip: Option<String>,
    pub other_tooltip: Option<String>,
    pub swatches: Vec<u32>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct AccountLabel {
    pub arrow_gap: Option<f32>,
    pub removed_space: Option<f32>,
    pub overflow: f32,
    pub next_width: f32,
    pub point_size: f32,
    pub width: f32,
    pub available: f32,
    pub text: String,
    pub ink: u32,
    pub rect: [f32; 4],
}
#[derive(Debug, PartialEq)]
pub(crate) struct AccountLines {
    pub bounds: [f32; 4],
    pub lines: Vec<AccountLabel>,
}
#[derive(Debug, PartialEq)]
pub(crate) struct IncomePage {
    pub intersections: Vec<(String, String)>,
    pub column_centers: Vec<f32>,
    pub visual_order: Vec<IncomeItem>,
    pub row_gaps: Vec<f32>,
    pub width: f32,
    pub height: f32,
    pub dark: bool,
    pub accounts: Vec<AccountLines>,
}

pub(crate) trait ChartPanel: ChartGallery {
    fn grid_readings(&mut self) -> Result<Vec<GridReading>, String>;
    fn inspect_statement_accounts(&mut self) -> Result<Vec<PaintedTooltip>, String>;
    fn read_statements(&mut self) -> Result<Vec<IncomePage>, String>;
    fn read_compact_statements(&mut self) -> Result<Vec<IncomePage>, String>;
    fn replay_statements(&mut self) -> Result<Vec<IncomePage>, String>;
    fn point_to_column(&mut self, reading: MonthlyReading) -> Result<PaintedTooltip, String>;
    fn view_statements(&mut self) -> Result<FlowReading, String>;
    fn inspect_automotive(&mut self, report: AnnualReport) -> Result<FlowReading, String>;
    fn follow_automotive_link(&mut self) -> Result<FlowReading, String>;
    fn inspect_daily_devices(&mut self) -> Result<Vec<DeviceStack>, String>;
    fn point_to_last_device_stack(&mut self) -> Result<DeviceReading, String>;
    fn read_device_band(&mut self, date_strip: bool) -> Result<DeviceReading, String>;
    fn read_device_legend(&mut self, narrow: bool) -> Result<DeviceLegend, String>;
    fn point_to_income(
        &mut self,
        report: AnnualReport,
        item: IncomeItem,
    ) -> Result<PaintedTooltip, String>;
    fn inspect_month(&mut self, example: Example) -> Result<MonthlyCard, String>;
    fn inspect_solid_card(&mut self, example: Example) -> Result<SolidCard, String>;
    fn inspect_prices(&mut self, example: Example) -> Result<Prices, String>;
    fn compare_radar_appearances(&mut self) -> Result<[GridPalette; 2], String>;
    fn inspect_radar_card(&mut self, example: Example) -> Result<RadarCard, String>;
    fn point_inside_channel(&mut self, channel: &str) -> Result<ChannelMove, String>;
    fn inspect_round_card(&mut self, example: Example) -> Result<RoundCard, String>;

    fn daily_visits(&mut self, change_theme: bool) -> Result<DailyVisits, String>;
    fn inspect_visits(&mut self, date: &str) -> Result<VisitorGuide, String>;
    fn view_candles(&mut self) -> Result<Vec<CandleLabel>, String>;
    fn scroll_to_reports(&mut self) -> Result<AnnualPair, String>;
    fn compare_captions(&mut self) -> Result<[ChartCaptions; 2], String>;
    fn replay_visible_chart(
        &mut self,
        example: Example,
        motion: Motion,
    ) -> Result<FamilyPlayback, String>;
    fn replay_control(&mut self) -> Option<ReplayControl>;
    fn settle(&mut self, chart: Example, motion: Motion) -> Result<ReplayFrame, String>;
    fn replay(&mut self, chart: Example) -> Result<ReplayFrame, String>;
    fn advance(
        &mut self,
        chart: Example,
        elapsed: std::time::Duration,
    ) -> Result<ReplayFrame, String>;
    fn prepare_guide(&mut self, example: Example) -> Result<bool, String>;
    fn navigate(&mut self, example: Example, key: GuideKey) -> Guide;
    fn read_flow(
        &mut self,
        report: AnnualReport,
        flow: Flow,
    ) -> Result<(bool, Option<String>, Guide), String>;
    fn dismiss_first_mark(&mut self, example: Example) -> Result<FirstMark, String>;
    fn revisit_first_mark(&mut self, example: Example) -> Result<Guide, String>;
    fn view_signed_bars(&mut self) -> Result<Signed, String>;
    fn compare_profiles(&mut self) -> Result<Profiles, String>;
}
pub(crate) struct Baseline {
    pub equal_lengths: bool,
    pub greatest_deviation: f32,
    pub first_desktop_height: f32,
    pub first_mobile_height: f32,
}
/// What a reader can see after opening Chart.
pub(crate) struct Opening {
    pub title: Option<String>,
    pub visitors: Option<String>,
    pub baseline: Option<Baseline>,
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
    pub visible: bool,
    pub first: Option<String>,
    pub after_escape: Option<String>,
}

#[derive(Clone, Copy)]
pub(crate) enum GalleryWidth {
    Reference,
    Compact,
    Panel(u16),
    Kit,
}
#[derive(Debug)]
pub(crate) struct Card {
    pub example: Option<Example>,
    pub group: Option<Example>,
    pub visible_area: bool,
    pub within_group: bool,
    pub place: usize,
    pub height: f32,
    pub width: f32,
    pub left: f32,
    pub top: f32,
    pub plot_inside: bool,
    pub row_size: usize,
    pub horizontal_gap: Option<f32>,
    pub insets: (f32, f32),
    pub width_delta: f32,
}
pub(crate) struct Layout {
    pub panel_width: f32,
    pub groups: Vec<Option<Example>>,
    pub cards: Vec<Card>,
}
pub(crate) struct Outline {
    pub corners: usize,
    pub across: f32,
    pub down: f32,
}
pub(crate) struct Report {
    pub year: AnnualReport,
    pub visible: bool,
    pub items: Vec<(IncomeItem, Outline)>,
    pub flows: Vec<(Flow, usize)>,
}
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Direction {
    Up,
    Down,
    Left,
    Right,
    Flat,
}
pub(crate) struct Bars {
    pub plain: Direction,
    pub shaded: Direction,
    pub band_corners: usize,
}
pub(crate) struct PieStyle {
    pub pie_detail: usize,
    pub ring_detail: usize,
    pub gap_visible: bool,
    pub leader_detail: usize,
}
pub(crate) struct RadarStyle {
    pub fill_corners: usize,
    pub dot_detail: usize,
    pub line_corners: usize,
    pub line_filled: bool,
}
pub(crate) struct LineStyle {
    pub curved_detail: usize,
    pub straight_detail: usize,
    pub stepped: bool,
    pub dot_detail: usize,
}
pub(crate) struct AreaStyle {
    pub curved_detail: usize,
    pub linear_detail: usize,
    pub gradient_corners: usize,
    pub partial_extent: f32,
    pub linear_extent: f32,
}
pub(crate) struct Styles {
    pub clipped: Vec<Example>,
    pub pie: PieStyle,
    pub radar: RadarStyle,
    pub rounded_detail: usize,
    pub bars: [Bars; 4],
    pub negative: Direction,
    pub gradient_corners: usize,
    pub diagonal: Option<f32>,
    pub line: LineStyle,
    pub area: AreaStyle,
    pub narrow: std::cmp::Ordering,
    pub wide: std::cmp::Ordering,
    pub wick_centers: [f32; 2],
}
#[derive(Debug, PartialEq)]
pub(crate) struct CashColumn {
    pub reading: Option<String>,
    pub accessible: bool,
    pub origin: f32,
    pub rise: f32,
}

#[derive(Debug, PartialEq)]
pub(crate) struct CashPlot {
    pub width: f32,
    pub dark: bool,
    pub heading: Option<String>,
    pub summary: Option<String>,
    pub accessible: bool,
    pub visible: bool,
    pub columns: Vec<CashColumn>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct CashAmount {
    pub mark: Option<u32>,
    pub label: Option<String>,
    pub ink: Option<String>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct CashColors {
    pub dark: bool,
    pub legend: Vec<(String, Option<u32>)>,
    pub amounts: Vec<CashAmount>,
    pub guides: Vec<(Option<String>, Option<u32>)>,
}

pub(crate) trait ChartGeometry: ChartPanel {
    fn cash_colors(&mut self, toggle_theme: bool) -> Result<CashColors, String>;
    fn compare_cash_flow(
        &mut self,
        widths: [u16; 2],
        toggle_theme: bool,
    ) -> Result<Vec<[CashPlot; 2]>, String>;
    fn arrange_cards(&mut self, width: GalleryWidth) -> Result<Layout, String>;
    fn view_report(&mut self, year: AnnualReport) -> Result<Report, String>;
    fn browse_styles(&mut self) -> Result<Styles, String>;
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Motion {
    ReturnToChart,
    Normal,
    Reduced,
}

pub(crate) struct FamilyPlayback {
    pub original: ReplayControl,
    pub settled: FamilyFrame,
    pub frames: Vec<FamilyFrame>,
}
pub(crate) struct FamilyFrame {
    pub control: ReplayControl,
    pub position: (f32, f32, f32),
    pub summary: String,
    pub drawing: FamilyDrawing,
    pub opacity: Vec<f32>,
}
#[derive(Debug, PartialEq)]
pub(crate) enum FamilyDrawing {
    Reveal {
        fraction: f32,
        dates: usize,
        future: Option<f32>,
    },
    Sweep {
        starts: Vec<f32>,
        leaders: Vec<[u8; 4]>,
    },
    Radial {
        distances: Vec<f32>,
        grid: Vec<Vec<(f32, f32)>>,
    },
    Columns {
        lengths: Vec<f32>,
    },
}

#[derive(Debug, PartialEq)]
pub(crate) struct ReplayControl {
    pub label: Option<String>,
    pub icon: Option<String>,
    pub icon_leads: bool,
    pub center: (f32, f32),
}
#[derive(Debug)]
pub(crate) struct ReplayFrame {
    pub control: ReplayControl,
    pub offset: f32,
    pub location: (f32, f32),
    pub summary: String,
    pub columns: Vec<f32>,
    pub reports: Vec<Statement>,
    pub stack: Vec<f32>,
    pub device_row_offset: Option<f32>,
    pub total: Option<String>,
}

#[derive(Debug)]
pub(crate) struct Statement {
    pub summary: String,
    pub location: (f32, f32),
    pub width: f32,
    pub revealed: f32,
    pub heading: String,
    pub period: String,
    pub finding: String,
    pub card_height: f32,
    pub card_visible: bool,
    pub bottom: f32,
}

#[derive(Debug)]
pub(crate) struct Shade {
    pub angle: f32,
    pub stops: [u32; 2],
    pub lightness: [f32; 2],
    pub hue: [f32; 2],
    pub radii: [f32; 4],
    pub breadth: f32,
    pub length: f32,
}
pub(crate) struct SolidBar {
    pub shade: Option<Shade>,
    pub reading: Option<String>,
    pub axis_label: Option<String>,
    pub value_label: Option<String>,
    pub color: Option<u32>,
    pub legend: Option<(String, u32)>,
    pub direction: Direction,
    pub fraction: f32,
    pub band: f32,
    pub baseline: f32,
    pub outline_size: usize,
}
pub(crate) struct SolidCard {
    pub note_position: Option<NotePosition>,
    pub second_tooltip: Option<String>,
    pub title: Option<String>,
    pub period: Option<String>,
    pub finding: Option<String>,
    pub note: Option<String>,
    pub summary: Option<String>,
    pub bars: Vec<SolidBar>,
    pub tooltip: Option<String>,
    pub pointer: Option<String>,
}

pub(crate) struct MonthlyCard {
    pub note_gap: Option<f32>,
    pub december_x: Option<f32>,
    pub title: Option<String>,
    pub period: Option<String>,
    pub note: Option<String>,
    pub trend: Option<String>,
    pub curves: Vec<MonthlyCurve>,
    pub january: Option<String>,
    pub december: Option<String>,
    pub ticks: Vec<String>,
    pub amounts: Vec<String>,
    pub years: Vec<(String, u32)>,
    pub trend_icon: Option<String>,
    pub december_dots: usize,
    pub footer_after: Option<String>,
    pub icon_after: Option<String>,
    pub icon_color: Option<String>,
    pub change_ink: Option<u32>,
}

pub(crate) struct MonthlyCurve {
    pub stroke_offsets: Vec<f32>,
    pub point_centers: Vec<f32>,
    pub last_tick_height: Option<f32>,
    pub span: f32,
    pub fade_angle: Option<f32>,
    pub stroke: Option<f32>,
    pub grid: Vec<(f32, usize)>,
    pub values: Vec<String>,
    pub heights: Vec<f32>,
    pub outline: Option<u32>,
    pub fill: Option<u32>,
    pub gradient: Vec<u32>,
    pub path: Vec<(f32, f32)>,
    pub point_sizes: Vec<usize>,
    pub point_extents: Vec<(f32, f32)>,
    pub baseline: Option<f32>,
    pub vertices: usize,
}

#[derive(Debug)]
pub(crate) struct DeviceSegment {
    pub height_fraction: f32,
    pub color: Option<u32>,
    pub base_gap: f32,
    pub center_offset: f32,
}

#[derive(Debug)]
pub(crate) struct DeviceStack {
    pub date: String,
    pub advance: Option<f32>,
    pub parts: Vec<DeviceSegment>,
    pub reading: DeviceReading,
}

#[derive(Debug)]
pub(crate) struct DeviceReading {
    pub tooltip: Option<String>,
    pub guide_offsets: Vec<f32>,
}
#[derive(Debug)]
pub(crate) struct DeviceKey {
    pub spacing: f32,
    pub text: String,
    pub swatch: Option<u32>,
    pub segment: Option<u32>,
    pub row: f32,
    pub left: f32,
    pub gap: f32,
    pub rise: f32,
}
#[derive(Debug)]
pub(crate) struct DeviceLegend {
    pub card_width: f32,
    pub width: f32,
    pub dates: Vec<String>,
    pub heading: f32,
    pub keys: Vec<DeviceKey>,
}

#[derive(Debug)]
pub(crate) struct CandleLabel {
    pub title: String,
    pub variant: String,
}

pub(crate) struct AnnualPair {
    pub reports: [AnnualCard; 2],
    pub distance_down: f32,
    pub gap_after_candles: f32,
    pub row_difference: f32,
}

pub(crate) struct AnnualCard {
    pub statement: Statement,
    pub flows: Vec<(Flow, Option<String>)>,
    pub note: String,
    pub headline_weight: Option<u16>,
    pub title_weight: Option<u16>,
    pub images: Vec<String>,
    pub gaps: [f32; 4],
}

pub(crate) struct ChartCaptions {
    pub dark: bool,
    pub cards: Vec<CaptionStyle>,
}
pub(crate) struct CaptionStyle {
    pub period: Option<String>,
    pub finding: Option<String>,
    pub note: Option<String>,
    pub title: String,
    pub weight: Option<u16>,
    pub note_weight: Option<u16>,
    pub ink: Option<String>,
    pub muted: Option<String>,
}

pub(crate) struct TrafficTransition {
    pub first_title: String,
    pub first_period: String,
    pub travel: f32,
    pub gap: f32,
    pub pie_title: Option<String>,
    pub pie_visible: bool,
    pub wedges: Vec<Wedge>,
}

#[derive(Debug)]
pub(crate) struct RowLabel {
    pub example: Example,
    pub title: String,
    pub period: Option<String>,
}

#[derive(Debug)]
pub(crate) struct PaintedRule {
    pub width: f32,
    pub height: f32,
    pub above: f32,
    pub below: f32,
    pub ink: u32,
}

pub(crate) struct RowWalk {
    pub width: f32,
    pub rows: Vec<Vec<RowLabel>>,
    pub positions: Vec<f32>,
    pub rules: Vec<PaintedRule>,
    pub dark: bool,
}

pub(crate) trait ChartScroll: ChartGeometry {
    fn scroll_to_traffic(&mut self) -> Result<TrafficTransition, String>;
    fn read_rows(&mut self, width: u16) -> Result<(Layout, RowWalk), String>;
}

#[derive(Debug)]
pub(crate) struct ColumnLabels {
    pub note_height: f32,
    pub months: Vec<String>,
    pub amounts: Vec<String>,
    pub axis: Vec<String>,
    pub ink: Option<u32>,
    pub trend: Option<String>,
    pub finding_top: f32,
    pub note_top: f32,
}
#[derive(Debug)]
pub(crate) struct ColumnReading {
    pub labels: ColumnLabels,
    pub tooltip: Option<String>,
    pub baseline: f32,
    pub height: f32,
    pub center: f32,
    pub radii: Option<[f32; 4]>,
}
pub(crate) struct DownloadPaint {
    pub tooltip: Option<String>,
    pub stops: Vec<[u32; 2]>,
}
pub(crate) struct DownloadMoves {
    pub resting: DownloadPaint,
    pub january: DownloadPaint,
    pub february: Option<DownloadPaint>,
}
pub(crate) struct NotePosition {
    pub left_offset: f32,
    pub gap_below: f32,
}

pub(crate) trait BarDetails: ChartPanel {
    fn signup_columns(&mut self) -> Result<Vec<ColumnReading>, String>;
    fn revenue_pair(&mut self) -> Result<Vec<ColumnReading>, String>;
    fn january_signup(&mut self) -> Result<ColumnReading, String>;
    fn start_downloads(&mut self) -> Result<DownloadMoves, String>;
    fn move_to_february(&mut self) -> Result<DownloadPaint, String>;
}

#[derive(Debug)]
pub(crate) enum PageControl {
    Editor(String),
    Action(String),
}
pub(crate) struct Introduction {
    pub title: Option<String>,
    pub description: Option<String>,
    pub gap: f32,
    pub controls: Vec<PageControl>,
}
#[derive(Debug)]
pub(crate) struct Footer {
    pub example: Example,
    pub finding: String,
    pub note: String,
    pub gap: f32,
}
pub(crate) struct Columns {
    pub width: f32,
    pub dark: bool,
    pub footers: Vec<Footer>,
    pub breaks: Vec<(Example, Vec<PaintedRule>)>,
}
pub(crate) trait ReadGallery: ChartGeometry {
    fn read_intro(&mut self) -> Result<Introduction, String>;
    fn read_columns(&mut self, layout: &Layout) -> Result<Columns, String>;
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Detail {
    Note,
    Finding,
    Heading,
    Period,
    Tick,
    Key,
    Swatch,
}
#[derive(Debug)]
pub(crate) struct Typeset {
    pub line_count: usize,
    pub rendered: String,
    pub font: Option<(String, f32)>,
    pub font_size: f32,
    pub available: f32,
    pub painted: f32,
    pub lines_height: f32,
}
#[derive(Debug)]
pub(crate) struct ChartLabel {
    pub tick_gap: Option<f32>,
    pub fit: Option<Typeset>,
    pub kind: Detail,
    pub text: Option<String>,
    pub width: f32,
    pub height: f32,
    pub clearance: f32,
}
#[derive(Debug)]
pub(crate) struct ComparisonArrow {
    pub left_inset: f32,
    pub size: [f32; 2],
    pub gap: f32,
    pub right_inset: f32,
}
#[derive(Debug)]
pub(crate) struct RegionalKeys {
    pub rows: Vec<usize>,
    pub plot_gap: f32,
    pub heading_gap: f32,
    pub period_gap: f32,
}
#[derive(Debug)]
pub(crate) struct LabelSet {
    pub comparison_arrow: Option<ComparisonArrow>,
    pub regional_keys: Option<RegionalKeys>,
    pub plot_top: f32,
    pub footer_tops: [f32; 2],
    pub plot_height: f32,
    pub text_gap: f32,
    pub example: Option<Example>,
    pub labels: Vec<ChartLabel>,
}
#[derive(Clone, Copy)]
pub(crate) enum PageSize {
    Reference,
    Wide,
    AbovePair,
    Paired,
    Single,
}
pub(crate) trait Reflow: ChartGeometry {
    fn read_page(&mut self, size: PageSize) -> Result<(Layout, Vec<LabelSet>), String>;
}

#[derive(Debug)]
pub(crate) struct GridReading {
    pub example: Example,
    pub extent: f32,
    pub span: f32,
    pub lines: Vec<(f32, usize)>,
}
