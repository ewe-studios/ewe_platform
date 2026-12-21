//! Connect `DataTable` inputs and observations to the simulated desktop.

use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{Bounds, Pixels};
use std::future::{ready, Future};

use super::super::super::{
    dsl::Start,
    protocol::{
        Action, Area, Control, DataTablePanel, FileRecord, FileScroll, HeaderHeight, Jump, Key,
        Menu, Report, RowSize, Setting, StockTarget, Target, WheelDirection,
    },
};
use crate::simulated_datatable::{
    click, enter, export_host, filter_gallery, secondary_click, wheel, wheel_page, MemoryExport,
};

const FILE_VIEWPORT: &str = "data-table-viewport";
const STOCK_VIEWPORT: &str = "stock-viewport";

pub(in crate::datatable) struct DesktopDataTable {
    host: HeadlessDesktop,
    export: MemoryExport,
    file_viewport: Option<Bounds<Pixels>>,
    stock_row_height: Option<Pixels>,
}

impl DesktopDataTable {
    pub(in crate::datatable) async fn setup(server: bool, start: Start) -> Self {
        let export = MemoryExport::default();
        let mut host = match start {
            Start::DetailWithDestination | Start::PreviewWithDestination => {
                export_host(server, Some(export.clone())).await
            }
            Start::DetailWithoutDestination | Start::PreviewWithoutDestination => {
                export_host(server, None).await
            }
            Start::Catalog | Start::Detail | Start::NarrowPreview => crate::explorer(server).await,
        };
        match start {
            Start::Catalog => {}
            Start::Detail | Start::DetailWithDestination | Start::DetailWithoutDestination => {
                enter(&mut host, "DataTable");
            }
            Start::NarrowPreview => {
                host.resize(size(px(640.), px(760.)));
                filter_gallery(&mut host);
            }
            Start::PreviewWithDestination | Start::PreviewWithoutDestination => {
                filter_gallery(&mut host);
            }
        }
        Self {
            host,
            export,
            file_viewport: None,
            stock_row_height: None,
        }
    }

    fn scroll_stock_to(&mut self, record: usize) {
        let height = *self.stock_row_height.get_or_insert_with(|| {
            self.host
                .named_bounds("stock-row-1")
                .expect("Measure the first stock row")
                .size
                .height
        });
        self.host.scroll_to_offset(
            STOCK_VIEWPORT,
            height
                * -num_traits::ToPrimitive::to_f32(&(record - 1)).expect("Convert the row offset"),
        );
        self.host.redraw();
    }

    fn wheel_files(&mut self, direction: WheelDirection) {
        let delta = match direction {
            WheelDirection::Up => 160.,
            WheelDirection::Down => -160.,
        };
        wheel(&mut self.host, FILE_VIEWPORT, delta);
    }

    fn restore_file_viewport(&mut self) {
        let initial = self
            .file_viewport
            .expect("Measure the file list before scrolling");
        let current = self
            .host
            .named_bounds(FILE_VIEWPORT)
            .expect("Find the file list");
        let detail = self
            .host
            .named_bounds("panel-detail-scroll")
            .expect("Find the enclosing detail viewport");
        if current.center().y < detail.top() {
            wheel_page(&mut self.host, f32::from(initial.top() - current.top()));
        }
    }
}

fn area_prefix(area: Area) -> &'static str {
    match area {
        Area::Detail => "",
        Area::Preview => "gallery-",
    }
}

fn file_name(area: Area, record: FileRecord) -> String {
    let key = match record {
        FileRecord::Brief => "brief".to_owned(),
        FileRecord::Notes => "notes".to_owned(),
        FileRecord::Guide => "guide".to_owned(),
        FileRecord::Task(number) => format!("file-{number}"),
    };
    format!("{}data-table-select-{key}", area_prefix(area))
}

fn menu_name(menu: Menu) -> &'static str {
    match menu {
        Menu::Size => "size",
        Menu::Header => "header",
        Menu::Rows => "rows",
        Menu::Extra => "extra",
        Menu::Options => "options",
        Menu::Go => "go",
    }
}

fn size_name(size: RowSize) -> &'static str {
    match size {
        RowSize::ExtraSmall => "xsmall",
        RowSize::Small => "small",
        RowSize::Medium => "medium",
        RowSize::Large => "large",
        RowSize::FortyEight => "48",
    }
}

fn height_name(height: HeaderHeight) -> &'static str {
    match height {
        HeaderHeight::Forty => "40",
        HeaderHeight::FortyEight => "48",
        HeaderHeight::Default => "default",
    }
}

fn setting_name(setting: Setting) -> &'static str {
    match setting {
        Setting::Loop => "loop",
        Setting::Resize => "resize",
        Setting::Order => "order",
        Setting::Sort => "sort",
        Setting::Column => "column",
        Setting::Row => "row",
        Setting::Cell => "cell",
        Setting::Groups => "groups",
        Setting::RowHeader => "row-header",
        Setting::Fixed => "fixed",
        Setting::Refresh => "refresh",
        Setting::Stripes => "stripes",
        Setting::Loading => "loading",
        Setting::Lazy => "lazy",
        Setting::Clear => "clear",
    }
}

