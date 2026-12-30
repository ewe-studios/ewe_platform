#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Choice {
    Standard,
    Express,
    Pickup,
    Monthly,
    Yearly,
    Lifetime,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Size {
    ExtraSmall,
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Control {
    Components,
    Card,
    PreviewExpress,
    Choice(Choice),
    Size(Size),
    Back,
    Reset,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Focus {
    Card,
    Choice(Choice),
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Key {
    Down,
    Tab,
    Right,
    ShiftTab,
    Up,
}

pub(super) struct RenderedChoice {
    pub choice: Choice,
    pub checked: Option<bool>,
    pub disabled: Option<bool>,
}

pub(super) struct AccessibleRadio {
    pub name: String,
    pub checked: Option<bool>,
}

pub(super) struct GroupReading {
    pub choices: [RenderedChoice; 6],
    pub accessible: Vec<AccessibleRadio>,
    pub error: Option<String>,
}

pub(super) struct Description {
    pub text: Option<String>,
    pub visible: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Orientation {
    Vertical,
    Horizontal,
}

pub(super) struct LayoutReading {
    pub delivery: Option<Orientation>,
    pub billing: Option<Orientation>,
    pub billing_fits_panel: bool,
}

pub(super) struct PreviewReading {
    pub express_checked: Option<bool>,
    pub focus: Option<Focus>,
}

pub(super) trait RadioPanel {
    async fn activate(&mut self, control: Control) -> bool;
    async fn filter_gallery(&mut self, query: &str);
    async fn click_choice(&mut self, choice: Choice);
    async fn focus_choice(&mut self, choice: Choice) -> bool;
    async fn press_key(&mut self, key: Key);
    async fn use_comparison_viewport(&mut self);
    async fn groups(&mut self) -> GroupReading;
    async fn layout(&mut self) -> LayoutReading;
    async fn descriptions(&mut self) -> [Description; 3];
    async fn focus(&mut self) -> Option<Focus>;
    async fn preview_express_checked(&mut self) -> Option<bool>;
    async fn size_selected(&mut self, size: Size) -> Option<bool>;
    async fn section_text(&mut self, id: &str) -> Option<String>;
}
