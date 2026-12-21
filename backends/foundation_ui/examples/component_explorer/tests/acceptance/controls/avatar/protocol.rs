#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Size {
    ExtraSmall,
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy)]
pub(super) enum PortraitChange {
    Remove,
    Fail,
    RestoreWithEnter,
    Reset,
}
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Source {
    Absent,
    UnavailablePortrait,
    Other,
}

pub(super) struct Portrait {
    pub source: Source,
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
    pub horizontal_steps: Vec<f32>,
    pub row_centers: [f32; 2],
    pub row_step: f32,
    pub ellipsis_gap: f32,
    pub default_ellipsis: Option<String>,
    pub initials_count: Option<String>,
    pub limited_ellipsis: Option<String>,
    pub earlier_on_top: Vec<bool>,
    pub first_to_second: [f32; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    GroupFrame,
    InitialsRow,
    Ana,
    OverflowToggle,
    UpperEllipsis,
    OverflowCount,
    LowerEllipsis,
    SizeMenu,
    Remove,
    Fail,
    Reset,
    PreviewRemove,
    PreviewFail,
    PreviewReset,
}

pub(super) trait AvatarPanel {
    fn shown(&self, part: Part) -> bool;
    fn in_gallery(&self) -> bool;
    fn open_avatar(&mut self) -> Option<String>;
    fn visit_preview(&mut self) -> Portrait;
    fn revisit_preview(&mut self) -> Preview;
    fn prepare_restore(&mut self) -> Portrait;
    fn update_portrait(&mut self, change: PortraitChange) -> Portrait;
    fn inspect_portraits(&mut self) -> Portrait;
    fn read_initial_portraits(&mut self) -> [Option<u64>; 12];
    fn read_groups(&mut self) -> Groups;
    fn read_right_to_left(&mut self) -> Groups;
    fn compare_sizes(&mut self) -> Menu;
    fn select_size(&mut self, size: Size) -> String;
    fn reset_size(&mut self) -> String;
    fn inspect_sections(&mut self) -> Sections;
    fn appearance(&mut self) -> Appearance;
}

pub(super) struct Appearance {
    pub samples: Vec<Sample>,
    pub ordered_overlap: Vec<(f32, f32, bool)>,
    pub row_offsets: Vec<f32>,
    pub row_gaps: Vec<(f32, f32)>,
    pub last_label_offset: f32,
    pub groups: Groups,
    pub portrait: Portrait,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Content {
    Jason,
    Anonymous,
    Initials,
    User,
    Building,
    Member,
    Ellipsis,
    Shape,
    Style,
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
    pub trigger_right_of_heading: bool,
}

pub(super) struct Sample {
    pub kind: Content,
    pub size: [f32; 2],
    pub corners: [f32; 4],
    pub borders: [f32; 4],
    pub outline: Vec<[f32; 2]>,
    pub has_source: bool,
}

// The renderer reports logical measurements. Only the driver handles device scaling.
pub(super) trait Renderer: AvatarPanel {
    fn focus_restore(&mut self) -> Portrait;
    fn preview_controls(&mut self) -> Controls;
    fn portrait_source(&self) -> Option<String>;
    fn preview_remove_visible(&self) -> bool;
    fn show_narrow_preview(&mut self);
    fn measure_column(&self) -> Column;
    fn read_paint(&mut self) -> Paint;
    fn read_menu(&mut self) -> MenuDetails;
    fn inspect_strip(&self) -> Strip;
    fn scroll_group(&mut self, end: GroupEnd) -> Strip;
}

pub(super) struct Controls {
    pub inside: [bool; 3],
    pub restored: bool,
}

#[derive(Clone, Copy)]
pub(super) enum GroupEnd {
    Start,
    End,
}

pub(super) struct Strip {
    pub within_window: bool,
    pub diameter: [f32; 2],
    pub first_inside: bool,
    pub last_inside: bool,
    pub trailing_overflow: f32,
    pub first_top: f32,
    pub last_top: f32,
}
pub(super) struct Column {
    pub inside_window: bool,
    pub menu_inset: f32,
    pub rows: [Row; 5],
}
pub(super) struct Row {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    pub heading: f32,
    pub help: f32,
    pub width_difference: f32,
    pub left_offsets: [f32; 3],
    pub right_overflow: [f32; 3],
    pub vertical_gaps: [f32; 3],
    pub side_gaps: [f32; 2],
}
pub(super) struct MenuDetails {
    pub item_count: usize,
    pub items: [MenuItem; 4],
    pub menu: Menu,
}
pub(super) struct MenuItem {
    pub inset: f32,
    pub mark: Option<String>,
    pub selection: Option<bool>,
    pub toggle: Option<String>,
}
pub(super) struct Paint {
    pub spans: [f32; 2],
    pub row_gap: f32,
    pub members: Vec<Coverage>,
    pub custom_borders: [bool; 2],
    pub square_shadows: usize,
    pub shadows: Vec<Layer>,
    pub icon_containment: [bool; 2],
    pub custom_loaded: [bool; 2],
}
pub(super) struct Coverage {
    pub overlaps: bool,
    pub area: f32,
    pub full_area: f32,
}
pub(super) struct Layer {
    pub blur: f32,
    pub below: f32,
    pub corner: f32,
    pub offset: [f32; 2],
    pub width: f32,
    pub opacity: f32,
    pub pixel: f32,
}
