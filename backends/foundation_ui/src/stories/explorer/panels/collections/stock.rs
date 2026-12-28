//! The stock sample uses stable record keys and calculates only the requested rows.

use super::{
    row_action, Button, Html, HtmlText, MenuCommand, NonZeroU32, NonZeroUsize, VirtualListViewport,
};
use crate::components::collections::{
    data_table::{
        DataTableCellContent, DataTableColumnFixed, DataTableColumnSort, DataTableColumnSpec,
        DataTableGrid, DataTableGroupCell, DataTableSize,
    },
    DataColumn, DataTableSelection, DataTableSortDirection, DataTableState, DataTableWindow,
};
use crate::components::menus::{Menu, MenuCheckSide, MenuEntry, MenuIcons, MenuPopupPlacement};
use crate::stories::explorer::{
    document::{input_error, with_state},
    panels::Site,
    table_export::Snapshot,
};
use foundation_context::Ctx;
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{typed_action_reference, RenderPlatform},
};
use std::{borrow::Cow, fmt::Write as _};

#[derive(Debug)]
pub(super) struct Stocks {
    pub(super) data: Snapshot,
    table: DataTableState,
    size: &'static str,
    header: &'static str,
}

const OPTIONS: [(&str, &str); 14] = [
    ("loop", "Loop Selection"),
    ("resize", "Column Resize"),
    ("order", "Column Order"),
    ("sort", "Sortable"),
    ("column", "Column Selectable"),
    ("row", "Row Selectable"),
    ("cell", "Cell Selectable"),
    ("row-header", "Row Header"),
    ("fixed", "Fixed Column"),
    ("stripes", "Striped Rows"),
    ("loading", "Loading"),
    ("lazy", "Lazy Load"),
    ("refresh", "Refresh Data"),
    ("groups", "Group Headers"),
];
const SIZES: [(&str, &str); 5] = [
    ("48", "48px"),
    ("large", "Large"),
    ("medium", "Medium"),
    ("small", "Small"),
    ("xsmall", "XSmall"),
];
const HEIGHTS: [(&str, &str); 3] = [("default", "Default"), ("40", "40px"), ("48", "48px")];
const COUNTS: [(&str, &str); 5] = [
    ("100", "100"),
    ("500", "500"),
    ("5000", "5,000"),
    ("10000", "10,000"),
    ("1000000", "1,000,000"),
];
const EXTRA: [(&str, &str); 5] = [
    ("0", "None"),
    ("4", "4"),
    ("8", "8"),
    ("16", "16"),
    ("32", "32"),
];
const JUMPS: [(&str, &str); 4] = [
    ("top", "Top"),
    ("bottom", "Bottom"),
    ("5-3", "Cell 5:3"),
    ("10-7", "Cell 10:7"),
];

impl Default for Stocks {
    fn default() -> Self {
        let mut table = DataTableState::new()
            .with_first_column(1)
            .with_visible_column_count(4)
            .with_pinned_column(44)
            .with_flags([
                "resize", "order", "sort", "column", "row", "cell", "fixed", "groups",
            ]);
        // The stock snapshot starts sorted ascending by column 0, so seed the initial sort column.
        table.set_sort(Some(0), DataTableSortDirection::Ascending);
        Self {
            data: Snapshot::default(),
            table,
            size: "medium",
            header: "default",
        }
    }
}

fn count(n: usize) -> String {
    match n {
        1_000_000 => "1,000,000".to_owned(),
        1000.. => format!("{},{:03}", n / 1000, n % 1000),
        _ => n.to_string(),
    }
}

impl Stocks {
    pub(super) fn on(&self, option: &str) -> bool {
        self.table.has_flag(option)
    }

    fn map_extra_column(&self, position: usize) -> usize {
        if position + 1 == self.data.columns() {
            44
        } else if position >= 44 {
            position + 1
        } else {
            position
        }
    }

    fn source_at(&self, position: usize) -> usize {
        self.map_extra_column(self.table.source_column(position))
    }

    fn height(&self) -> NonZeroU32 {
        NonZeroU32::new(match self.size {
            "48" => 48,
            "large" => 40,
            "small" => 28,
            "xsmall" => 24,
            _ => 34,
        })
        .unwrap()
    }

    fn load(&mut self, end: usize) {
        if self.on("lazy")
            && !self.on("loading")
            && self.data.rows < 6000
            && end.saturating_add(150) >= self.data.rows
        {
            self.data.rows = (self.data.rows + 200).min(6000);
        }
    }

    pub(super) fn viewport(&mut self, range: VirtualListViewport) -> bool {
        if !self.table.update_viewport(self.data.rows, range) {
            return false;
        }
        self.load(range.end());
        true
    }

    fn toggle(&mut self, flag: &str) -> bool {
        if flag == "clear" {
            self.table.clear_selection();
            return true;
        }
        let Some(&(key, _)) = OPTIONS.iter().find(|(key, _)| *key == flag) else {
            return false;
        };
        let enabled = self.table.toggle_flag(key);
        if key == "fixed" {
            self.table.pin_column(44, enabled);
        }
        if enabled && key == "refresh" {
            self.data.revision = self.data.revision.wrapping_add(1);
        }
        true
    }

    fn go(&mut self, target: &str) -> bool {
        match target {
            "top" => self.table.reveal_row(0, self.data.rows),
            "bottom" => {
                let end = self.data.rows;
                self.table.reveal_row(end - 1, end);
                self.load(end);
            }
            "5-3" | "10-7" => {
                let (row, col) = if target == "5-3" { (5, 3) } else { (10, 7) };
                self.table.reveal_row(row, self.data.rows);
                self.table.set_first_column(col);
                self.table
                    .select_cell(self.data.key(row), self.source_at(col));
            }
            _ => return false,
        }
        true
    }

    fn select_row(&mut self, operation: &str, key: usize) -> bool {
        if !(1..=self.data.rows).contains(&key) || !self.on("row") {
            return false;
        }
        let index = self.data.position(key);
        match operation {
            "context" => {
                self.table.set_context_row(key);
                self.table.set_open_menu(Some("context".into()));
            }
            "up" | "down" => {
                self.table.step_row(
                    index,
                    operation == "down",
                    self.data.rows,
                    self.on("loop"),
                    |pos| self.data.key(pos),
                );
            }
            "tap" => {
                self.table.select_row(key);
            }
            _ => return false,
        }
        true
    }

    pub(super) fn change(&mut self, operation: &str, command: &str) -> bool {
        let previous = self.table.set_open_menu(None);
        match command {
            "size" | "header" | "rows" | "extra" | "options" | "go" => {
                if previous.as_deref() != Some(command) {
                    self.table.set_open_menu(Some(command.to_owned()));
                }
            }
            "context-detail" => {
                self.table.select_row(self.table.context_row());
            }
            "widen" if self.on("resize") => {
                let default = NonZeroU32::new(80).unwrap();
                let next = if self.table.column_width(1, default).get() == 80 {
                    112
                } else {
                    80
                };
                self.table
                    .set_column_width(1, NonZeroU32::new(next).unwrap());
            }
            "move" if self.on("order") => {
                self.table.swap_columns(1, 2, self.data.columns());
                self.data.swapped = self.table.source_column(1) == 2;
            }
            "sort" if self.on("sort") => {
                self.table.toggle_sort(0);
                self.data.descending = self.table.is_descending();
                if let DataTableSelection::Row(key) | DataTableSelection::Cell(key, _) =
                    self.table.selection()
                {
                    self.table
                        .reveal_row(self.data.position(key), self.data.rows);
                }
            }
            "column" if self.on("column") => {
                let source = self.source_at(self.table.first_column());
                self.table.select_column(source);
            }
            "next" => {
                self.table.page_columns(4, 1, self.data.columns());
            }
            "previous" => {
                self.table.page_columns(-4, 1, self.data.columns());
            }
            _ => {
                let Some((menu, item)) = command.split_once('-') else {
                    return false;
                };
                return self.change_menu(operation, menu, item);
            }
        }
        true
    }

