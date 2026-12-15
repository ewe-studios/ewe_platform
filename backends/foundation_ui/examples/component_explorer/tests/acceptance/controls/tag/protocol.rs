//! Read tag labels and measure how they change.

pub(super) struct TagExamples {
    pub(super) separate_rows: bool,
    pub(super) filled: String,
    pub(super) outline: String,
}

pub(super) struct LabelLists {
    pub(super) first: Vec<String>,
    pub(super) second: Vec<String>,
}

pub(super) trait TagReader {
    async fn catalog_section(&mut self) -> String;
    async fn open_tags(&mut self) -> TagExamples;
    async fn open_styles(&mut self) -> LabelLists;
    async fn open_shapes(&mut self) -> LabelLists;
    async fn open_colors(&mut self) -> Vec<String>;
    async fn open_and_measure(&mut self) -> TagWidths;
    async fn resize(&mut self, size: TagSize, previous_size: &str) -> TagWidths;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TagSize {
    ExtraSmall,
    Small,
    Medium,
    Large,
}

#[derive(Debug)]
pub(super) struct TagWidths {
    pub(super) size: String,
    pub(super) filled: f64,
    pub(super) outline: f64,
    pub(super) labels: [String; 2],
}
