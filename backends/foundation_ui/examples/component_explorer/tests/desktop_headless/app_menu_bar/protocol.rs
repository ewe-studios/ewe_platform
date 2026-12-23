//! Protocol for `AppMenuBar` acceptance scenarios.

#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent active and idle heading style checks"
)]
pub(super) struct ActiveHeadingStyle {
    pub(super) active_has_fill: bool,
    pub(super) idle_has_fill: bool,
    pub(super) active_expanded: bool,
    pub(super) idle_expanded: bool,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent window and system menu checkmarks"
)]
pub(super) struct MenuSyncState {
    pub(super) window_light_checked: bool,
    pub(super) window_dark_checked: bool,
    pub(super) window_en_checked: bool,
    pub(super) window_zh_checked: bool,
    pub(super) window_fr_checked: bool,
    pub(super) system_light_checked: bool,
    pub(super) system_dark_checked: bool,
    pub(super) system_en_checked: bool,
    pub(super) system_zh_checked: bool,
    pub(super) system_fr_checked: bool,
    pub(super) dark_mode: bool,
}

pub(super) struct MenuStructure {
    pub(super) headings: Vec<String>,
    pub(super) documentation_enabled_in_window: bool,
    pub(super) documentation_disabled_in_system: bool,
    pub(super) open_action_matches_open_website: bool,
}

pub(super) trait Driver {
    fn focus_components_tab(&mut self);
    fn focused_name(&mut self) -> Option<String>;
    fn switch_to_stories(&mut self);
    fn current_section_title(&mut self) -> Option<String>;
    fn click_heading(&mut self, heading: &str);
    fn press_key(&mut self, key: &str);
    fn open_submenu(&mut self, submenu: &str);
    fn click_item(&mut self, item: &str);
    fn is_menu_popup_visible(&self, group: &str) -> bool;
    fn action_count(&self) -> usize;
    fn take_link_requests(&self) -> Vec<String>;
    fn inspect_menu_sync(&mut self) -> MenuSyncState;
    fn inspect_structure(&mut self) -> MenuStructure;
    fn dispatch_disabled_documentation(&mut self);
    fn set_viewport_and_theme(&mut self, width: f32, dark: bool);
    fn inspect_edit_vs_application_style(&mut self) -> ActiveHeadingStyle;
}
