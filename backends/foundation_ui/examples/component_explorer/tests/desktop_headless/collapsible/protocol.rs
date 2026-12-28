//! The gallery vocabulary describes the displayed examples independently of the desktop.
#[derive(Debug, Clone, Copy)]
pub(super) enum Choice {
    Order,
    Question,
    QuestionArrow,
    Usage,
    Billing,
    Settings,
    Push,
    Email,
    Sms,
    Keys,
    Add,
    Production,
    Development,
    Staging,
    Components,
    Ui,
    Profile,
    Theme,
}
#[derive(Debug)]
pub(super) struct Item {
    pub text: Option<String>,
    pub symbol: Option<String>,
    pub expanded: Option<bool>,
    pub checked: Option<bool>,
    pub width: f32,
    pub height: f32,
    pub inset: f32,
    pub offset: f32,
}
#[derive(Debug)]
pub(super) struct Section {
    pub heading: Item,
    pub description: Item,
    pub frame: Item,
    pub example: Item,
    pub left_space: f32,
    pub top_space: f32,
    pub bottom_space: f32,
}
#[derive(Debug)]
pub(super) struct Disclosure {
    pub trigger: Item,
    pub arrow: Item,
}
#[derive(Debug)]
pub(super) struct Order {
    pub title: Item,
    pub status: Item,
    pub shipped: Item,
    pub summary: Item,
    pub disclosure: Disclosure,
    pub details: [Item; 4],
}
#[derive(Debug)]
pub(super) struct Usage {
    pub cycle: Item,
    pub billing: Item,
    pub spent: Item,
    pub amount: Item,
    pub card: Item,
    pub track: Item,
    pub percent: f32,
    pub disclosure: Disclosure,
    pub charges: [[Item; 2]; 4],
}
#[derive(Debug)]
pub(super) struct Key {
    pub tile: Item,
    pub star: Item,
    pub name: Item,
    pub mask: Item,
    pub more: Item,
    pub dots: Item,
    pub gap_before_name: f32,
    pub gap_before_mask: f32,
}
#[derive(Debug)]
pub(super) struct TreeRow {
    pub disclosure: Disclosure,
    pub symbol: Item,
    pub label: Item,
    pub indent: f32,
    pub symbol_indent: f32,
    pub label_indent: f32,
    pub symbol_inset: f32,
    pub label_gap: f32,
    pub trailing_gap: f32,
    pub row_gap: f32,
}
#[derive(Debug)]
pub(super) struct Page {
    pub dark: bool,
    pub title: Item,
    pub description: Item,
    pub sections: Vec<Section>,
    pub reset: Item,
    pub order: Order,
    pub hints: Vec<String>,
    pub menus: usize,
    pub question: Item,
    pub faq: Disclosure,
    pub answer: Item,
    pub usage: Usage,
    pub settings: Disclosure,
    pub settings_title: Item,
    pub settings_group: Item,
    pub options: [Item; 3],
    pub keys: Disclosure,
    pub keys_group: Item,
    pub keys_title: Item,
    pub add: Item,
    pub plus: Item,
    pub credentials: [Key; 3],
    pub rows: Vec<TreeRow>,
    pub profile: Disclosure,
    pub avatar: Item,
    pub handle: Item,
    pub fields: [[Item; 3]; 3],
}
#[derive(Debug)]
pub(super) struct Accent {
    pub channels: [f32; 4],
    pub radii: [f32; 4],
}
pub(super) struct Hover {
    pub rows: Vec<TreeRow>,
    pub fills: Vec<Option<Accent>>,
}
pub(super) trait Gallery {
    fn find_collapsible(&mut self) -> Result<(), String>;
    fn show_collapsible(&mut self) -> Result<(), String>;
    fn choose(&mut self, choice: Choice) -> Result<(), String>;
    fn try_activation(&mut self, choice: Choice) -> bool;
    fn read_gallery(&mut self) -> Result<Page, String>;
    fn sweep_tree(&mut self) -> Result<Vec<Hover>, String>;
}
