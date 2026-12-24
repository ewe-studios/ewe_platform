//! Describe the examples in terms of the two paths a reader sees.

#[derive(Clone, Copy, Debug)]
pub(crate) enum Level {
    DefaultHome,
    DefaultDocuments,
    DefaultProjects,
    Home,
    Documents,
    Projects,
    Current,
}

pub(crate) struct Section {
    pub heading: String,
    pub chevrons: Vec<String>,
    pub margins: (f32, f32),
    pub spaced: bool,
    pub plain_labels: bool,
    pub last_emphasized: bool,
}

pub(crate) trait Breadcrumb {
    async fn description(&mut self) -> String;
    async fn paths(&mut self) -> [Vec<String>; 2];
    async fn sections_align(&mut self) -> bool;
    async fn titles(&mut self) -> [(String, String); 2];
    async fn trails(&mut self) -> [Section; 2];
    async fn click(&mut self, level: Level);
    async fn selection(&mut self) -> Option<String>;
    async fn has_reset(&mut self) -> bool;
    async fn links(&mut self) -> Vec<String>;
    async fn right_to_left(&mut self);
    async fn switch_theme(&mut self);
}