    fn change_menu(&mut self, operation: &str, menu: &str, item: &str) -> bool {
        match menu {
            "size" | "context" => {
                let Some(&(choice, _)) = SIZES.iter().find(|(k, _)| *k == item) else {
                    return false;
                };
                self.size = choice;
            }
            "header" => {
                let Some(&(choice, _)) = HEIGHTS.iter().find(|(k, _)| *k == item) else {
                    return false;
                };
                self.header = choice;
            }
            "rows" if COUNTS.iter().any(|(k, _)| *k == item) => {
                self.data.rows = item.parse().expect("Read a row choice");
                self.table
                    .clamp_selection(self.data.rows, self.data.columns());
                let row = match self.table.selection() {
                    DataTableSelection::Row(k) | DataTableSelection::Cell(k, _) => {
                        self.data.position(k)
                    }
                    _ => 0,
                };
                self.table.reveal_row(row, self.data.rows);
            }
            "extra" if EXTRA.iter().any(|(k, _)| *k == item) => {
                self.data.extra = item.parse().expect("Read a column choice");
                self.table.clamp_columns(1, self.data.columns());
                self.table
                    .clamp_selection(self.data.rows, self.data.columns());
            }
            "heading" if self.on("column") => {
                let Ok(col) = item.parse::<usize>() else {
                    return false;
                };
                if col >= self.data.columns() {
                    return false;
                }
                self.table.select_column(col);
            }
            "option" => return self.toggle(item),
            "go" => return self.go(item),
            "row" => {
                return item
                    .parse()
                    .is_ok_and(|key| self.select_row(operation, key))
            }
            "cell" if self.on("cell") => {
                let Some((key, col)) = item.split_once('-') else {
                    return false;
                };
                let (Ok(key), Ok(col)) = (key.parse(), col.parse()) else {
                    return false;
                };
                if !(1..=self.data.rows).contains(&key) || col >= self.data.columns() {
                    return false;
                }
                self.table.select_cell(key, col);
            }
            _ => return false,
        }
        true
    }
}
fn button<const SERVER: bool>(name: impl Into<String>, label: impl Into<HtmlText>) -> Button {
    let name = name.into();
    let action = Button::new(name.clone(), label, row_action::<SERVER>())
        .with_value(name)
        .with_utility_classes("stock-compact");
    if SERVER {
        action.with_action_state()
    } else {
        action
    }
}

impl Stocks {
    fn choices<const SERVER: bool>(&self) -> Vec<Html> {
        let Some(menu) = self.table.open_menu() else {
            return Vec::new();
        };
        let entry = |name: String, label: String| {
            let item = MenuCommand::new(name.clone(), label, row_action::<SERVER>(), name);
            if SERVER {
                item.with_action_state()
            } else {
                item
            }
        };
        let mut choices = Vec::new();
        if menu == "context" {
            choices.push(
                entry(
                    "stock-context-detail".into(),
                    format!(
                        "Selected Row: {}",
                        self.data.position(self.table.context_row())
                    ),
                )
                .render(),
            );
        }
        let entries: &[(&str, &str)] = match menu {
            "size" | "context" => &SIZES,
            "header" => &HEIGHTS,
            "rows" => &COUNTS,
            "extra" => &EXTRA,
            "options" => &OPTIONS,
            "go" => &JUMPS,
            _ => return choices,
        };
        for &(key, label) in entries {
            let selected = match menu {
                "size" | "context" => key == self.size,
                "header" => key == self.header,
                "rows" => key == self.data.rows.to_string(),
                "extra" => key == self.data.extra.to_string(),
                "options" => self.on(key),
                _ => false,
            };
            let prefix = if menu == "options" { "option" } else { menu };
            choices.push(
                entry(format!("stock-{prefix}-{key}"), label.to_owned())
                    .with_checked(selected)
                    .render(),
            );
        }
        if menu == "options" {
            choices.push(entry("stock-option-clear".into(), "Clear Selection".into()).render());
        }
        choices
    }

    fn columns(&self) -> Vec<DataColumn> {
        self.table.visible_columns(
            self.data.columns(),
            |pos| self.map_extra_column(pos),
            |source| {
                NonZeroU32::new(match source {
                    1 => 80,
                    2 => 106,
                    _ => 78,
                })
                .unwrap()
            },
        )
    }

    fn grid_row<const SERVER: bool>(&self, index: usize, cols: &[DataColumn]) -> Html {
        let key = self.data.key(index);
        let height = self.height();
        let selection = self.table.selection();
        let mut cells = Vec::new();
        if self.on("row-header") {
            let position = (index + 1).to_string();
            cells.push(foundation_ui_runtime::html!{<Text id={format!("stock-index-{key}")} width="32">{position}</Text>});
        }
        let row = button::<SERVER>(format!("stock-row-{key}"), key.to_string())
            .with_selected(selection == DataTableSelection::Row(key))
            .with_utility_classes("data-table-row data-table-record context-trigger stock-compact");
        cells.push(
            DataColumn {
                source: 0,
                width: NonZeroU32::new(68).unwrap(),
            }
            .cell(row, self.on("row"), height),
        );
        for col in cols {
            let source = col.source;
            let cell = button::<SERVER>(
                format!("stock-cell-{key}-{source}"),
                self.data.value(key, source),
            )
            .with_selected(
                selection == DataTableSelection::Cell(key, source)
                    || selection == DataTableSelection::Column(source),
            );
            cells.push(col.cell(cell, self.on("cell"), height));
        }
        let striped = self.on("stripes") && index % 2 == 1;
        let name = if striped {
            format!("stock-stripe-{key}")
        } else {
            format!("stock-record-{key}")
        };
        DataTableWindow::row(name, cells, striped)
    }

    fn headings<const SERVER: bool>(&self, cols: &[DataColumn]) -> Html {
        let height = NonZeroU32::new(self.header.parse().unwrap_or(self.height().get())).unwrap();
        let sort = button::<SERVER>(
            "stock-sort",
            if self.table.is_descending() {
                "ID ↓"
            } else {
                "ID ↑"
            },
        )
        .with_utility_classes("data-table-header stock-compact stock-heading");
        let mut headings = Vec::new();
        if self.on("row-header") {
            headings.push(foundation_ui_runtime::html! {<Text width="32">{"#"}</Text>});
        }
        headings.push(
            DataColumn {
                source: 0,
                width: NonZeroU32::new(68).unwrap(),
            }
            .cell(sort, self.on("sort"), height),
        );
        let selection = self.table.selection();
        for col in cols {
            let title = Snapshot::title(col.source);
            let header = button::<SERVER>(format!("stock-heading-{}", col.source), title)
                .with_selected(selection == DataTableSelection::Column(col.source))
                .with_utility_classes("data-table-header stock-compact stock-heading");
            headings.push(col.cell(header, self.on("column"), height));
        }
        DataTableWindow::row("stock-headings".into(), headings, false)
    }

