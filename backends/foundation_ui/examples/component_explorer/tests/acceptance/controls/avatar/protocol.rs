#[derive(Clone, Copy, Debug)]
pub(super) enum Size {
    ExtraSmall,
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy)]
pub(super) enum Action {
    ClickRemove,
    RestoreWithEnter,
    Back,
    OpenAvatar,
    FocusRestore,
    Reset,
    ToggleOverflow,
    SelectSize(Size),
}

pub(super) struct Portrait {
    pub shows_picture: bool,
    pub text: Option<String>,
    pub initials_example: Option<String>,
    pub anonymous_has_picture: bool,
    pub image_labels: Vec<String>,
    pub control_has_focus: bool,
}

pub(super) struct Preview {
    pub text: Option<String>,
    pub card_has_focus: bool,
}

pub(super) struct Groups {
    pub default_members: Vec<usize>,
    pub limited_members: Vec<usize>,
    pub default_ellipsis: Option<String>,
    pub initials_count: Option<String>,
    pub limited_ellipsis: Option<String>,
}

pub(super) trait AvatarPanel {
    async fn title(&mut self) -> Option<String>;
    async fn perform(&mut self, action: Action);
    async fn portrait(&mut self) -> Portrait;
    async fn preview(&mut self) -> Preview;
    async fn groups(&mut self) -> Groups;
    async fn size_selected(&mut self, size: Size) -> Option<bool>;
}
