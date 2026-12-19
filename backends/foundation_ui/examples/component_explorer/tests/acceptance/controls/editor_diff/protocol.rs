pub(super) struct Row {
    pub text: String,
    pub number: String,
    pub mark: Option<String>,
}

pub(super) struct Options {
    pub heading: String,
    pub labels: [String; 3],
    pub selected: [Option<bool>; 3],
}

#[derive(Clone, Copy)]
pub(super) enum Edit {
    Type,
    Delete,
    Cut,
    Paste,
}

pub(super) enum ScrollDirection {
    Down,
    Up,
}

pub(super) enum GutterLayout {
    FacingCenter,
    BothLeft,
}

#[derive(Clone, Copy)]
pub(super) enum Pane {
    Original,
    Modified,
}

pub(super) struct Comparison {
    pub original_heading: Option<String>,
    pub modified_heading: Option<String>,
    pub original_source: Option<String>,
    pub modified_source: Option<String>,
    pub original_change: Option<String>,
    pub modified_change: Option<String>,
    pub original_number: Option<String>,
    pub modified_number: Option<String>,
    pub original_gutter_left: bool,
    pub modified_gutter_left: bool,
    pub rows_aligned: bool,
    pub columns_labeled_and_separate: bool,
}

pub(super) struct ScrollPosition {
    pub original_from_start: f32,
    pub modified_from_start: f32,
    pub aligned: bool,
    pub original_heading_fixed: bool,
    pub modified_heading_fixed: bool,
}

pub(super) trait EditorDiffPanel {
    async fn marker(&mut self, pane: Pane, line: usize) -> Option<String>;
    async fn row_paint(&mut self, line: usize) -> [[u8; 3]; 2];
    async fn schedule_edges(&mut self) -> [String; 2];
    async fn copy_long_line(&mut self) -> (String, String);
    async fn comparison(&mut self) -> Comparison;
    async fn change_gutters(&mut self, layout: GutterLayout) -> bool;
    async fn put_icons_before_numbers(&mut self) -> bool;
    async fn icons_before_numbers(&mut self) -> (bool, bool);
    async fn attempt_edit(&mut self, pane: Pane, edit: Edit);
    async fn rows(&mut self, pane: Pane) -> Vec<Row>;
    async fn headings(&mut self) -> [String; 3];
    async fn options(&mut self) -> Options;
    async fn drag_scrollbar(&mut self, pane: Pane) -> ScrollPosition;
    async fn scroll_to_end(&mut self) -> (f32, f32);
    async fn copy_progress(&mut self, pane: Pane) -> String;
    async fn scroll(&mut self, direction: ScrollDirection, pane: Pane) -> ScrollPosition;
}
