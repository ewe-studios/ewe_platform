//! Define the user actions and observable state for Toolbar and `ToolbarGroup` acceptance tests.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ToolbarSize {
    XSmall,
    Small,
    Medium,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Arrow {
    Right,
    Left,
}

pub(super) trait ToolbarDriver {
    fn open_toolbar(&mut self);
    fn search_sidebar(&mut self, query: &str);
    fn choose_toolbar_from_sidebar(&mut self);
    fn click(&mut self, id: &str);
    fn try_click(&mut self, id: &str);
    fn focus(&mut self, id: &str);
    fn press_arrow(&mut self, arrow: Arrow);
    fn type_into(&mut self, id: &str, text: &str);
    fn try_type_into(&mut self, id: &str, text: &str);
    fn press_enter(&mut self);
    fn open_size_menu(&mut self);
    fn choose_size(&mut self, size: ToolbarSize);
    fn toggle_disabled(&mut self);
    fn toggle_dark_theme(&mut self);
    fn resize(&mut self, width: f32, height: f32);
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

impl Bounds {
    pub(super) fn contains(&self, other: &Self) -> bool {
        other.left >= self.left - 0.5
            && other.right <= self.right + 0.5
            && other.top >= self.top - 0.5
            && other.bottom <= self.bottom + 0.5
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct ControlFace {
    pub present: bool,
    pub text: String,
    pub value: Option<String>,
    pub placeholder: Option<String>,
    pub enabled: Option<bool>,
    pub checked: Option<bool>,
    pub selected: Option<bool>,
    pub menu_mark: Option<String>,
    pub bounds: Bounds,
    pub fill: Option<u32>,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "The snapshot captures independent boolean UI flags across both toolbar rows"
)]
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Page {
    pub title: String,
    pub description: String,
    pub status: String,
    pub sidebar_search: String,
    pub sidebar_highlighted: Option<bool>,
    pub dark: bool,

    pub default_heading: String,
    pub default_description: String,
    pub mixed_heading: String,
    pub mixed_description: String,

    pub size_trigger: ControlFace,
    pub size_menu_open: bool,
    pub size_menu_items: Vec<(String, ControlFace)>,
    pub size_menu_has_divider: bool,

    pub default_bar: ControlFace,
    pub mixed_bar: ControlFace,
    pub dividers: Vec<ControlFace>,
    pub mixed_dividers: usize,

    pub group_document: ControlFace,
    pub group_history: ControlFace,
    pub group_formatting: ControlFace,

    pub new_cmd: ControlFace,
    pub save_cmd: ControlFace,
    pub undo_cmd: ControlFace,
    pub redo_cmd: ControlFace,
    pub bold: ControlFace,
    pub italic: ControlFace,
    pub underline: ControlFace,

    pub new_icon: Option<String>,
    pub save_icon: Option<String>,
    pub undo_icon: Option<String>,
    pub redo_icon: Option<String>,
    pub search_icon: Option<String>,
    pub refresh_icon: Option<String>,
    pub configure_icon: Option<String>,

    pub font_picker: ControlFace,
    pub font_trigger: ControlFace,
    pub font_label: String,
    pub font_menu_open: bool,
    pub font_options: Vec<(String, String)>,

    pub search_input: ControlFace,
    pub market_picker: ControlFace,
    pub market_trigger: ControlFace,
    pub market_label: String,
    pub market_menu_open: bool,
    pub market_options: Vec<(String, String)>,

    pub order_picker: ControlFace,
    pub order_trigger: ControlFace,
    pub order_label: String,
    pub order_menu_open: bool,
    pub order_options: Vec<(String, String)>,

    pub refresh_cmd: ControlFace,
    pub configure_cmd: ControlFace,

    pub focused: Option<String>,
    pub default_visible_texts: Vec<String>,
}
