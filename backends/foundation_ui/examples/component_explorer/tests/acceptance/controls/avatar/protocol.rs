#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Size {
    ExtraSmall,
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy)]
pub(super) enum Action {
    ClickRemove,
    Fail,
    RestoreWithEnter,
    Back,
    OpenAvatar,
    FocusRestore,
    Reset,
    SelectSize(Size),
}

pub(super) struct Portrait {
    pub source: Option<String>,
    pub fallback: Option<String>,
    pub shows_picture: bool,
    pub pictures: [Option<u64>; 4],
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
    pub default_members: Vec<u64>,
    pub limited_members: Vec<u64>,
    pub unexpected_examples: Vec<String>,
    pub horizontal_steps: Vec<f32>,
    pub row_centers: [f32; 2],
    pub row_step: f32,
    pub ellipsis_gap: f32,
    pub default_ellipsis: Option<String>,
    pub initials_count: Option<String>,
    pub limited_ellipsis: Option<String>,
}

pub(super) trait AvatarPanel {
    async fn first_portraits(&mut self) -> [Option<u64>; 12];
    async fn title(&mut self) -> Option<String>;
    async fn perform(&mut self, action: Action);
    async fn portrait(&mut self) -> Portrait;
    async fn preview(&mut self) -> Preview;
    async fn groups(&mut self) -> Groups;
    async fn menu(&mut self) -> Menu;
    async fn sections(&mut self) -> Sections;
    async fn samples(&mut self) -> Vec<Sample>;
}

pub(super) struct Menu {
    pub trigger: String,
    pub choices: [(String, bool, f32); 4],
    pub initially_visible: bool,
    pub still_visible: bool,
}

pub(super) struct Sections {
    pub copy: Vec<String>,
    pub vertical_ranges: Vec<(f32, f32)>,
    pub extra_controls: Vec<String>,
    pub trigger_right_of_heading: bool,
}

pub(super) struct Sample {
    pub name: String,
    pub center: [f32; 2],
    pub size: [f32; 2],
    pub corners: [f32; 4],
    pub borders: [f32; 4],
    pub depth: (u32, usize),
    pub outline: Vec<[f32; 2]>,
    pub has_source: bool,
}
