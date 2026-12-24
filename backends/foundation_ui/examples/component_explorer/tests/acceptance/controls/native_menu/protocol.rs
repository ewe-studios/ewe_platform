//! Define user actions and observable state for `NativeMenu` acceptance tests.

pub(super) trait NativeMenuDriver {
    fn open_native_menu(&mut self);
    fn search_sidebar(&mut self, query: &str);
    fn choose_native_menu_from_sidebar(&mut self);
    fn left_click(&mut self, id: &str);
    fn right_click(&mut self, id: &str);
    fn hover(&mut self, id: &str);
    fn try_click(&mut self, id: &str);
    fn request_keyboard_activation(&mut self, id: &str) -> bool;
    fn press_escape(&mut self);
    fn take_link_requests(&mut self) -> Vec<String>;
    fn read(&mut self) -> Page;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Bounds {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct MenuItemView {
    pub id: String,
    pub label: String,
    pub icon: String,
    pub arrow: String,
    pub checked: bool,
    pub enabled: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct MenuPopupView {
    pub bounds: Bounds,
    pub rows: Vec<MenuItemView>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Page {
    pub title: String,
    pub description: String,
    pub status: String,
    pub sidebar_search: String,
    pub sidebar_highlighted: Option<bool>,
    pub builder_heading: String,
    pub builder_description: String,
    pub builder_trigger_text: String,
    pub builder_trigger_bounds: Bounds,
    pub items_heading: String,
    pub items_description: String,
    pub items_trigger_text: String,
    pub items_trigger_bounds: Bounds,
    pub dropdown_heading: String,
    pub dropdown_description: String,
    pub dropdown_trigger_text: String,
    pub dropdown_trigger_bounds: Bounds,
    pub popups: Vec<MenuPopupView>,
    pub visible_texts: Vec<String>,
    pub last_right_click: Option<[f32; 2]>,
}
