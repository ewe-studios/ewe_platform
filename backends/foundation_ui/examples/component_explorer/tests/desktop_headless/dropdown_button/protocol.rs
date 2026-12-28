//! Record the visible state at each user action.
#[derive(Clone, Copy)]
pub(super) enum Group {
    Export,
    Save,
    Recent,
}

#[derive(Clone, Copy)]
pub(super) enum OptionName {
    Disabled,
    Loading,
    Selected,
    Compact,
    Shadow,
}

pub(super) trait SplitButtons {
    fn open_gallery_entry(&mut self);
    fn choose_primary(&mut self, group: Group);
    fn open_commands(&mut self, group: Group);
    fn choose_item(&mut self, group: Group, index: usize);
    fn open_options(&mut self);
    fn change(&mut self, option: OptionName);
    fn open_sizes(&mut self);
    fn choose_large(&mut self);
    fn dismiss(&mut self);
    fn hover_latest(&mut self);
    fn hover_recent_arrow(&mut self);
    fn enter_export(&mut self);
    fn enter_report(&mut self);
    fn hover_save(&mut self);
    fn rest_pointer(&mut self);
    fn tab_to_arrow(&mut self);
    fn search_buttons(&mut self);
    fn choose_matching_entry(&mut self);
    fn read(&mut self) -> Page;
}

#[derive(Clone, Debug, PartialEq, Default)]
pub(super) struct Face {
    pub text: String,
    pub right: f32,
    pub bottom: f32,
    pub center_x: f32,
    pub center_y: f32,
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    pub fill: Option<u32>,
    pub border: [f32; 4],
    pub padding: Option<f32>,
    pub enabled: Option<bool>,
    pub selected: Option<bool>,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub(super) struct Pair {
    pub midpoint: f32,
    pub width: f32,
    pub heading: Face,
    pub frame: Face,
    pub primary: Face,
    pub arrow: Face,
    pub caret: Face,
    pub icon: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub(super) struct Popup {
    pub frame: Face,
    pub items: Vec<Face>,
    pub shadows: Vec<[f32; 4]>,
}
#[derive(Debug, Default)]
pub(super) struct Page {
    pub title: String,
    pub description: String,
    pub status: String,
    pub search: String,
    pub highlighted: Option<bool>,
    pub alternative: Option<String>,
    pub ghost: Face,
    pub size: Face,
    pub options: Face,
    pub prefix: String,
    pub last: String,
    pub pairs: [Pair; 3],
    pub menus: [Option<Popup>; 3],
    pub settings: Vec<(Face, Option<String>)>,
    pub sizes: Vec<(Face, Option<String>)>,
    pub focus: Option<String>,
    pub tip: Option<String>,
    pub busy: [bool; 3],
}
