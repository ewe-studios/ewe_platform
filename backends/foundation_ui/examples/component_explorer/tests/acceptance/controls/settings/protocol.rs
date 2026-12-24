//! Define user actions and observable state for `Settings` acceptance tests.

pub(super) trait SettingsDriver {
    fn open_settings(&mut self);
    fn click(&mut self, id: &str);
    fn try_click(&mut self, id: &str);
    fn type_into(&mut self, id: &str, text: &str);
    fn replace_text(&mut self, id: &str, text: &str);
    fn try_type_into(&mut self, id: &str, text: &str);
    fn clear_search(&mut self);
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
pub(super) struct ControlFace {
    pub present: bool,
    pub text: String,
    pub value: Option<String>,
    pub enabled: Option<bool>,
    pub checked: Option<bool>,
    pub selected: Option<bool>,
    pub bounds: Bounds,
    pub fill: Option<u32>,
    pub border: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Page {
    pub title: String,
    pub description: String,
    pub status: String,
    pub showing_status: String,
    pub active_heading: String,
    pub search_value: String,
    pub focused: Option<String>,
    pub app_font_family: Option<String>,

    pub toolbar_open_font: ControlFace,
    pub toolbar_reveal_line_height: ControlFace,
    pub toolbar_reveal_auto_update: ControlFace,
    pub toolbar_search_update: ControlFace,

    pub nav_items: Vec<(String, String)>,
    pub reset_all: ControlFace,
    pub general_help: ControlFace,

    pub group_appearance: ControlFace,
    pub group_appearance_box: ControlFace,
    pub group_font: ControlFace,
    pub group_font_box: ControlFace,
    pub font_footer: String,
    pub group_other: ControlFace,
    pub group_other_box: ControlFace,
    pub group_updates: ControlFace,
    pub group_links: ControlFace,

    pub dark_mode: ControlFace,
    pub auto_switch_theme: ControlFace,
    pub resettable: ControlFace,
    pub group_variant: ControlFace,
    pub group_variant_label: String,
    pub group_variant_options: Vec<String>,
    pub group_size: ControlFace,
    pub group_size_label: String,
    pub group_size_options: Vec<String>,

    pub font_family: ControlFace,
    pub font_family_label: String,
    pub font_size: ControlFace,
    pub font_size_increase: ControlFace,
    pub line_height: ControlFace,
    pub line_height_decrease: ControlFace,
    pub row_line_height: ControlFace,

    pub disable_settings: ControlFace,
    pub foo: ControlFace,
    pub other_repository: ControlFace,
    pub density_comfortable: ControlFace,
    pub density_compact: ControlFace,
    pub density_reset: ControlFace,
    pub cli_path: ControlFace,
    pub cli_path_label: ControlFace,
    pub cli_path_description: ControlFace,

    pub enable_notifications: ControlFace,
    pub updates_auto_update: ControlFace,
    pub row_updates_auto_update: ControlFace,

    pub about_logo: ControlFace,
    pub about_name: String,
    pub about_subtitle: String,
    pub about_repository: ControlFace,
    pub about_rust_docs: ControlFace,
    pub about_website: ControlFace,
    pub link_row_labels: Vec<String>,
}
