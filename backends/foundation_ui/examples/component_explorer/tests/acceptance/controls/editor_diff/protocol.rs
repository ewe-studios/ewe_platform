use std::cmp::Ordering;

pub(super) enum ScrollDirection {
    Down,
    Up,
}

pub(super) struct Comparison {
    pub original_heading: Option<String>,
    pub modified_heading: Option<String>,
    pub original_source: Option<String>,
    pub modified_source: Option<String>,
    pub gutter_status: Option<String>,
    pub line_number: Option<String>,
    pub rows_aligned: bool,
    pub columns_labeled_and_separate: bool,
}

pub(super) struct ScrollPosition {
    pub original_from_start: Ordering,
    pub modified_from_start: Ordering,
    pub aligned: bool,
    pub original_heading_fixed: bool,
    pub modified_heading_fixed: bool,
}

pub(super) trait EditorDiffPanel {
    async fn comparison(&mut self) -> Comparison;
    async fn toggle_line_numbers(&mut self) -> bool;
    async fn scroll(&mut self, direction: ScrollDirection) -> ScrollPosition;
}