    fn groups(&self, cols: &[DataColumn]) -> Html {
        if self.on("groups") {
            let labels = cols
                .iter()
                .map(|c| match c.source {
                    0..=3 => "Stock / Identity",
                    4..=5 => "Market Data / Change",
                    6..=9 => "Market Data / Turnover",
                    10..=12 => "Market Data / Momentum",
                    13..=16 => "Quotes / Order Book",
                    17..=20 => "Quotes / Session",
                    21..=23 => "Stats / Activity",
                    24..=25 => "Stats / Valuation",
                    26..=27 => "Stats / Ratios",
                    28..=35 => "Extended Hours / Pre & Post Market",
                    36..=38 => "Shares & Rankings / Shares",
                    44 => "Quote / Last",
                    _ => "Shares & Rankings / Rankings",
                })
                .collect::<Vec<_>>();
            let mut labels = labels;
            labels.dedup();
            let text = labels.join(" · ");
            foundation_ui_runtime::html! {<Text id="stock-groups">{text}</Text>}
        } else {
            Html::new()
        }
    }
    pub(super) fn render<const SERVER: bool>(&self) -> Html {
        let cols = self.columns();
        let visible = NonZeroUsize::new(4).unwrap();
        let table = self.table.window(
            "stock-viewport",
            self.data.rows,
            visible,
            self.height(),
            row_action::<SERVER>(),
        );
        let range = table.range();
        let first_col = self.table.first_column();
        let total = format!(
            "{} rows · {} columns",
            count(self.data.rows),
            self.data.columns()
        );
        let mut current = format!(
            "Current · rows {}–{} · columns {}–{}",
            range.start,
            range.end - 1,
            first_col,
            first_col + 3
        );
        if let DataTableSelection::Cell(key, col) = self.table.selection() {
            write!(current, " · cell {}:{}", self.data.position(key), col)
                .expect("Writing to a string succeeds");
        }
        if self.on("lazy") && self.data.rows >= 6000 {
            current.push_str(" · complete");
        }
        let toolbar = [
            ("size", format!("Size: {}", self.size)),
            ("header", format!("Header: {}", self.header)),
            ("rows", format!("Rows: {}", count(self.data.rows))),
            ("extra", format!("Extra Columns: {}", self.data.extra)),
            ("options", "Options".into()),
            ("go", "Go To".into()),
        ]
        .into_iter()
        .map(|(name, label)| {
            button::<SERVER>(format!("stock-{name}"), label)
                .with_selected(self.table.open_menu() == Some(name))
                .render(true)
        })
        .collect::<Vec<_>>();
        let menu = self.choices::<SERVER>();
        let tools = [
            ("widen", "Resize column", self.on("resize")),
            ("move", "Move column", self.on("order")),
            ("column", "Select column", self.on("column")),
            ("previous", "Previous columns", first_col > 1),
            (
                "next",
                "Next columns",
                first_col + 4 < self.data.columns(),
            ),
        ]
        .into_iter()
        .map(|(name, label, enabled)| {
            let mut control = button::<SERVER>(format!("stock-{name}"), label);
            if name == "column" {
                control = control.with_selected(
                    self.table.selection()
                        == DataTableSelection::Column(self.source_at(first_col)),
                );
            }
            control.render(enabled && !self.on("loading"))
        })
        .collect::<Vec<_>>();
        let export = button::<SERVER>("stock-export", "Export CSV")
            .with_utility_classes("local-export")
            .with_value(self.data.token())
            .render(!self.on("loading"));
        let body = if self.on("loading") {
            foundation_ui_runtime::html! {<Text id="stock-loading">{"Loading…"}</Text>}
        } else {
            let headings = self.headings::<SERVER>(&cols);
            let groups = self.groups(&cols);
            let rows = table.render(|index| self.grid_row::<SERVER>(index, &cols));
            let height = (self.height().get()
                * u32::try_from(visible.get()).expect("Stock viewport row count"))
            .to_string();
            foundation_ui_runtime::html! {<Stack class="data-table">{groups}{headings}<Stack height={height}>{rows}</Stack></Stack>}
        };
        foundation_ui_runtime::html! {
            <Stack id="stock-table" class="explorer-detail-flow">
                <Stack axis="horizontal" class="explorer-wrapping-row" spacing="4">{toolbar}{export}</Stack>
                <Stack axis="horizontal" class="explorer-wrapping-row" spacing="4">{menu}</Stack>
                <Stack axis="horizontal" class="explorer-wrapping-row" spacing="4">{tools}</Stack>
                {body}
                <Text id="stock-total">{total}</Text>
                <Text id="stock-range">{current}</Text>
            </Stack>
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum GalleryMenu {
    #[default]
    None,
    Size,
    Header,
    Rows,
    Extra,
    Options,
    GoTo,
}

#[derive(Clone, Debug)]
struct StockRow {
    id: usize,
    market: &'static str,
    name: &'static str,
    symbol: &'static str,
    price: f64,
    change: f64,
    change_percent: f64,
    volume: f64,
    turnover: f64,
    market_cap: f64,
    ttm: f64,
    five_mins_ranking: f64,
    th60_days_ranking: f64,
    year_change_percent: f64,
    bid: f64,
    bid_volume: f64,
    ask: f64,
    ask_volume: f64,
    open: f64,
    prev_close: f64,
    high: f64,
    low: f64,
    turnover_rate: f64,
    rise_rate: f64,
    amplitude: f64,
    pe_status: f64,
    pb_status: f64,
    volume_ratio: f64,
    bid_ask_ratio: f64,
    latest_pre_close: f64,
    latest_post_close: f64,
    pre_market_cap: f64,
    pre_market_percent: f64,
    pre_market_change: f64,
    post_market_cap: f64,
    post_market_percent: f64,
    post_market_change: f64,
    float_cap: f64,
    shares: f64,
    shares_float: f64,
    day_5_ranking: f64,
    day_10_ranking: f64,
    day_30_ranking: f64,
    day_120_ranking: f64,
    day_250_ranking: f64,
}

type ReferenceStockRow = (
    usize,
    &'static str,
    &'static str,
    &'static str,
    f64,
    f64,
    f64,
    f64,
);

const REFERENCE_STOCKS: &[ReferenceStockRow] = &[
    (0, "US", "Oshkosh Corp.", "OSK", 378.71, -1.51, -0.40, 48.50),
    (1, "US", "Oshkosh Corp.", "OSK", 37.01, 2.76, 7.46, 47.05),
    (2, "US", "Nucor Corp.", "NUE", 894.97, -0.69, -0.08, 12.85),
    (3, "US", "Atlassian Corp.", "TEAM", 448.57, 39.55, 8.82, 4.01),
    (4, "US", "Kazia Therapeutics Ltd. ADR", "KZIA", 212.97, -2.82, -1.32, 41.27),
    (5, "US", "Rockwell Automation Inc.", "ROK", 29.55, -0.12, -0.41, 20.57),
    (6, "US", "Apple Inc.", "AAPL", 890.39, 48.64, 5.46, 3.23),
    (7, "US", "China Eastern Airlines Corp. Ltd. ADR", "CEA", 892.82, -15.18, -1.70, 13.70),
    (8, "US", "UP Fintech Holding Ltd. ADR", "TIGR", 415.51, -11.20, -2.69, 28.51),
    (9, "US", "McDonald's Corp.", "MCD", 779.17, -25.54, -3.28, 9.05),
    (10, "HK", "Sino Biopharmaceutical Ltd.", "1177.HK", 674.29, -12.81, -1.90, 48.33),
    (11, "HK", "WH Group Ltd.", "0288.HK", 531.56, 25.99, 4.89, 3.31),
    (12, "US", "H World Group Ltd. ADR", "HTHT", 418.23, 12.70, 3.04, 34.59),
    (13, "US", "Visa Inc.", "V", 830.46, -50.94, -6.13, 12.60),
    (14, "US", "Eli Lilly and Co.", "LLY", 503.32, -23.34, -4.64, 35.95),
    (15, "US", "Merck & Co. Inc.", "MRK", 377.64, 28.52, 7.55, 24.71),
    (16, "US", "Atlassian Corp.", "TEAM", 645.00, -15.96, -2.47, 30.02),
    (17, "US", "ServiceNow Inc.", "NOW", 608.82, -22.98, -3.77, 27.52),
    (18, "US", "Viomi Technology Co. Ltd. ADR", "VIOT", 537.80, 1.81, 0.34, 16.00),
    (19, "HK", "Li Ning Co. Ltd.", "2331.HK", 605.48, -28.59, -4.72, 47.79),
    (20, "US", "Atlassian Corp.", "TEAM", 703.41, -14.47, -2.06, 30.50),
    (21, "US", "iQIYI Inc. ADR", "IQ", 777.54, -16.61, -2.14, 22.16),
    (22, "US", "Campbell Soup Co.", "CPB", 258.45, -9.14, -3.54, 14.57),
    (23, "HK", "Tencent Holdings Ltd.", "0700.HK", 763.45, 27.45, 3.60, 19.68),
    (24, "US", "Intuitive Surgical Inc.", "ISRG", 22.97, 1.76, 7.64, 6.77),
    (25, "US", "Stanley Black & Decker Inc.", "SWK", 907.88, 71.96, 7.93, 14.75),
    (26, "US", "Intel Corp.", "INTC", 193.05, 10.31, 5.34, 6.95),
    (27, "US", "Huaneng Power International Inc. ADR", "HNP", 111.49, 9.12, 8.18, 44.72),
    (28, "HK", "China Everbright International Ltd.", "0708.HK", 587.97, 46.75, 7.95, 41.90),
    (29, "US", "SOS Ltd. ADR", "SOS", 572.83, -15.89, -2.77, 15.92),
    (30, "HK", "Fuyao Glass Industry Group Co. Ltd.", "2196.HK", 715.64, -68.25, -9.54, 17.94),
    (31, "HK", "Hang Lung Properties Ltd.", "0101.HK", 593.04, 47.44, 8.00, 6.54),
];

const EXTRA_COUNTERS: &[(&str, &str, &str)] = &[
    ("AAPL", "Apple Inc.", "US"),
    ("MSFT", "Microsoft Corp.", "US"),
    ("GOOGL", "Alphabet Inc. Class A", "US"),
    ("AMZN", "Amazon.com Inc.", "US"),
    ("META", "Meta Platforms Inc.", "US"),
    ("TSLA", "Tesla Inc.", "US"),
    ("NVDA", "NVIDIA Corp.", "US"),
    ("JPM", "JPMorgan Chase & Co.", "US"),
    ("0700.HK", "Tencent Holdings Ltd.", "HK"),
    ("0941.HK", "China Mobile Ltd.", "HK"),
    ("9988.HK", "Alibaba Group Holding Ltd.", "HK"),
    ("3690.HK", "Meituan", "HK"),
    ("1299.HK", "AIA Group Ltd.", "HK"),
    ("0005.HK", "HSBC Holdings plc", "HK"),
    ("0388.HK", "Hong Kong Exchanges and Clearing Ltd.", "HK"),
    ("2318.HK", "Ping An Insurance Group Co.", "HK"),
];

fn rank_score(id: usize, factor: usize) -> f64 {
    f64::from(u32::try_from(id.wrapping_mul(factor) % 900).unwrap_or(0))
}

impl StockRow {
    fn from_reference(row: ReferenceStockRow) -> Self {
        let (id, market, name, symbol, price, change, change_pct, vol_m) = row;
        let volume = vol_m * 1_000_000.0;
        let change_percent = change_pct / 100.0;
        Self::build(id, market, name, symbol, price, change, change_percent, volume)
    }

    fn synthetic(id: usize, seed: u64) -> Self {
        let counter_len = u64::try_from(EXTRA_COUNTERS.len()).unwrap_or(1);
        let seed_offset = usize::try_from(seed % counter_len).unwrap_or(0);
        let (symbol, name, market) = EXTRA_COUNTERS[(id + seed_offset) % EXTRA_COUNTERS.len()];
        let h = (id as u64)
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(seed.wrapping_mul(1_442_695_040_888_963_407));
        let price = 15.0 + f64::from(u32::try_from((h >> 8) % 97000).unwrap_or(0)) / 100.0;
        let pct_bps = f64::from(i32::try_from((h >> 24) % 1990).unwrap_or(0) - 995);
        let change_percent = pct_bps / 10_000.0;
        let change = price * change_percent;
        let volume =
            (1.5 + f64::from(u32::try_from((h >> 40) % 4850).unwrap_or(0)) / 100.0) * 1_000_000.0;
        Self::build(id, market, name, symbol, price, change, change_percent, volume)
    }

    #[allow(clippy::too_many_arguments, reason = "Constructs all stock quote metrics together")]
    fn build(
        id: usize,
        market: &'static str,
        name: &'static str,
        symbol: &'static str,
        price: f64,
        change: f64,
        change_percent: f64,
        volume: f64,
    ) -> Self {
        let shares =
            1_200_000_000.0 + f64::from(u32::try_from(id % 19).unwrap_or(0)) * 150_000_000.0;
        let turnover = volume * price;
        let phase = f64::from(u32::try_from((id * 37) % 100).unwrap_or(0)) / 100.0;
        Self {
            id,
            market,
            name,
            symbol,
            price,
            change,
            change_percent,
            volume,
            turnover,
            market_cap: price * shares,
            ttm: 12.0 + phase * 40.0,
            five_mins_ranking: rank_score(id, 19),
            th60_days_ranking: rank_score(id, 29),
            year_change_percent: change_percent * 2.5,
            bid: price * 0.998,
            bid_volume: volume * 0.01,
            ask: price * 1.002,
            ask_volume: volume * 0.012,
            open: price - change * 0.5,
            prev_close: price - change,
            high: price * 1.03,
            low: price * 0.97,
            turnover_rate: 0.02 + phase * 0.08,
            rise_rate: 0.05 + phase * 0.2,
            amplitude: 0.03 + phase * 0.07,
            pe_status: 14.0 + phase * 25.0,
            pb_status: 1.5 + phase * 6.0,
            volume_ratio: 0.6 + phase * 1.8,
            bid_ask_ratio: 0.8 + phase * 0.9,
            latest_pre_close: price * 0.995,
            latest_post_close: price * 1.004,
            pre_market_cap: price * shares,
            pre_market_percent: change_percent * 0.25,
            pre_market_change: change * 0.25,
            post_market_cap: price * shares,
            post_market_percent: -change_percent * 0.15,
            post_market_change: -change * 0.15,
            float_cap: price * shares * 0.72,
            shares,
            shares_float: shares * 0.72,
            day_5_ranking: rank_score(id, 13),
            day_10_ranking: rank_score(id, 17),
            day_30_ranking: rank_score(id, 23),
            day_120_ranking: rank_score(id, 31),
            day_250_ranking: rank_score(id, 41),
        }
    }

    fn symbol_code(&self) -> Cow<'static, str> {
        if self.symbol.contains('.') {
            Cow::Borrowed(self.symbol)
        } else {
            Cow::Owned(format!("{}.{}", self.symbol, self.market))
        }
    }
}

fn compact_num(val: f64) -> String {
    const UNITS: [(f64, &str); 4] = [(1e12, "T"), (1e9, "B"), (1e6, "M"), (1e3, "K")];
    UNITS
        .into_iter()
        .find(|(scale, _)| val.abs() >= *scale)
        .map_or_else(
            || format!("{val:.2}"),
            |(scale, unit)| format!("{:.2}{unit}", val / scale),
        )
}

fn format_stock_cell(stock: &StockRow, key: &str) -> Option<(String, &'static str)> {
    let text = match key {
        "id" => stock.id.to_string(),
        "market" => stock.market.to_owned(),
        "symbol" => return Some((stock.symbol_code().into_owned(), "kit-dt-cell-symbol")),
        "name" => return Some((stock.name.to_owned(), "kit-dt-cell-name")),
        "price" => return Some((format!("{:.2}", stock.price), "kit-dt-cell-price")),
        "change" => format!("{:+.2}", stock.change),
        "change_percent" => format!("{:+.2}%", stock.change_percent * 100.0),
        "volume" => compact_num(stock.volume),
        "turnover" => compact_num(stock.turnover),
        "market_cap" => compact_num(stock.market_cap),
        "ttm" => compact_num(stock.ttm),
        "five_mins_ranking" => format!("{:.0}", stock.five_mins_ranking),
        "th60_days_ranking" => format!("{:.0}", stock.th60_days_ranking),
        "year_change_percent" => format!("{:+.2}%", stock.year_change_percent * 100.0),
        "bid" => format!("{:.2}", stock.bid),
        "bid_volume" => compact_num(stock.bid_volume),
        "ask" => format!("{:.2}", stock.ask),
        "ask_volume" => compact_num(stock.ask_volume),
        "open" => format!("{:.2}", stock.open),
        "prev_close" => format!("{:.2}", stock.prev_close),
        "high" => format!("{:.2}", stock.high),
        "low" => format!("{:.2}", stock.low),
        "turnover_rate" => format!("{:.2}%", stock.turnover_rate * 100.0),
        "rise_rate" => format!("{:.2}%", stock.rise_rate * 100.0),
        "amplitude" => format!("{:.2}%", stock.amplitude * 100.0),
        "pe_status" => format!("{:.2}", stock.pe_status),
        "pb_status" => format!("{:.2}", stock.pb_status),
        "volume_ratio" => format!("{:.2}", stock.volume_ratio),
        "bid_ask_ratio" => format!("{:.2}", stock.bid_ask_ratio),
        "latest_pre_close" => format!("{:.2}", stock.latest_pre_close),
        "latest_post_close" => format!("{:.2}", stock.latest_post_close),
        "pre_market_cap" => compact_num(stock.pre_market_cap),
        "pre_market_percent" => format!("{:+.2}%", stock.pre_market_percent * 100.0),
        "pre_market_change" => format!("{:+.2}", stock.pre_market_change),
        "post_market_cap" => compact_num(stock.post_market_cap),
        "post_market_percent" => format!("{:+.2}%", stock.post_market_percent * 100.0),
        "post_market_change" => format!("{:+.2}", stock.post_market_change),
        "float_cap" => compact_num(stock.float_cap),
        "shares" => compact_num(stock.shares),
        "shares_float" => compact_num(stock.shares_float),
        "day_5_ranking" => format!("{:.0}", stock.day_5_ranking),
        "day_10_ranking" => format!("{:.0}", stock.day_10_ranking),
        "day_30_ranking" => format!("{:.0}", stock.day_30_ranking),
        "day_120_ranking" => format!("{:.0}", stock.day_120_ranking),
        "day_250_ranking" => format!("{:.0}", stock.day_250_ranking),
        _ => return None,
    };
    Some((text, "kit-dt-cell-default"))
}

fn change_class(val: f64) -> &'static str {
    if val > 0.0 {
        "kit-dt-gain"
    } else if val < 0.0 {
        "kit-dt-loss"
    } else {
        "kit-dt-cell-default"
    }
}

fn percent_bg_class(val: f64) -> &'static str {
    if val > 0.0 {
        "kit-dt-pct-gain"
    } else if val < 0.0 {
        "kit-dt-pct-loss"
    } else {
        ""
    }
}

