//! The stock sample uses stable record keys and calculates only the requested rows.

use super::{
    row_action, Button, Html, HtmlText, MenuCommand, NonZeroU32, NonZeroUsize, VirtualListViewport,
};
use crate::table_export::Snapshot;
use foundation_ui::components::collections::{DataColumn, DataTableWindow};
use std::fmt::Write as _;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Selection {
    #[default]
    None,
    Row(usize),
    Column(usize),
    Cell(usize, usize),
}

#[derive(Debug)]
pub(super) struct Stocks {
    pub(super) data: Snapshot,
    menu: Option<String>,
    options: std::collections::BTreeSet<&'static str>,
    size: &'static str,
    header: &'static str,
    selection: Selection,
    start: usize,
    column: usize,
    width: u32,
    jump: bool,
    context: usize,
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
        Self {
            data: Snapshot::default(),
            menu: None,
            options: [
                "resize", "order", "sort", "column", "row", "cell", "fixed", "groups",
            ]
            .into_iter()
            .collect(),
            size: "medium",
            header: "default",
            selection: Selection::None,
            start: 0,
            column: 1,
            width: 80,
            jump: false,
            context: 1,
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
        self.options.contains(option)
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

    fn reveal(&mut self, index: usize) {
        self.start = index.min(self.data.rows.saturating_sub(1));
        self.jump = true;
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
        if range.first() >= self.data.rows || self.start == range.first() {
            return false;
        }
        self.start = range.first();
        self.jump = false;
        self.load(range.end());
        true
    }

    fn toggle(&mut self, flag: &str) -> bool {
        if flag == "clear" {
            self.selection = Selection::None;
            return true;
        }
        let Some(&(key, _)) = OPTIONS.iter().find(|(key, _)| *key == flag) else {
            return false;
        };
        if !self.options.remove(key) {
            self.options.insert(key);
            if key == "refresh" {
                self.data.revision = self.data.revision.wrapping_add(1);
            }
        }
        true
    }

    fn go(&mut self, target: &str) -> bool {
        match target {
            "top" => self.reveal(0),
            "bottom" => {
                let end = self.data.rows;
                self.reveal(end - 1);
                self.load(end);
            }
            "5-3" | "10-7" => {
                let (row, col) = if target == "5-3" { (5, 3) } else { (10, 7) };
                self.reveal(row);
                self.column = col;
                self.selection = Selection::Cell(self.data.key(row), self.data.source(col));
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
                self.context = key;
                self.menu = Some("context".into());
            }
            "up" | "down" => {
                let next = if operation == "up" {
                    index.checked_sub(1)
                } else {
                    (index + 1 < self.data.rows).then_some(index + 1)
                };
                let next = match next {
                    Some(n) => n,
                    None if self.on("loop") => {
                        if operation == "up" {
                            self.data.rows - 1
                        } else {
                            0
                        }
                    }
                    None => return true,
                };
                self.reveal(next);
                self.selection = Selection::Row(self.data.key(next));
            }
            "tap" => self.selection = Selection::Row(key),
            _ => return false,
        }
        true
    }

    pub(super) fn change(&mut self, operation: &str, command: &str) -> bool {
        let previous = self.menu.take();
        match command {
            "size" | "header" | "rows" | "extra" | "options" | "go" => {
                if previous.as_deref() != Some(command) {
                    self.menu = Some(command.to_owned());
                }
            }
            "context-detail" => self.selection = Selection::Row(self.context),
            "widen" if self.on("resize") => self.width = if self.width == 80 { 112 } else { 80 },
            "move" if self.on("order") => self.data.swapped = !self.data.swapped,
            "sort" if self.on("sort") => {
                self.data.descending = !self.data.descending;
                if let Selection::Row(key) | Selection::Cell(key, _) = self.selection {
                    self.reveal(self.data.position(key));
                }
            }
            "column" if self.on("column") => {
                self.selection = Selection::Column(self.data.source(self.column));
            }
            "next" => self.column = (self.column + 4).min(self.data.columns() - 4),
            "previous" => self.column = self.column.saturating_sub(4).max(1),
            _ => {
                let Some((menu, item)) = command.split_once('-') else {
                    return false;
                };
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
                        if matches!(self.selection,Selection::Row(k)|Selection::Cell(k,_) if k>self.data.rows)
                        {
                            self.selection = Selection::None;
                        }
                        let row = match self.selection {
                            Selection::Row(k) | Selection::Cell(k, _) => self.data.position(k),
                            _ => 0,
                        };
                        self.reveal(row);
                    }
                    "extra" if EXTRA.iter().any(|(k, _)| *k == item) => {
                        self.data.extra = item.parse().expect("Read a column choice");
                        self.column = self.column.min(self.data.columns() - 4);
                        if matches!(self.selection,Selection::Column(c)|Selection::Cell(_,c) if c>=self.data.columns())
                        {
                            self.selection = Selection::None;
                        }
                    }
                    "heading" if self.on("column") => {
                        let Ok(col) = item.parse::<usize>() else {
                            return false;
                        };
                        if col >= self.data.columns() {
                            return false;
                        }
                        self.selection = Selection::Column(col);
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
                        self.selection = Selection::Cell(key, col);
                    }
                    _ => return false,
                }
            }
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
        let Some(menu) = self.menu.as_deref() else {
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
                    format!("Selected Row: {}", self.data.position(self.context)),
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
        let mut indices = (self.column..(self.column + 4).min(self.data.columns()))
            .map(|p| self.data.source(p))
            .collect::<Vec<_>>();
        if self.on("fixed") && !indices.contains(&44) {
            indices.push(44);
        }
        indices
            .into_iter()
            .map(|source| DataColumn {
                source,
                width: NonZeroU32::new(match source {
                    1 => self.width,
                    2 => 106,
                    _ => 78,
                })
                .unwrap(),
            })
            .collect()
    }

    fn grid_row<const SERVER: bool>(&self, index: usize, cols: &[DataColumn]) -> Html {
        let key = self.data.key(index);
        let height = self.height();
        let mut cells = Vec::new();
        if self.on("row-header") {
            let position = (index + 1).to_string();
            cells.push(foundation_ui_runtime::html!{<Text id={format!("stock-index-{key}")} width="32">{position}</Text>});
        }
        let row = button::<SERVER>(format!("stock-row-{key}"), key.to_string())
            .with_selected(self.selection == Selection::Row(key))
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
                self.selection == Selection::Cell(key, source)
                    || self.selection == Selection::Column(source),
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
            if self.data.descending {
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
        for col in cols {
            let title = Snapshot::title(col.source);
            let header = button::<SERVER>(format!("stock-heading-{}", col.source), title)
                .with_selected(self.selection == Selection::Column(col.source))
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
        let mut table = DataTableWindow::new(
            "stock-viewport",
            self.data.rows,
            visible,
            self.height(),
            row_action::<SERVER>(),
        );
        if self.jump {
            assert!(table.reveal(self.start));
        } else if let Some(range) = VirtualListViewport::new(self.start, self.start + visible.get())
        {
            table.scroll(range);
        }
        let range = table.range();
        let total = format!(
            "{} rows · {} columns",
            count(self.data.rows),
            self.data.columns()
        );
        let mut current = format!(
            "Current · rows {}–{} · columns {}–{}",
            range.start,
            range.end - 1,
            self.column,
            self.column + 3
        );
        if let Selection::Cell(key, col) = self.selection {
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
                .with_selected(self.menu.as_deref() == Some(name))
                .render(true)
        })
        .collect::<Vec<_>>();
        let menu = self.choices::<SERVER>();
        let tools = [
            ("widen", "Resize column", self.on("resize")),
            ("move", "Move column", self.on("order")),
            ("column", "Select column", self.on("column")),
            ("previous", "Previous columns", self.column > 1),
            (
                "next",
                "Next columns",
                self.column + 4 < self.data.columns(),
            ),
        ]
        .into_iter()
        .map(|(name, label, enabled)| {
            let mut control = button::<SERVER>(format!("stock-{name}"), label);
            if name == "column" {
                control = control.with_selected(
                    self.selection == Selection::Column(self.data.source(self.column)),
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
