//! Name user actions and captured menu data.
#[derive(Clone, Copy)]
pub(super) enum Action {
    Checked,
    ChooseTitle,
    ClearShortcut,
    Copy,
    Custom,
    Cut,
    Deeper,
    Deepest,
    Destructive,
    Disabled,
    Duplicate,
    Edit,
    Filter,
    First,
    Handle,
    InspectLinks,
    Last,
    Leaf,
    Links,
    Long,
    More,
    Open,
    Paste,
    Permanent,
    Read,
    Rename,
    SearchAll,
    Second,
    Settings,
    Short,
    Third,
    Toggle,
}
#[derive(Debug, Default)]
pub(super) struct Page {
    pub title: String,
    pub description: String,
    pub sections: Vec<(String, String, [f32; 4])>,
    pub motion: Vec<Scroll>,
    pub edit_focused: bool,
    pub triggers: Vec<(String, [f32; 4])>,
    pub regions: Vec<(String, [f32; 4])>,
    pub hint: String,
    pub report: Option<String>,
    pub selected: String,
    pub query: String,
    pub status: String,
    pub panels: Vec<Panel>,
    pub links: Vec<String>,
    pub destinations: Vec<String>,
}
#[derive(Debug)]
pub(super) struct Panel {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    pub rows: Vec<Item>,
}
#[derive(Debug)]
pub(super) struct Item {
    pub right: f32,
    pub middle: f32,
    pub name: String,
    pub detail: String,
    pub icon: String,
    pub size: f32,
    pub color: Option<String>,
    pub enabled: bool,
    pub visible: bool,
    pub external: String,
    pub arrow: String,
    pub mark: Option<Side>,
    pub detail_below: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Left,
    Right,
}
pub(super) trait Driver {
    fn perform(&mut self, action: Action);
    fn read(&mut self) -> Page;
}
#[derive(Clone, Debug)]
pub(super) struct Scroll {
    pub actions: usize,
    pub view: [f32; 2],
    pub row: [f32; 2],
    pub offset: Option<f32>,
}