fn build_stock_rows(count: usize, seed: u64) -> Vec<StockRow> {
    (0..count)
        .map(|id| {
            if seed == 0 {
                if let Some(&row) = REFERENCE_STOCKS.get(id) {
                    return StockRow::from_reference(row);
                }
            }
            StockRow::synthetic(id, seed)
        })
        .collect()
}

fn core_stock_columns() -> Vec<DataTableColumnSpec> {
    let w = |n: u32| NonZeroU32::new(n).unwrap();
    vec![
        DataTableColumnSpec::new("id", "ID")
            .with_width(w(60))
            .fixed(DataTableColumnFixed::Left),
        DataTableColumnSpec::new("market", "Market")
            .with_width(w(60))
            .fixed(DataTableColumnFixed::Left),
        DataTableColumnSpec::new("name", "Name")
            .with_width(w(180))
            .fixed(DataTableColumnFixed::Left)
            .resizable(false),
        DataTableColumnSpec::new("symbol", "Symbol")
            .with_width(w(100))
            .fixed(DataTableColumnFixed::Left)
            .sortable()
            .resizable(false),
        DataTableColumnSpec::new("change", "Chg")
            .sortable()
            .text_right()
            .zero_padding(),
        DataTableColumnSpec::new("change_percent", "Chg%")
            .sortable()
            .text_right()
            .zero_padding(),
        DataTableColumnSpec::new("volume", "Volume")
            .text_right()
            .zero_padding(),
        DataTableColumnSpec::new("turnover", "Turnover")
            .text_right()
            .zero_padding(),
        DataTableColumnSpec::new("market_cap", "Market Cap")
            .text_right()
            .zero_padding(),
        DataTableColumnSpec::new("ttm", "TTM").text_right().zero_padding(),
        DataTableColumnSpec::new("five_mins_ranking", "5m Ranking")
            .text_right()
            .zero_padding(),
        DataTableColumnSpec::new("th60_days_ranking", "60d Ranking").text_right(),
        DataTableColumnSpec::new("year_change_percent", "Year Chg%").text_right(),
        DataTableColumnSpec::new("bid", "Bid").text_right().zero_padding(),
        DataTableColumnSpec::new("bid_volume", "Bid Vol")
            .text_right()
            .zero_padding(),
        DataTableColumnSpec::new("ask", "Ask").text_right().zero_padding(),
        DataTableColumnSpec::new("ask_volume", "Ask Vol")
            .text_right()
            .zero_padding(),
        DataTableColumnSpec::new("open", "Open")
            .text_right()
            .zero_padding(),
        DataTableColumnSpec::new("prev_close", "Prev Close")
            .text_right()
            .zero_padding(),
        DataTableColumnSpec::new("high", "High")
            .text_right()
            .zero_padding(),
        DataTableColumnSpec::new("low", "Low").text_right().zero_padding(),
        DataTableColumnSpec::new("turnover_rate", "Turnover Rate").text_right(),
        DataTableColumnSpec::new("rise_rate", "Rise Rate").text_right(),
        DataTableColumnSpec::new("amplitude", "Amplitude").text_right(),
        DataTableColumnSpec::new("pe_status", "P/E").text_right(),
        DataTableColumnSpec::new("pb_status", "P/B").text_right(),
        DataTableColumnSpec::new("volume_ratio", "Volume Ratio")
            .text_right()
            .zero_padding(),
        DataTableColumnSpec::new("bid_ask_ratio", "Bid Ask Ratio")
            .text_right()
            .zero_padding(),
    ]
}

