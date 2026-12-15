#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Setting {
    Updates,
    Security,
    Transcribe,
    Success,
    Destructive,
    Download,
    LockedPreference,
    Airplane,
    Disabled,
    WeeklySummary,
    LockedUpdates,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Size {
    ExtraSmall,
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Control {
    Setting(Setting),
    Size(Size),
    Preview,
    Detail,
    Back,
    Reset,
}

#[derive(Debug)]
pub(super) struct AccessibleSwitch {
    pub label: String,
    pub checked: Option<bool>,
}

pub(super) trait SwitchPanel {
    async fn open_gallery(&mut self);
    async fn find_switch_preview(&mut self);
    async fn click(&mut self, control: Control);
    async fn enter(&mut self, control: Control) -> bool;
    async fn focus(&mut self, control: Control) -> bool;
    async fn press_space(&mut self);
    async fn checked(&mut self, control: Control) -> Option<bool>;
    async fn disabled(&mut self, setting: Setting) -> Option<bool>;
    async fn accessible_switches(&mut self) -> Vec<AccessibleSwitch>;
    async fn has_focus(&mut self, control: Control) -> bool;
    async fn selected(&mut self, size: Size) -> Option<bool>;
    async fn change_count(&mut self) -> Option<String>;
    async fn update_status(&mut self) -> Option<String>;
}

pub(super) struct SettingReading {
    pub checked: Option<bool>,
    pub disabled: Option<bool>,
    pub accessible: Vec<AccessibleSwitch>,
    pub focused: bool,
    pub count: Option<String>,
}

pub(super) struct SizeReading {
    pub selected: Option<bool>,
    pub destructive: Option<bool>,
    pub count: Option<String>,
}

pub(super) struct DetailReading {
    pub updates: Option<bool>,
    pub success: Option<bool>,
    pub medium_selected: Option<bool>,
    pub large_selected: Option<bool>,
    pub status: Option<String>,
    pub count: Option<String>,
}

pub(super) struct PreviewReading {
    pub checked: Option<bool>,
    pub card_focused: bool,
}
