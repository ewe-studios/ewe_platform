//! Describe the summary and its visible controls independently of desktop selectors.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Size {
    XSmall,
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy)]
pub(super) enum Setting {
    Vertical,
    Bordered,
}

#[derive(Debug)]
pub(super) struct Reading {
    pub visible: bool,
    pub text: Option<String>,
}

#[derive(Debug)]
pub(super) struct Label {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    pub left_inset: f32,
    pub width_difference: f32,
    pub borders: Vec<Border>,
}

#[derive(Debug)]
pub(super) struct Field {
    pub name: Reading,
    pub value: Reading,
    pub icon: bool,
    pub top: f32,
    pub clip: f32,
    pub name_inset: f32,
    pub name_top_inset: f32,
    pub value_inset: f32,
    pub alignment: f32,
    pub vertical_gap: f32,
    pub horizontal_gap: f32,
    pub overlap: f32,
    pub label: Option<Label>,
}

#[derive(Debug)]
pub(super) struct Column {
    pub title: Option<String>,
    pub left_gap: f32,
    pub width: f32,
    pub shared_height: f32,
}

#[derive(Debug)]
pub(super) struct Row {
    pub columns: Vec<Column>,
    pub gap: f32,
    pub rules_above: Vec<RowRule>,
}

#[derive(Debug)]
pub(super) struct RowRule {
    pub thickness: f32,
    pub left_inset: f32,
    pub width_difference: f32,
    pub distance: f32,
}

#[derive(Debug)]
pub(super) struct Border {
    pub thickness: f32,
    pub side: Side,
    pub start_difference: f32,
    pub length_difference: f32,
    pub distance: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    Left,
    Right,
    Bottom,
    Top,
}

#[derive(Debug)]
pub(super) struct Paragraph {
    pub gap: f32,
    pub right_margin: f32,
    pub lower_margin: f32,
}

#[derive(Debug)]
pub(super) struct Layout {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    pub center_offset: f32,
    pub lower_margin: f32,
    pub title_gap: f32,
    pub intro_gap: f32,
    pub button_offset: f32,
    pub button_gap: f32,
    pub toolbar_gap: f32,
    pub size_left: f32,
    pub size_top: f32,
    pub size_height: f32,
    pub options_left: f32,
    pub options_right: f32,
    pub options_bottom: f32,
    pub separator_top: f32,
    pub separator_height: f32,
    pub separator_fill: Option<[f32; 4]>,
    pub rows: Vec<Row>,
    pub fields: Vec<Field>,
    pub paragraphs: Vec<Paragraph>,
    pub lines: Vec<Option<[f32; 4]>>,
    pub backgrounds: Vec<[f32; 4]>,
}

pub(super) struct Summary {
    pub layout: Layout,
    pub title: Reading,
    pub description: Reading,
    pub size: Reading,
    pub options: Reading,
    pub separator: Reading,
    pub emphasis: Option<Vec<String>>,
    pub paragraphs: [Reading; 4],
    pub obsolete: Vec<String>,
    pub border: Option<[f32; 4]>,
    pub links: Vec<String>,
    pub repository_underlines: Vec<[f32; 4]>,
}
pub(super) struct Choice {
    pub gap: Option<f32>,
    pub label: Reading,
    pub checked: Option<bool>,
}
pub(super) struct SizeChange {
    pub before: [Choice; 4],
    pub after: [Choice; 4],
    pub menu_visible: bool,
}
pub(super) struct Navigation {
    pub results: Vec<String>,
    pub selected: Option<String>,
    pub retained_query: Option<String>,
    pub title: Option<String>,
    pub status: Option<String>,
    pub body_visible: bool,
}
pub(super) enum FileAction {
    Stack,
    Border,
    Reset,
}
#[derive(Debug)]
pub(super) struct ScrollEvidence {
    pub sample_shift: f32,
    pub status_shift: f32,
    pub below_viewport: f32,
    pub lower_margin: f32,
    pub status_height: f32,
    pub text: Option<String>,
}
pub(super) trait Panel {
    fn scroll_detail(&mut self, width: f32, height: f32) -> Result<ScrollEvidence, String>;

    fn change_file(&mut self, action: FileAction) -> Result<(), String>;
    fn file_positions(&mut self) -> [Option<f32>; 3];
    fn find_components(&mut self, query: &str) -> Result<(), String>;
    fn open_card(&mut self) -> Result<(), String>;
    fn search_sidebar(&mut self, query: &str) -> Result<(), String>;
    fn choose_summary(&mut self) -> Result<Navigation, String>;
    fn toggle(&mut self, setting: Setting) -> Result<bool, String>;
    fn options(&mut self) -> Result<[Choice; 2], String>;
    fn change_size(&mut self, size: Size) -> Result<SizeChange, String>;
    fn read_summary(&mut self) -> Result<Summary, String>;
    fn activate_repository(&mut self) -> Result<Vec<String>, String>;
}