fn extended_stock_columns() -> [DataTableColumnSpec; 16] {
    [
        DataTableColumnSpec::new("latest_pre_close", "Latest Pre Close").text_right(),
        DataTableColumnSpec::new("latest_post_close", "Latest Post Close").text_right(),
        DataTableColumnSpec::new("pre_market_cap", "Pre Mkt Cap").text_right(),
        DataTableColumnSpec::new("pre_market_percent", "Pre Mkt%").text_right(),
        DataTableColumnSpec::new("pre_market_change", "Pre Mkt Chg").text_right(),
        DataTableColumnSpec::new("post_market_cap", "Post Mkt Cap").text_right(),
        DataTableColumnSpec::new("post_market_percent", "Post Mkt%").text_right(),
        DataTableColumnSpec::new("post_market_change", "Post Mkt Chg").text_right(),
        DataTableColumnSpec::new("float_cap", "Float Cap").text_right(),
        DataTableColumnSpec::new("shares", "Shares").text_right(),
        DataTableColumnSpec::new("shares_float", "Float Shares").text_right(),
        DataTableColumnSpec::new("day_5_ranking", "5d Ranking").text_right(),
        DataTableColumnSpec::new("day_10_ranking", "10d Ranking").text_right(),
        DataTableColumnSpec::new("day_30_ranking", "30d Ranking").text_right(),
        DataTableColumnSpec::new("day_120_ranking", "120d Ranking").text_right(),
        DataTableColumnSpec::new("day_250_ranking", "250d Ranking").text_right(),
    ]
}

fn kit_columns(
    extra: usize,
    sort_col: Option<usize>,
    sort_dir: DataTableSortDirection,
) -> Vec<DataTableColumnSpec> {
    let mut cols = core_stock_columns();
    cols.extend(extended_stock_columns());
    for ix in 1..=extra {
        cols.push(DataTableColumnSpec::new(
            Cow::Owned(format!("extra_{ix}")),
            Cow::Owned(format!("Column {ix}")),
        ));
    }
    cols.push(
        DataTableColumnSpec::new("price", "Price")
            .fixed(DataTableColumnFixed::Right)
            .sortable()
            .text_right()
            .zero_padding()
            .resizable(false),
    );
    if let Some(active) = sort_col {
        if let Some(col) = cols.get_mut(active) {
            if col.sort != DataTableColumnSort::None {
                col.sort = match sort_dir {
                    DataTableSortDirection::Ascending => DataTableColumnSort::Ascending,
                    DataTableSortDirection::Descending => DataTableColumnSort::Descending,
                };
            }
        }
    }
    cols
}

fn kit_group_headers(extra: usize) -> Vec<Vec<DataTableGroupCell>> {
    vec![
        vec![
            DataTableGroupCell::new("Stock", 4),
            DataTableGroupCell::new("Market Data", 9),
            DataTableGroupCell::new("Quotes", 8),
            DataTableGroupCell::new("Stats", 7),
            DataTableGroupCell::new("Extended Hours", 8),
            DataTableGroupCell::new("Shares & Rankings", 8 + extra),
            DataTableGroupCell::new("Quote", 1),
        ],
        vec![
            DataTableGroupCell::new("Identity", 4),
            DataTableGroupCell::new("Change", 2),
            DataTableGroupCell::new("Turnover", 4),
            DataTableGroupCell::new("Momentum", 3),
            DataTableGroupCell::new("Order Book", 4),
            DataTableGroupCell::new("Session", 4),
            DataTableGroupCell::new("Activity", 3),
            DataTableGroupCell::new("Valuation", 2),
            DataTableGroupCell::new("Ratios", 2),
            DataTableGroupCell::new("Pre & Post Market", 8),
            DataTableGroupCell::new("Shares", 3),
            DataTableGroupCell::new("Rankings", 5 + extra),
            DataTableGroupCell::new("Last", 1),
        ],
    ]
}

#[derive(Clone, Copy, Debug)]
struct GalleryFlags(u16);

impl GalleryFlags {
    const LOOP_SELECTION: u16 = 1 << 0;
    const COL_RESIZABLE: u16 = 1 << 1;
    const COL_MOVABLE: u16 = 1 << 2;
    const SORTABLE: u16 = 1 << 3;
    const COL_SELECTABLE: u16 = 1 << 4;
    const ROW_SELECTABLE: u16 = 1 << 5;
    const CELL_SELECTABLE: u16 = 1 << 6;
    const ROW_HEADER: u16 = 1 << 7;
    const COL_FIXED: u16 = 1 << 8;
    const STRIPED: u16 = 1 << 9;
    const LOADING: u16 = 1 << 10;
    const LAZY_LOAD: u16 = 1 << 11;
    const REFRESH_DATA: u16 = 1 << 12;
    const SHOW_GROUP_HEADERS: u16 = 1 << 13;
    const EOF: u16 = 1 << 14;

    const DEFAULT: Self = Self(
        Self::LOOP_SELECTION
            | Self::COL_RESIZABLE
            | Self::COL_MOVABLE
            | Self::SORTABLE
            | Self::COL_SELECTABLE
            | Self::ROW_SELECTABLE
            | Self::ROW_HEADER
            | Self::COL_FIXED
            | Self::SHOW_GROUP_HEADERS,
    );

    const fn has(self, mask: u16) -> bool {
        (self.0 & mask) != 0
    }

    const fn set(&mut self, mask: u16, enabled: bool) {
        if enabled {
            self.0 |= mask;
        } else {
            self.0 &= !mask;
        }
    }

    const fn toggle(&mut self, mask: u16) -> bool {
        self.0 ^= mask;
        self.has(mask)
    }
}

/// Interactive desktop `DataTable` gallery matching the `gpui-kit` stock table.
#[derive(Debug)]
pub(in super::super) struct Gallery {
    rows: Vec<StockRow>,
    extra_columns: usize,
    size: DataTableSize,
    header_row_height: Option<NonZeroU32>,
    menu: GalleryMenu,
    scroll_start: usize,
    viewport_length: Option<NonZeroUsize>,
    first_scrollable_col: usize,
    selection: DataTableSelection,
    sort_col: Option<usize>,
    sort_dir: DataTableSortDirection,
    flags: GalleryFlags,
    seed: u64,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            rows: build_stock_rows(5000, 0),
            extra_columns: 0,
            size: DataTableSize::Medium,
            header_row_height: None,
            menu: GalleryMenu::None,
            scroll_start: 0,
            viewport_length: None,
            first_scrollable_col: 0,
            selection: DataTableSelection::None,
            sort_col: None,
            sort_dir: DataTableSortDirection::Ascending,
            flags: GalleryFlags::DEFAULT,
            seed: 0,
        }
    }
}

