#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Preset {
    Empty,
    Quarter,
    ThreeQuarters,
    Full,
}

impl Preset {
    pub(super) const ALL: [Self; 4] = [Self::Empty, Self::Quarter, Self::ThreeQuarters, Self::Full];
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Size {
    ExtraSmall,
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Action {
    PreviewPreset(Preset),
    OpenDetail,
    ReturnToPreview,
    Preset(Preset),
    ClickLoading,
    ToggleLoading,
    PressEnterOnSize(Size),
    Start,
    Cancel,
    Play,
    Reset,
}

#[derive(Clone, Copy)]
pub(super) enum AnimationTime {
    OneTick,
    TwoTicks,
    FullPlayback,
}

pub(super) struct Preview {
    pub linear: Option<String>,
    pub radial: Option<String>,
}

pub(super) struct Detail {
    pub linear: Option<String>,
    pub radial: Option<String>,
    pub upload_label: Option<String>,
    pub transfer: Option<String>,
    pub analysis: Option<String>,
    pub upload_value: Option<String>,
    pub estimate: Option<String>,
    pub description: Option<String>,
    pub loading_selected: Option<bool>,
    pub presets_selected: [Option<bool>; 4],
}

pub(super) trait ProgressPanel {
    async fn act(&mut self, action: Action);
    async fn advance(&mut self, time: AnimationTime);
    async fn preview(&mut self) -> Preview;
    async fn detail(&mut self) -> Detail;
    async fn size_selected(&mut self, size: Size) -> Option<bool>;
    async fn size_focused(&mut self, size: Size) -> bool;
}
