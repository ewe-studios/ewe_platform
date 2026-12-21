#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Checkbox {
    Updates,
    Remember,
    Unlabelled,
    Automatic,
    Notify,
    Terms,
    All,
    Notes,
    Project,
    Readme,
    Cargo,
    Main,
    DisabledOn,
    DisabledOff,
    Locked,
    PreviewNotes,
    PreviewPhotos,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Size {
    ExtraSmall,
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Target {
    Checkbox(Checkbox),
    Size(Size),
    Components,
    Detail,
    Back,
    Reset,
    TermsLink,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CheckState {
    Checked,
    Clear,
    Mixed,
}

#[derive(Clone, Copy)]
pub(super) enum Input {
    Pointer,
    Space,
    Enter,
}

pub(super) struct AccessibleCheckbox {
    pub name: String,
    pub state: Option<CheckState>,
}

pub(super) struct CheckboxReading {
    pub checked: Option<bool>,
    pub disabled: Option<bool>,
    pub accessible: Vec<AccessibleCheckbox>,
    pub count: Option<String>,
}

pub(super) struct ProjectReading {
    pub parent: CheckboxReading,
    pub files: [Option<bool>; 3],
}

pub(super) struct SizeReading {
    pub selected: Option<bool>,
    pub checked: Option<bool>,
    pub count: Option<String>,
}

pub(super) struct WindowDimensions {
    pub width: u16,
    pub height: u16,
}

pub(super) struct OptionPlacement {
    pub visible: bool,
    pub reachable: bool,
}

pub(super) struct OptionClickReading {
    pub placement: Option<OptionPlacement>,
    pub checked: Option<bool>,
    pub count: Option<String>,
}

pub(super) struct LinkReading {
    pub destinations: Vec<String>,
    pub terms: Option<bool>,
    pub count: Option<String>,
}

pub(super) trait CheckboxPanel {
    async fn filter_catalog(&mut self, search: &str);
    async fn title(&mut self) -> Option<String>;
    async fn click(&mut self, target: Target);
    async fn resize_window(&mut self, dimensions: WindowDimensions);
    async fn click_option_in_window(&mut self, checkbox: Checkbox) -> Option<OptionPlacement>;
    async fn enter(&mut self, target: Target) -> bool;
    async fn focus(&mut self, target: Target) -> bool;
    async fn press_space(&mut self);
    async fn checked(&mut self, checkbox: Checkbox) -> Option<bool>;
    async fn label(&mut self, checkbox: Checkbox) -> Option<String>;
    async fn disabled(&mut self, checkbox: Checkbox) -> Option<bool>;
    async fn accessible_checkboxes(&mut self) -> Vec<AccessibleCheckbox>;
    async fn accessible_links(&mut self) -> Vec<String>;
    async fn count(&mut self) -> Option<String>;
    async fn selected(&mut self, size: Size) -> Option<bool>;
    async fn automatic_help(&mut self) -> Option<String>;
    async fn terms_copy(&mut self) -> [Option<String>; 3];
    async fn take_link_requests(&mut self) -> Vec<String>;
}