struct LocalDataTableGallery;
struct ServerDataTableGallery;

#[foundation_ui_runtime::view_defaults(name = "change_explorer_data_table_gallery")]
impl RenderPlatform for LocalDataTableGallery {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "DataTable gallery actions update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        handle::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerDataTableGallery {
    type State = String;
    type Input = String;
    const NAME: &'static str = "change_explorer_data_table_gallery";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "DataTable gallery actions update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        handle::<true, _>(ctx, &event.state, &event)
    }
}

pub(in super::super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerDataTableGallery)
    } else {
        actions.register(LocalDataTableGallery)
    }
}

fn gallery_action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerDataTableGallery, String>()
    } else {
        typed_action_reference::<LocalDataTableGallery, String>()
    }
}

fn handle<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let gallery = &mut document.panel_state.collections.stock_gallery;
        if event.event_name == "viewport" {
            let range: VirtualListViewport = event
                .input_value
                .parse()
                .map_err(|_| input_error("Read a valid DataTable viewport range"))?;
            gallery.update_viewport(range);
            return Site::for_panel(document, "DataTable")?.replace::<SERVER>(
                ctx,
                document,
                "DataTable",
            );
        }
        if !matches!(event.event_name.as_str(), "tap" | "click") {
            return Err(input_error("Activate a DataTable control"));
        }
        if !gallery.apply(event.input_value.as_str()) {
            return Err(input_error("Choose a valid DataTable gallery command"));
        }
        Site::for_panel(document, "DataTable")?.replace::<SERVER>(ctx, document, "DataTable")
    })?
}

impl Gallery {
    fn update_viewport(&mut self, range: VirtualListViewport) {
        if range.first() >= self.rows.len() {
            return;
        }
        self.scroll_start = range.first();
        self.viewport_length = NonZeroUsize::new(range.end().saturating_sub(range.first()));
        if self.flags.has(GalleryFlags::LAZY_LOAD)
            && !self.flags.has(GalleryFlags::LOADING)
            && self.rows.len() < 6000
            && range.end().saturating_add(150) >= self.rows.len()
        {
            let start = self.rows.len();
            let next_len = (start + 200).min(6000);
            for id in start..next_len {
                self.rows.push(StockRow::synthetic(id, self.seed));
            }
            self.flags.set(GalleryFlags::EOF, next_len >= 6000);
        }
    }

    fn toggle_menu(&mut self, target: GalleryMenu) {
        self.menu = if self.menu == target {
            GalleryMenu::None
        } else {
            target
        };
    }

    fn apply_sort(&mut self, col_ix: usize) {
        if !self.flags.has(GalleryFlags::SORTABLE) {
            return;
        }
        if self.sort_col == Some(col_ix) {
            self.sort_dir = self.sort_dir.toggled();
        } else {
            self.sort_col = Some(col_ix);
            self.sort_dir = DataTableSortDirection::Ascending;
        }
        let cols = kit_columns(self.extra_columns, self.sort_col, self.sort_dir);
        let Some(key) = cols.get(col_ix).map(|c| c.key.as_ref()) else {
            return;
        };
        let desc = self.sort_dir == DataTableSortDirection::Descending;
        match key {
            "id" => self.rows.sort_by(|a, b| if desc { b.id.cmp(&a.id) } else { a.id.cmp(&b.id) }),
            "symbol" => self.rows.sort_by(|a, b| {
                let ord = if desc {
                    b.symbol_code().cmp(&a.symbol_code())
                } else {
                    a.symbol_code().cmp(&b.symbol_code())
                };
                ord.then_with(|| a.id.cmp(&b.id))
            }),
            "change" => self.rows.sort_by(|a, b| {
                let ord = if desc {
                    b.change.partial_cmp(&a.change)
                } else {
                    a.change.partial_cmp(&b.change)
                }
                .unwrap_or(std::cmp::Ordering::Equal);
                ord.then_with(|| a.id.cmp(&b.id))
            }),
            "change_percent" => self.rows.sort_by(|a, b| {
                let ord = if desc {
                    b.change_percent.partial_cmp(&a.change_percent)
                } else {
                    a.change_percent.partial_cmp(&b.change_percent)
                }
                .unwrap_or(std::cmp::Ordering::Equal);
                ord.then_with(|| a.id.cmp(&b.id))
            }),
            "price" => self.rows.sort_by(|a, b| {
                let ord = if desc {
                    b.price.partial_cmp(&a.price)
                } else {
                    a.price.partial_cmp(&b.price)
                }
                .unwrap_or(std::cmp::Ordering::Equal);
                ord.then_with(|| a.id.cmp(&b.id))
            }),
            _ => {}
        }
    }

    fn apply_prefix_command(&mut self, command: &str) -> Option<bool> {
        if let Some(col) = command.strip_prefix("sort:") {
            let Ok(col_ix) = col.parse::<usize>() else {
                return Some(false);
            };
            self.menu = GalleryMenu::None;
            self.apply_sort(col_ix);
            return Some(true);
        }
        if let Some(col) = command.strip_prefix("col:") {
            let Ok(col_ix) = col.parse::<usize>() else {
                return Some(false);
            };
            self.menu = GalleryMenu::None;
            if self.flags.has(GalleryFlags::COL_SELECTABLE) {
                self.selection = DataTableSelection::Column(col_ix);
            }
            return Some(true);
        }
        if let Some(rest) = command.strip_prefix("cell:") {
            let Some((r, c)) = rest.split_once(':') else {
                return Some(false);
            };
            let (Ok(row_ix), Ok(col_ix)) = (r.parse::<usize>(), c.parse::<usize>()) else {
                return Some(false);
            };
            self.menu = GalleryMenu::None;
            if self.flags.has(GalleryFlags::CELL_SELECTABLE) {
                self.selection = DataTableSelection::Cell(row_ix, col_ix);
            }
            return Some(true);
        }
        if let Some(row) = command.strip_prefix("row:") {
            let Ok(row_ix) = row.parse::<usize>() else {
                return Some(false);
            };
            self.menu = GalleryMenu::None;
            if self.flags.has(GalleryFlags::ROW_SELECTABLE) {
                self.selection = DataTableSelection::Row(row_ix);
            }
            return Some(true);
        }
        None
    }

    fn apply_option_command(&mut self, command: &str) -> bool {
        match command {
            "opt-loop" => {
                self.flags.toggle(GalleryFlags::LOOP_SELECTION);
            }
            "opt-resize" => {
                self.flags.toggle(GalleryFlags::COL_RESIZABLE);
            }
            "opt-order" => {
                self.flags.toggle(GalleryFlags::COL_MOVABLE);
            }
            "opt-sort" => {
                self.flags.toggle(GalleryFlags::SORTABLE);
            }
            "opt-column" => {
                self.flags.toggle(GalleryFlags::COL_SELECTABLE);
            }
            "opt-row" => {
                self.flags.toggle(GalleryFlags::ROW_SELECTABLE);
            }
            "opt-cell" => {
                self.flags.toggle(GalleryFlags::CELL_SELECTABLE);
            }
            "opt-row-header" => {
                self.flags.toggle(GalleryFlags::ROW_HEADER);
            }
            "opt-fixed" => {
                self.flags.toggle(GalleryFlags::COL_FIXED);
            }
            "opt-stripes" => {
                self.flags.toggle(GalleryFlags::STRIPED);
            }
            "opt-loading" => {
                self.flags.toggle(GalleryFlags::LOADING);
            }
            "opt-lazy" => {
                self.flags.toggle(GalleryFlags::LAZY_LOAD);
            }
            "opt-refresh" => {
                if self.flags.toggle(GalleryFlags::REFRESH_DATA) {
                    self.seed = self.seed.wrapping_add(1);
                    self.rows = build_stock_rows(self.rows.len(), self.seed);
                }
            }
            "opt-groups" => {
                self.flags.toggle(GalleryFlags::SHOW_GROUP_HEADERS);
            }
            "opt-clear" => {
                self.selection = DataTableSelection::None;
                self.menu = GalleryMenu::None;
            }
            _ => return false,
        }
        true
    }

