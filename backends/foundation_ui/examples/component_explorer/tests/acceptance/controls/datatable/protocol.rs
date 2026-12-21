//! Define record identities, controls, and observations for the `DataTable` examples.

#[derive(Clone, Copy, Debug)]
pub(super) enum Area {
    Detail,
    Preview,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum FileRecord {
    Brief,
    Notes,
    Guide,
    Task(usize),
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Menu {
    Size,
    Header,
    Rows,
    Extra,
    Options,
    Go,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum RowSize {
    ExtraSmall,
    Small,
    Medium,
    Large,
    FortyEight,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum HeaderHeight {
    Forty,
    FortyEight,
    Default,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Setting {
    Loop,
    Resize,
    Order,
    Sort,
    Column,
    Row,
    Cell,
    Groups,
    RowHeader,
    Fixed,
    Refresh,
    Stripes,
    Loading,
    Lazy,
    Clear,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Jump {
    Top,
    Bottom,
    CellAt(usize, usize),
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Control {
    Widen,
    Move,
    Sort,
    Column,
    Next,
    Export,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum StockTarget {
    Menu(Menu),
    Size(RowSize),
    Header(HeaderHeight),
    RowCount(usize),
    ExtraColumns(usize),
    Setting(Setting),
    Jump(Jump),
    Control(Control),
    ContextSize48,
    ContextDetail,
    Record(usize),
    Cell(usize, usize),
    GroupHeaders,
    RowHeader(usize),
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Target {
    Detail,
    Back,
    File(Area, FileRecord),
    FileSort,
    FileLoadMore,
    FileReset,
    Stock(Area, StockTarget),
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Report {
    SelectedFile,
    FileBatches,
    StockRange,
    StockTotal,
    StockValue(usize, usize),
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Key {
    Up,
    Down,
    ContextMenu,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum FileScroll {
    Start,
    NearEnd,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum WheelDirection {
    Up,
    Down,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Action {
    Enter(Target),
    Focus(Target),
    ClickFile(FileRecord),
    SecondaryClickStockRecord(usize),
    Key(Key),
    WheelFiles(WheelDirection),
    RestoreFileViewport,
    ScrollFiles(FileScroll),
    ScrollStockToRecord(usize),
}

pub(super) trait DataTablePanel {
    async fn act(&mut self, action: Action) -> Option<bool>;
    async fn is_visible(&mut self, target: Target) -> bool;
    async fn selected(&mut self, target: Target) -> Option<bool>;
    async fn text(&mut self, report: Report) -> Option<String>;
    async fn file_precedes(&mut self, first: FileRecord, second: FileRecord) -> bool;
    async fn surface_error(&mut self) -> Option<String>;
    async fn export_bytes(&mut self) -> Vec<u8>;
}
