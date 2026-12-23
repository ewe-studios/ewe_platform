#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Item {
    Components,
    TreeCard,
    Back,
    ComponentSearch,
    SelectRoot,
    Title,
    Instructions,
    TreeFrame,
    GpuiComponent,
    Crates,
    Ui,
    Src,
    TreeRs,
    ModRs,
    CargoToml,
    Story,
    TreeStoryRs,
    GalleryRs,
    ReadmeMd,
    Open,
    Rename,
    RenameShortcut,
    Copy,
    CopyArrow,
    CopyName,
    CopyPath,
    Divider,
    Delete,
    Index,
    Path,
    Result,
    Count,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum IconKind {
    Folder,
    FolderOpen,
    File,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Key {
    Enter,
    Space,
    Left,
    Right,
    Up,
    Down,
    Escape,
    ContextMenu,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Activate(Item),
    Focus(Item),
    Click(Item),
    RightClick(Item),
    DragAwayFromSrc,
    Key(Key),
    Type(Item, &'static str),
    SeedClipboard(&'static str),
}

pub(super) trait TreePanel {
    async fn act(&mut self, input: Input) -> bool;
    async fn visible(&mut self, item: Item) -> bool;
    async fn selected(&mut self, item: Item) -> Option<bool>;
    async fn expanded(&mut self, item: Item) -> Option<bool>;
    async fn focused(&mut self, item: Item) -> bool;
    async fn text(&mut self, item: Item) -> Option<String>;
    async fn hidden_text(&mut self, item: Item) -> Option<String>;
    async fn value(&mut self, item: Item) -> Option<String>;
    async fn icon(&mut self, item: Item) -> Option<IconKind>;
    async fn above(&mut self, upper: Item, lower: Item) -> bool;
    async fn indent_delta(&mut self, child: Item, parent: Item) -> Option<f32>;
    async fn clipboard_text(&mut self) -> Option<String>;
}
