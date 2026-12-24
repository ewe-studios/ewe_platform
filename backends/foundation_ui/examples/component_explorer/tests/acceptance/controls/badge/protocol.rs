#[derive(Clone, Copy, Debug)]
pub(super) enum Size {
    ExtraSmall,
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy)]
pub(super) enum InboxAction {
    PressEnter,
    Click,
    Activate,
    Clear,
    Reset,
}

#[derive(Debug)]
pub(super) struct Indicator {
    pub text: Option<String>,
    pub visible: bool,
}

pub(super) struct Inbox {
    pub unread: Indicator,
    pub available: Indicator,
    pub accessible_names: Vec<String>,
    pub focused: bool,
}

#[derive(Clone, Copy)]
pub(super) enum Examples {
    IconCounts,
    PortraitCounts,
    Colors,
    StatusIcons,
    Nested,
}

pub(super) struct BadgeExamples {
    pub indicators: Vec<Indicator>,
    pub accessible_names: Vec<String>,
}

pub(super) struct DocumentBadge {
    pub text: Option<String>,
    pub pin_visible: bool,
    pub accessible_names: Vec<String>,
}

pub(super) trait BadgePanel {
    async fn size_choices(&mut self) -> Vec<(String, bool)>;
    async fn gallery(&mut self) -> Gallery;
    async fn description(&mut self) -> Option<String>;
    async fn title(&mut self) -> Option<String>;
    async fn document_badge(&mut self) -> DocumentBadge;
    async fn inbox(&mut self) -> Inbox;
    async fn act_on_inbox(&mut self, action: InboxAction) -> Inbox;
    async fn examples(&mut self, examples: Examples) -> BadgeExamples;
    async fn size_selected(&mut self, size: Size) -> Option<bool>;
    async fn select_size(&mut self, size: Size) -> Option<bool>;
}

/// A separate observation for each ordered group in the gallery.
#[derive(Debug)]
pub(super) struct Group {
    pub heading: Option<String>,
    pub box_center: Option<(f32, f32)>,
    pub heading_top: f32,
    pub hosts: Vec<Host>,
}

#[derive(Debug)]
pub(super) struct Host {
    pub portrait: Option<u64>,
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    pub markers: Vec<Mark>,
}

#[derive(Debug)]
pub(super) struct Mark {
    pub text: Option<String>,
    pub symbol: bool,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug)]
pub(super) struct Gallery {
    pub groups: Vec<Group>,
    pub size: Option<String>,
    pub app_controls: Vec<String>,
    pub names: Vec<String>,
}
