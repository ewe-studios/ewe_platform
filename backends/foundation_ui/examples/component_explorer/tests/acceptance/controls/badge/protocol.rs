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
    async fn title(&mut self) -> Option<String>;
    async fn document_badge(&mut self) -> DocumentBadge;
    async fn inbox(&mut self) -> Inbox;
    async fn act_on_inbox(&mut self, action: InboxAction) -> Inbox;
    async fn examples(&mut self, examples: Examples) -> BadgeExamples;
    async fn size_selected(&mut self, size: Size) -> Option<bool>;
    async fn select_size(&mut self, size: Size) -> Option<bool>;
}
