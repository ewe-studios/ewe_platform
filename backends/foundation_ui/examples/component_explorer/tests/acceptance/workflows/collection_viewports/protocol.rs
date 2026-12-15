#[derive(Clone, Copy, Debug)]
pub(crate) enum Control {
    DataTable,
    SelectNotes,
    SortTitles,
    Back,
    VirtualList,
    RestoreRowFifty,
    Top,
    Scrollbar,
    WideRows,
    MoveScrollbars,
    Empty,
    ClearSearch,
    List,
    GoToItemFifty,
    Tree,
    ToggleDocuments,
    SelectProjectBrief,
    CloseFileMenu,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Search {
    Projects,
    ListItems,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum FileScroll {
    TowardEnd,
    BeyondEnd,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Input {
    Activate(Control),
    ScrollFiles(FileScroll),
    SubmitSearch(Search, &'static str),
    FocusProjectBrief,
    OpenFileMenuShortcut,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Row {
    VirtualFirst,
    VirtualFiftieth,
    ListFiftieth,
    ProjectBrief,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Report {
    FileBatches,
    VirtualSelection,
    ProjectSearch,
    ListSelection,
    FileMenuTitle,
}

#[derive(Debug)]
pub(crate) struct InputRejected;

pub(crate) trait CollectionPanel {
    async fn act(&mut self, input: Input) -> Result<(), InputRejected>;
    async fn row_is_shown(&mut self, row: Row) -> bool;
    async fn notes_selection(&mut self) -> Option<bool>;
    async fn report(&mut self, report: Report) -> Option<String>;
    async fn project_query(&mut self) -> Option<String>;
}
