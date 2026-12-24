//! Actions and readings shared by both Command delivery paths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Palette {
    Inline,
    Dialog,
    Quick,
    Scrollable,
    Variable,
    Stock,
}
#[derive(Debug)]
pub(super) struct Section {
    pub title: String,
    pub description: String,
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    pub content_width: f32,
    pub center_offset: f32,
}
#[derive(Debug)]
pub(super) struct Item {
    pub label: String,
    pub icon: Option<String>,
    pub hint: Option<String>,
    pub selected: bool,
    pub enabled: Option<bool>,
    pub checked: bool,
    pub detail: Option<String>,
    pub height: f32,
    pub edges: Option<[f32; 2]>,
    pub visible: bool,
}
#[derive(Debug)]
pub(super) struct Quote {
    pub fields: [String; 4],
    pub selected: bool,
    pub left_error: f32,
    pub right_error: f32,
    pub line_error: f32,
    pub line_gap: f32,
    pub column_gap: f32,
    pub color: Option<[u8; 3]>,
}
#[derive(Debug, Default)]
pub(super) struct Page {
    pub dark: bool,
    pub title: Option<String>,
    pub description: Option<String>,
    pub sections: Vec<Section>,
    pub last: Option<String>,
    pub report_count: usize,
    pub report_gap: Option<f32>,
    pub report_description: Option<String>,
}
#[derive(Debug, Default)]
pub(super) struct Reading {
    pub field: Option<Field>,
    pub page: Page,
    pub items: Vec<Item>,
    pub groups: Vec<String>,
    pub query: Option<String>,
    pub placeholder: Option<String>,
    pub search_focused: bool,
    pub title: Option<String>,
    pub count: Option<String>,
    pub hints: Option<String>,
    pub list_offset: Option<f32>,
    pub outer_offset: Option<f32>,
    pub list_edges: Option<[f32; 2]>,
    pub page_top: Option<f32>,
    pub focused_action: Option<String>,
    pub height: Option<f32>,
    pub result_height: Option<f32>,
    pub trigger_focused: bool,
    pub busy: bool,
    pub quotes: Vec<Quote>,
    pub empty: Option<String>,
    pub empty_icon: Option<String>,
    pub empty_gap: Option<f32>,
}
pub(super) trait Commands {
    fn switch_theme(&mut self);
    fn find_command(&mut self);
    fn open_command(&mut self);
    fn focus_stocks(&mut self);
    fn visit(&mut self, palette: Palette);
    fn search(&mut self, text: &str);
    fn confirm(&mut self);
    fn dismiss(&mut self);
    fn next(&mut self);
    fn shortcut(&mut self, action: Shortcut);
    fn backspace(&mut self);
    fn focus_next_control(&mut self);
    fn finish_delay(&mut self);
    fn clear_query(&mut self);
    fn wait_for_quotes(&mut self);
    fn wait_before_quotes(&mut self);
    fn read(&mut self) -> Reading;
}
#[derive(Clone, Copy)]
pub(super) enum Shortcut {
    Profile,
    Billing,
    Settings,
    Home,
    Inbox,
    Documents,
    Folders,
    NewFile,
    Copy,
}

#[derive(Debug)]
pub(super) struct Field {
    pub height: f32,
    pub icon_size: [f32; 2],
    pub center_error: f32,
    pub text_center_error: Option<f32>,
    pub borders: Vec<[f32; 4]>,
    pub shadows: Vec<f32>,
    pub marks: Vec<Mark>,
}

#[derive(Debug)]
pub(super) struct Mark {
    pub ink: u32,
    pub width: f32,
    pub height: f32,
    pub inset: f32,
    pub center_error: f32,
    pub text_gap: f32,
}
