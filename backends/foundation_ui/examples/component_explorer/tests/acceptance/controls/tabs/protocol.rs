#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Row {
    Standard,
    Underline,
    Pill,
    Outline,
    Segmented,
    Folder,
    Dynamic,
    Fill,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tab {
    Account,
    Profile,
    Documents,
    Mail,
    Appearance,
    Settings,
    About,
    License,
    Bot,
    Calendar,
    Map,
    Number(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Command {
    Add,
    Remove,
    Close(u8),
    CloseInvoked,
    CloseRight,
    CloseOthers,
    MoveLeft,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Icon {
    Previous,
    Next,
    Inbox,
    Ellipsis,
    FolderAdd,
    FolderCloseMail,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Size {
    ExtraSmall,
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Target {
    Panel,
    Title(Row),
    Tab(Row, Tab),
    More(Row),
    MenuItem(Row, Tab),
    Dynamic(Command),
    Icon(Icon),
    SizeMenu,
    MaxWidthMenu,
    OptionsMenu,
    ShowMore,
    Size(Size),
    Width(u16),
    UnlimitedWidth,
    Reset,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Key {
    Right,
    Enter,
    Space,
    AltLeft,
    AltRight,
    ContextMenu,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Action {
    Click(Target),
    Focus(Target),
    Activate(Target),
    Invoke(Target),
    Press(Key),
    OpenContext(Target),
    Reveal(Target),
    Drag {
        from: Target,
        to: Target,
        right_edge: bool,
    },
    NarrowWindow,
    WidenWindow,
}

#[derive(Debug)]
pub(super) struct TabReading {
    pub label: Option<String>,
    pub selected: Option<bool>,
    pub visible: bool,
    pub focused: bool,
    pub in_dynamic_strip: bool,
}

pub(super) enum TabOrder {
    Strict(Vec<u8>),
    TiedCenters,
}

pub(super) trait TabsPanel {
    async fn act(&mut self, action: Action) -> bool;
    async fn read(&mut self, target: Target) -> TabReading;
    async fn dynamic_order(&mut self, tabs: &[u8]) -> TabOrder;
    async fn use_right_to_left(&mut self);
}
