#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Item {
    Components,
    TreeCard,
    Back,
    ComponentSearch,
    RootFilter,
    SelectItem,
    Folder,
    File,
    Notes,
    Disclosure,
    ToggleDocuments,
    Actions,
    MenuTitle,
    Open,
    Rename,
    Copy,
    CopyName,
    CopyPath,
    Delete,
    CloseMenu,
    Reset,
    Current,
    Index,
    Path,
    Result,
    Count,
    Instructions,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Key {
    Enter,
    Space,
    Left,
    Right,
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
    DragAwayFromFolder,
    Key(Key),
    Type(Item, &'static str),
}

pub(super) trait TreePanel {
    async fn act(&mut self, input: Input) -> bool;
    async fn visible(&mut self, item: Item) -> bool;
    async fn selected(&mut self, item: Item) -> Option<bool>;
    async fn expanded(&mut self, item: Item) -> Option<bool>;
    async fn focused(&mut self, item: Item) -> bool;
    async fn text(&mut self, item: Item) -> Option<String>;
    async fn value(&mut self, item: Item) -> Option<String>;
}