fn control_name(control: Control) -> &'static str {
    match control {
        Control::Widen => "widen",
        Control::Move => "move",
        Control::Sort => "sort",
        Control::Column => "column",
        Control::Next => "next",
        Control::Export => "export",
    }
}

fn stock_name(area: Area, target: StockTarget) -> String {
    let key = match target {
        StockTarget::Menu(menu) => menu_name(menu).to_owned(),
        StockTarget::Size(size) => format!("size-{}", size_name(size)),
        StockTarget::Header(height) => format!("header-{}", height_name(height)),
        StockTarget::RowCount(count) => format!("rows-{count}"),
        StockTarget::ExtraColumns(count) => format!("extra-{count}"),
        StockTarget::Setting(setting) => format!("option-{}", setting_name(setting)),
        StockTarget::Jump(Jump::Top) => "go-top".to_owned(),
        StockTarget::Jump(Jump::Bottom) => "go-bottom".to_owned(),
        StockTarget::Jump(Jump::CellAt(row, column)) => format!("go-{row}-{column}"),
        StockTarget::Control(control) => control_name(control).to_owned(),
        StockTarget::ContextSize48 => "context-48".to_owned(),
        StockTarget::ContextDetail => "context-detail".to_owned(),
        StockTarget::Record(record) => format!("row-{record}"),
        StockTarget::Cell(record, column) => format!("cell-{record}-{column}"),
        StockTarget::GroupHeaders => "groups".to_owned(),
        StockTarget::RowHeader(record) => format!("index-{record}"),
    };
    format!("{}stock-{key}", area_prefix(area))
}

fn target_name(target: Target) -> String {
    match target {
        Target::Detail => "DataTable".to_owned(),
        Target::Back => "panel-back".to_owned(),
        Target::File(area, record) => file_name(area, record),
        Target::FileSort => "data-table-sort-title".to_owned(),
        Target::FileLoadMore => "data-table-load-more".to_owned(),
        Target::FileReset => "data-table-reset".to_owned(),
        Target::Stock(area, target) => stock_name(area, target),
    }
}

impl DataTablePanel for DesktopDataTable {
    fn act(&mut self, action: Action) -> impl Future<Output = Option<bool>> {
        match action {
            Action::Enter(Target::Detail) => {
                enter(&mut self.host, "DataTable");
                self.file_viewport = self.host.named_bounds(FILE_VIEWPORT);
            }
            Action::Enter(target) => enter(&mut self.host, &target_name(target)),
            Action::Focus(target) => {
                return ready(Some(self.host.focus_named(&target_name(target))))
            }
            Action::ClickFile(record) => {
                click(&mut self.host, &file_name(Area::Detail, record));
            }
            Action::SecondaryClickStockRecord(record) => secondary_click(
                &mut self.host,
                &stock_name(Area::Detail, StockTarget::Record(record)),
            ),
            Action::Key(key) => {
                let name = match key {
                    Key::Up => "up",
                    Key::Down => "down",
                    Key::ContextMenu => "shift-f10",
                };
                self.host.press_key(name);
                if matches!(key, Key::Up | Key::Down) {
                    self.host.redraw();
                }
            }
            Action::WheelFiles(direction) => self.wheel_files(direction),
            Action::RestoreFileViewport => self.restore_file_viewport(),
            Action::ScrollFiles(position) => {
                let offset = match position {
                    FileScroll::Start => 0.,
                    FileScroll::NearEnd => -280.,
                };
                self.host.scroll_to_offset(FILE_VIEWPORT, px(offset));
                self.host.redraw();
            }
            Action::ScrollStockToRecord(record) => self.scroll_stock_to(record),
        }
        ready(None)
    }

    fn is_visible(&mut self, target: Target) -> impl Future<Output = bool> {
        ready(self.host.named_bounds(&target_name(target)).is_some())
    }

    fn selected(&mut self, target: Target) -> impl Future<Output = Option<bool>> {
        ready(self.host.selected_flag(&target_name(target)))
    }

    fn text(&mut self, report: Report) -> impl Future<Output = Option<String>> {
        ready(match report {
            Report::SelectedFile => self.host.named_text("data-table-selection"),
            Report::FileBatches => self.host.named_text("data-table-loading"),
            Report::StockRange => self.host.named_text("stock-range"),
            Report::StockTotal => self.host.named_text("stock-total"),
            Report::StockValue(record, column) => self
                .host
                .named_text(&stock_name(Area::Detail, StockTarget::Cell(record, column))),
        })
    }

    fn file_precedes(
        &mut self,
        first: FileRecord,
        second: FileRecord,
    ) -> impl Future<Output = bool> {
        let bounds = |record| {
            self.host
                .named_bounds(&file_name(Area::Detail, record))
                .unwrap_or_else(|| panic!("Find the file row {record:?}"))
        };
        ready(bounds(first).top() < bounds(second).top())
    }

    fn surface_error(&mut self) -> impl Future<Output = Option<String>> {
        ready(self.host.surface_error())
    }

    fn export_bytes(&mut self) -> impl Future<Output = Vec<u8>> {
        ready(self.export.bytes())
    }
}
