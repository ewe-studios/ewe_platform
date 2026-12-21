//! Describe the controls and observations without desktop selectors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Section {
    Basic,
    Custom,
    Multiple,
    Vertical,
    Looping,
    Controlled,
}

pub(super) const SECTIONS: [Section; 6] = [
    Section::Basic,
    Section::Custom,
    Section::Multiple,
    Section::Vertical,
    Section::Looping,
    Section::Controlled,
];

#[derive(Clone, Copy, Debug)]
pub(super) enum Item {
    Catalog,
    Carousel,
    CardTitle,
    Title,
    Intro,
    Size,
    Option(&'static str),
    Heading(Section),
    Caption(Section),
    Frame(Section),
    Details,
    Track(Section),
    Slide(Section, u8),
    Numeral(Section, u8),
    Arrow(Section, bool),
    Page(Section, u8),
    ProjectTip,
    First,
    Last,
    Report,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
impl Rect {
    pub fn right(self) -> f32 {
        self.x + self.width
    }
    pub fn bottom(self) -> f32 {
        self.y + self.height
    }
    pub fn center_x(self) -> f32 {
        self.x + self.width / 2.
    }
    pub fn center_y(self) -> f32 {
        self.y + self.height / 2.
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Icon {
    Left,
    Right,
    Up,
    Down,
    Other,
}

pub(super) trait Gallery {
    fn bounds(&self, item: Item) -> Option<Rect>;
    fn text(&mut self, item: Item) -> String;
    fn reveal(&mut self, item: Item, area: Item);
    fn tap(&mut self, item: Item);
    fn focus(&mut self, item: Item) -> bool;
    fn focused(&mut self, item: Item) -> bool;
    fn key(&mut self, key: &str);
    fn enter(&mut self, item: Item) -> bool;
    fn hover(&mut self, item: Item);
    fn selected(&self, item: Item) -> Option<bool>;
    fn mark(&self, item: Item) -> Option<String>;
    fn icon(&self, section: Section, next: bool) -> Option<Icon>;
    fn accessible_buttons(&mut self) -> Vec<String>;
    fn start_drag(&mut self, section: Section, fraction: f32);
    fn release_drag(&mut self, section: Section, fraction: f32);
    fn drag_diagonally(&mut self, section: Section);
    fn wheel_pair(&mut self, section: Section);
    fn swipe(&mut self, section: Section, cancel: bool) -> Vec<f32>;
}
