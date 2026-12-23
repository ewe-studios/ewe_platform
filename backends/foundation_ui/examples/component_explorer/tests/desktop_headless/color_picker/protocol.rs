//! User actions and observations shared by the color examples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Size {
    XSmall,
    Small,
    Medium,
    Large,
}
pub(super) enum Choice {
    Gallery,
    SearchPickers,
    SelectPicker,
    Accent,
    FirstText,
    FirstCaret,
    SecondText,
    ChooseGreen,
    ChooseRed,
    FeaturedRed,
    PreviewBlue,
    PreviewRed,
    LeaveRed,
    Escape,
    Channels,
    TypeRed,
    TypeInvalid,
    Confirm,
    Resize(Size),
}
#[derive(Debug, Default)]
pub(super) struct BoxReading {
    pub width: f32,
    pub height: f32,
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub center_x: f32,
    pub center_y: f32,
    pub visible: bool,
    pub framed: bool,
    pub color: Option<String>,
    pub text: Option<String>,
    pub radii: [f32; 4],
}
pub(super) struct Field {
    pub frame: BoxReading,
    pub swatch: BoxReading,
    pub text: BoxReading,
    pub caret: BoxReading,
    pub value: Option<String>,
    pub icon: Option<String>,
    pub clear: bool,
    pub text_gap: f32,
}
pub(super) struct Section {
    pub heading: BoxReading,
    pub description: BoxReading,
    pub frame: BoxReading,
    pub top_inset: f32,
    pub center_offset: f32,
}
pub(super) struct Swatch {
    pub tile: BoxReading,
    pub delta_x: f32,
    pub delta_y: f32,
}
pub(super) struct Popup {
    pub readings: [BoxReading; 4],
    pub panel: BoxReading,
    pub palette: BoxReading,
    pub channels: BoxReading,
    pub shades: Vec<Swatch>,
    pub featured: Vec<Swatch>,
    pub sliders: Vec<BoxReading>,
    pub draft: Option<String>,
    pub preview: BoxReading,
    pub editing: bool,
    pub input: bool,
}
pub(super) struct Page {
    pub matches: Vec<String>,
    pub query: Option<String>,
    pub status: Option<String>,
    pub selected: Option<bool>,
    pub title: BoxReading,
    pub description: BoxReading,
    pub size: BoxReading,
    pub theme: Section,
    pub select: Section,
    pub card: BoxReading,
    pub result: BoxReading,
    pub accent: BoxReading,
    pub label: BoxReading,
    pub help: BoxReading,
    pub sample: BoxReading,
    pub selected_label: BoxReading,
    pub selected_value: BoxReading,
    pub fields: [Field; 2],
    pub popup: Popup,
    pub dark: bool,
    pub third: bool,
    pub accent_caret: bool,
    pub accent_offset: f32,
    pub help_gap: f32,
    pub accent_clearance: f32,
    pub section_gap: f32,
    pub field_gap: f32,
    pub sample_insets: [f32; 3],
    pub card_insets: [f32; 5],
    pub text_inset: f32,
    pub help_inset: f32,
    pub lower_inset: f32,
    pub clip_insets: [f32; 4],
    pub menu_marks: Vec<(Size, String)>,
}
pub(super) trait Picker {
    fn find_picker(&mut self) -> Result<(), String>;
    fn perform(&mut self, choice: Choice) -> Result<(), String>;
    fn read(&mut self) -> Page;
}