    fn apply(&mut self, command: &str) -> bool {
        if let Some(handled) = self.apply_prefix_command(command) {
            return handled;
        }
        if self.apply_option_command(command) {
            return true;
        }
        match command {
            "menu-size" => self.toggle_menu(GalleryMenu::Size),
            "menu-header" => self.toggle_menu(GalleryMenu::Header),
            "menu-rows" => self.toggle_menu(GalleryMenu::Rows),
            "menu-extra" => self.toggle_menu(GalleryMenu::Extra),
            "menu-options" => self.toggle_menu(GalleryMenu::Options),
            "menu-go" => self.toggle_menu(GalleryMenu::GoTo),
            "size-48" => {
                self.size = DataTableSize::Custom(NonZeroU32::new(48).unwrap());
                self.menu = GalleryMenu::None;
            }
            "size-large" => {
                self.size = DataTableSize::Large;
                self.menu = GalleryMenu::None;
            }
            "size-medium" => {
                self.size = DataTableSize::Medium;
                self.menu = GalleryMenu::None;
            }
            "size-small" => {
                self.size = DataTableSize::Small;
                self.menu = GalleryMenu::None;
            }
            "size-xsmall" => {
                self.size = DataTableSize::XSmall;
                self.menu = GalleryMenu::None;
            }
            "header-default" => {
                self.header_row_height = None;
                self.menu = GalleryMenu::None;
            }
            "header-40" => {
                self.header_row_height = NonZeroU32::new(40);
                self.menu = GalleryMenu::None;
            }
            "header-48" => {
                self.header_row_height = NonZeroU32::new(48);
                self.menu = GalleryMenu::None;
            }
            "rows-100" | "rows-500" | "rows-5000" | "rows-10000" | "rows-1000000" => {
                let count: usize = command
                    .strip_prefix("rows-")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(5000);
                self.rows = build_stock_rows(count, self.seed);
                self.scroll_start = 0;
                self.viewport_length = None;
                self.flags.set(GalleryFlags::EOF, count <= 50);
                self.menu = GalleryMenu::None;
            }
            "extra-0" | "extra-4" | "extra-8" | "extra-16" | "extra-32" => {
                self.extra_columns = command
                    .strip_prefix("extra-")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0);
                self.menu = GalleryMenu::None;
            }
            "go-top" => {
                self.scroll_start = 0;
                self.first_scrollable_col = 0;
                self.menu = GalleryMenu::None;
            }
            "go-bottom" => {
                self.scroll_start = self.rows.len().saturating_sub(32);
                self.menu = GalleryMenu::None;
            }
            "go-5-3" => {
                self.scroll_start = 5.min(self.rows.len().saturating_sub(1));
                self.first_scrollable_col = 0;
                self.selection = DataTableSelection::Cell(5, 3);
                self.menu = GalleryMenu::None;
            }
            "go-10-7" => {
                self.scroll_start = 10.min(self.rows.len().saturating_sub(1));
                self.first_scrollable_col = 3;
                self.selection = DataTableSelection::Cell(10, 7);
                self.menu = GalleryMenu::None;
            }
            _ => return false,
        }
        true
    }

    fn render_dropdown<const SERVER: bool>(
        id: &str,
        label: String,
        menu_value: &str,
        edge_class: &str,
        open: bool,
        entries: Vec<MenuEntry>,
        act: &str,
    ) -> Html {
        let trigger_id = format!("kit-dt-{id}");
        let mut trigger = Button::new(trigger_id.clone(), label.clone(), act.to_owned())
            .with_value(menu_value.to_owned())
            .with_utility_classes(format!("kit-dt-toolbar-btn {edge_class}"));
        if SERVER {
            trigger = trigger.with_action_state();
        }
        Menu::new(format!("kit-dt-{id}-wrap"), label, trigger, entries)
            .with_rich_items(true)
            .with_check_side(MenuCheckSide::Left)
            .with_icons(MenuIcons::from_root("/explorer-media"))
            .with_popup_id(format!("kit-dt-{id}-menu"))
            .with_popup_anchor(trigger_id)
            .with_popup_placement(MenuPopupPlacement::Dropdown)
            .with_popup_classes("kit-menu-popup kit-alert-menu")
            .render(open)
    }

    fn toolbar_cmd<const SERVER: bool>(
        act: &str,
        id: String,
        label: &'static str,
        val: &str,
        checked: Option<bool>,
    ) -> MenuEntry {
        let mut entry = MenuCommand::new(id, label, act.to_owned(), val.to_owned());
        if let Some(checked) = checked {
            entry = entry.with_checked(checked);
        }
        if SERVER {
            entry = entry.with_action_state();
        }
        MenuEntry::Command(entry)
    }

    fn render_size_and_header_menus<const SERVER: bool>(&self, act: &str) -> (Html, Html) {
        let size_menu = Self::render_dropdown::<SERVER>(
            "size",
            format!("Size: {}", self.size.label()),
            "menu-size",
            "joined-left",
            self.menu == GalleryMenu::Size,
            vec![
                Self::toolbar_cmd::<SERVER>(
                    act,
                    "kit-dt-size-48".into(),
                    "48px",
                    "size-48",
                    Some(matches!(self.size, DataTableSize::Custom(_))),
                ),
                Self::toolbar_cmd::<SERVER>(
                    act,
                    "kit-dt-size-large".into(),
                    "Large",
                    "size-large",
                    Some(self.size == DataTableSize::Large),
                ),
                Self::toolbar_cmd::<SERVER>(
                    act,
                    "kit-dt-size-medium".into(),
                    "Medium",
                    "size-medium",
                    Some(self.size == DataTableSize::Medium),
                ),
                Self::toolbar_cmd::<SERVER>(
                    act,
                    "kit-dt-size-small".into(),
                    "Small",
                    "size-small",
                    Some(self.size == DataTableSize::Small),
                ),
                Self::toolbar_cmd::<SERVER>(
                    act,
                    "kit-dt-size-xsmall".into(),
                    "XSmall",
                    "size-xsmall",
                    Some(self.size == DataTableSize::XSmall),
                ),
            ],
            act,
        );

        let header_label = self
            .header_row_height
            .map_or_else(|| "Default".to_owned(), |h| format!("{}px", h.get()));
        let header_menu = Self::render_dropdown::<SERVER>(
            "header",
            format!("Header Row Height: {header_label}"),
            "menu-header",
            "joined-center",
            self.menu == GalleryMenu::Header,
            vec![
                Self::toolbar_cmd::<SERVER>(
                    act,
                    "kit-dt-header-default".into(),
                    "Default",
                    "header-default",
                    Some(self.header_row_height.is_none()),
                ),
                Self::toolbar_cmd::<SERVER>(
                    act,
                    "kit-dt-header-40".into(),
                    "40px",
                    "header-40",
                    Some(self.header_row_height.map(NonZeroU32::get) == Some(40)),
                ),
                Self::toolbar_cmd::<SERVER>(
                    act,
                    "kit-dt-header-48".into(),
                    "48px",
                    "header-48",
                    Some(self.header_row_height.map(NonZeroU32::get) == Some(48)),
                ),
            ],
            act,
        );
        (size_menu, header_menu)
    }

    fn render_rows_and_extra_menus<const SERVER: bool>(&self, act: &str) -> (Html, Html) {
        let rows_count = self.rows.len();
        let rows_menu = Self::render_dropdown::<SERVER>(
            "rows",
            format!("Rows: {rows_count}"),
            "menu-rows",
            "joined-center",
            self.menu == GalleryMenu::Rows,
            vec![
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-rows-100".into(), "100", "rows-100", Some(rows_count == 100)),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-rows-500".into(), "500", "rows-500", Some(rows_count == 500)),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-rows-5000".into(), "5,000", "rows-5000", Some(rows_count == 5000)),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-rows-10000".into(), "10,000", "rows-10000", Some(rows_count == 10000)),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-rows-1000000".into(), "1,000,000", "rows-1000000", Some(rows_count == 1_000_000)),
            ],
            act,
        );

        let extra_menu = Self::render_dropdown::<SERVER>(
            "extra",
            format!("Extra Columns: {}", self.extra_columns),
            "menu-extra",
            "joined-center",
            self.menu == GalleryMenu::Extra,
            vec![
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-extra-0".into(), "None", "extra-0", Some(self.extra_columns == 0)),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-extra-4".into(), "4", "extra-4", Some(self.extra_columns == 4)),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-extra-8".into(), "8", "extra-8", Some(self.extra_columns == 8)),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-extra-16".into(), "16", "extra-16", Some(self.extra_columns == 16)),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-extra-32".into(), "32", "extra-32", Some(self.extra_columns == 32)),
            ],
            act,
        );
        (rows_menu, extra_menu)
    }

    fn render_options_and_go_menus<const SERVER: bool>(&self, act: &str) -> (Html, Html) {
        let f = self.flags;
        let options_menu = Self::render_dropdown::<SERVER>(
            "options",
            "Options".to_owned(),
            "menu-options",
            "joined-center",
            self.menu == GalleryMenu::Options,
            vec![
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-opt-loop".into(), "Loop Selection", "opt-loop", Some(f.has(GalleryFlags::LOOP_SELECTION))),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-opt-resize".into(), "Column Resize", "opt-resize", Some(f.has(GalleryFlags::COL_RESIZABLE))),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-opt-order".into(), "Column Order", "opt-order", Some(f.has(GalleryFlags::COL_MOVABLE))),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-opt-sort".into(), "Sortable", "opt-sort", Some(f.has(GalleryFlags::SORTABLE))),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-opt-column".into(), "Column Selectable", "opt-column", Some(f.has(GalleryFlags::COL_SELECTABLE))),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-opt-row".into(), "Row Selectable", "opt-row", Some(f.has(GalleryFlags::ROW_SELECTABLE))),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-opt-cell".into(), "Cell Selectable", "opt-cell", Some(f.has(GalleryFlags::CELL_SELECTABLE))),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-opt-row-header".into(), "Row Header", "opt-row-header", Some(f.has(GalleryFlags::ROW_HEADER))),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-opt-fixed".into(), "Fixed Column", "opt-fixed", Some(f.has(GalleryFlags::COL_FIXED))),
                MenuEntry::Separator,
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-opt-stripes".into(), "Striped Rows", "opt-stripes", Some(f.has(GalleryFlags::STRIPED))),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-opt-loading".into(), "Loading", "opt-loading", Some(f.has(GalleryFlags::LOADING))),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-opt-lazy".into(), "Lazy Load", "opt-lazy", Some(f.has(GalleryFlags::LAZY_LOAD))),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-opt-refresh".into(), "Refresh Data", "opt-refresh", Some(f.has(GalleryFlags::REFRESH_DATA))),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-opt-groups".into(), "Group Headers", "opt-groups", Some(f.has(GalleryFlags::SHOW_GROUP_HEADERS))),
                MenuEntry::Separator,
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-opt-clear".into(), "Clear Selection", "opt-clear", None),
            ],
            act,
        );

        let go_menu = Self::render_dropdown::<SERVER>(
            "go",
            "Go To".to_owned(),
            "menu-go",
            "joined-center",
            self.menu == GalleryMenu::GoTo,
            vec![
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-go-top".into(), "Top", "go-top", None),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-go-bottom".into(), "Bottom", "go-bottom", None),
                MenuEntry::Separator,
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-go-5-3".into(), "Cell 5:3", "go-5-3", None),
                Self::toolbar_cmd::<SERVER>(act, "kit-dt-go-10-7".into(), "Cell 10:7", "go-10-7", None),
            ],
            act,
        );
        (options_menu, go_menu)
    }

    fn render_toolbar<const SERVER: bool>(&self, act: &str) -> Html {
        let (size_menu, header_menu) = self.render_size_and_header_menus::<SERVER>(act);
        let (rows_menu, extra_menu) = self.render_rows_and_extra_menus::<SERVER>(act);
        let (options_menu, go_menu) = self.render_options_and_go_menus::<SERVER>(act);

        let export_snapshot = Snapshot {
            rows: self.rows.len(),
            extra: self.extra_columns,
            descending: self.sort_dir == DataTableSortDirection::Descending,
            swapped: false,
            revision: u32::try_from(self.seed & 0xffff).unwrap_or(0),
        };
        let mut export = Button::new("kit-dt-export", "Export CSV", row_action::<SERVER>())
            .with_value(export_snapshot.token())
            .with_utility_classes("kit-dt-toolbar-btn joined-right local-export");
        if SERVER {
            export = export.with_action_state();
        }
        let export_btn = export.render(true);

        foundation_ui_runtime::html! {
            <Stack id="kit-dt-toolbar" class="kit-dt-toolbar" axis="horizontal" align="center" spacing="0">
                {size_menu}{header_menu}{rows_menu}{extra_menu}{options_menu}{go_menu}{export_btn}
            </Stack>
        }
    }

    fn render_stock_cell(stock: &StockRow, key: &str) -> DataTableCellContent {
        let Some((text, base_class)) = format_stock_cell(stock, key) else {
            let txt = foundation_ui_runtime::html! {
                <Text class="kit-dt-text-muted">{"--"}</Text>
            };
            return DataTableCellContent::new(txt);
        };
        let (text_class, cell_class) = match key {
            "id" => ("kit-dt-text-muted", ""),
            "market" => (
                if stock.market == "US" {
                    "kit-dt-market-us"
                } else {
                    "kit-dt-market-hk"
                },
                "",
            ),
            "change" => (change_class(stock.change), ""),
            "pre_market_change" => (change_class(stock.pre_market_change), ""),
            "post_market_change" => (change_class(stock.post_market_change), ""),
            "change_percent" => (
                change_class(stock.change_percent),
                percent_bg_class(stock.change_percent),
            ),
            "year_change_percent" => (
                change_class(stock.year_change_percent),
                percent_bg_class(stock.year_change_percent),
            ),
            "pre_market_percent" => (
                change_class(stock.pre_market_percent),
                percent_bg_class(stock.pre_market_percent),
            ),
            "post_market_percent" => (
                change_class(stock.post_market_percent),
                percent_bg_class(stock.post_market_percent),
            ),
            _ => (base_class, ""),
        };
        let el = foundation_ui_runtime::html! {
            <Text class={text_class}>{text}</Text>
        };
        DataTableCellContent::new(el).with_cell_class(cell_class)
    }

    fn footer_summary(&self, col_count: usize) -> (String, String) {
        let total_text = format!(
            "Total · {} rows · {} columns",
            self.rows.len(),
            col_count
        );
        let row_range = match self.viewport_length {
            Some(len) => self.scroll_start..self.scroll_start.saturating_add(len.get()).min(self.rows.len()),
            None => 0..0,
        };
        let col_range = if self.viewport_length.is_some() {
            self.first_scrollable_col..(self.first_scrollable_col + 5).min(col_count)
        } else {
            0..0
        };
        let mut current_text = format!("Current · rows {row_range:?} · columns {col_range:?}");
        if let DataTableSelection::Cell(r, c) = self.selection {
            write!(current_text, " · cell {r}:{c}").expect("Write cell selection");
        }
        if self.flags.has(GalleryFlags::EOF) {
            current_text.push_str(" · complete");
        }
        (total_text, current_text)
    }

    pub(in super::super) fn render<const SERVER: bool>(
        &self,
        ctx: &Ctx,
        state: &super::State,
    ) -> Html {
        let act = gallery_action::<SERVER>();
        let toolbar = self.render_toolbar::<SERVER>(&act);
        let columns = kit_columns(self.extra_columns, self.sort_col, self.sort_dir);
        let groups = if self.flags.has(GalleryFlags::SHOW_GROUP_HEADERS) {
            kit_group_headers(self.extra_columns)
        } else {
            Vec::new()
        };

        let mut grid = DataTableGrid::new("kit-dt-grid", &columns, self.rows.len(), act.clone())
            .with_viewport(
                "kit-dt-viewport",
                act,
                self.scroll_start,
                self.viewport_length,
            )
            .with_group_headers(&groups)
            .with_size(self.size)
            .with_header_row_height(self.header_row_height)
            .with_striped(self.flags.has(GalleryFlags::STRIPED))
            .with_row_header(self.flags.has(GalleryFlags::ROW_HEADER))
            .with_loading(self.flags.has(GalleryFlags::LOADING))
            .with_fixed_columns(self.flags.has(GalleryFlags::COL_FIXED))
            .with_sortable(self.flags.has(GalleryFlags::SORTABLE))
            .with_selection_modes(
                self.flags.has(GalleryFlags::ROW_SELECTABLE),
                self.flags.has(GalleryFlags::COL_SELECTABLE),
                self.flags.has(GalleryFlags::CELL_SELECTABLE),
            )
            .with_selection(self.selection)
            .with_first_scrollable_col(self.first_scrollable_col);
        if SERVER {
            grid = grid.with_action_state();
        }

        let table_html = grid.render(|row_ix, col_ix| {
            Self::render_stock_cell(&self.rows[row_ix], columns[col_ix].key.as_ref())
        });
        let (total_text, current_text) = self.footer_summary(columns.len());

        let legacy_body = super::data_table::<SERVER>(state, ctx);
        let reset = super::control::<SERVER>(
            "DataTable",
            "reset",
            foundation_i18n::text!(ctx, "Reset sample"),
        );

        foundation_ui_runtime::html! {
            <Stack id="kit-dt-page" class="example-block kit-dt-page" spacing="0">
                {toolbar}
                <Stack id="kit-dt-body" class="kit-dt-body" spacing="0">
                    {table_html}
                    <Stack id="kit-dt-footer" class="kit-dt-footer" axis="horizontal" align="center">
                        <Text id="kit-dt-total" class="kit-dt-footer-text">{total_text}</Text>
                        <Text id="kit-dt-current" class="kit-dt-footer-text">{current_text}</Text>
                    </Stack>
                </Stack>
                <Stack id="data-table-legacy-controls" class="kit-combo-commands">
                    {legacy_body}{reset}
                </Stack>
            </Stack>
        }
    }
}
