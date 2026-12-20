//! Read the gallery in visual order after each action.

#[derive(Debug, PartialEq)]
pub(super) struct Item {
    pub(super) label: String,
    pub(super) edge: Option<[u8; 3]>,
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) width: f64,
    pub(super) height: f64,
}

pub(super) struct Gallery {
    pub(super) title: Option<Item>,
    pub(super) description: Item,
    pub(super) size: Item,
    pub(super) headings: Vec<Item>,
    pub(super) groups: [Vec<Item>; 5],
    pub(super) icons: Vec<String>,
    pub(super) actions: Vec<String>,
}

pub(super) trait TagReader {
    async fn open_tags(&mut self) -> Gallery;
    async fn size_menu(&mut self) -> Vec<String>;
    async fn choose(&mut self, size: &str, previous: &str) -> Gallery;
}
