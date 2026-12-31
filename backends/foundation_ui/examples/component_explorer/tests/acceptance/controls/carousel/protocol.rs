//! Describe the controls and observations without desktop selectors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Section {
    Basic,
    Custom,
    Multiple,
    Vertical,
    Looping,
    Controlled,
}

pub(super) const SECTIONS: [Section; 6] = [
    Section::Basic,
    Section::Custom,
    Section::Multiple,
    Section::Vertical,
    Section::Looping,
    Section::Controlled,
];

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Icon {
    Left,
    Right,
    Up,
    Down,
    Other,
}

#[derive(Clone, Copy)]
pub(super) enum Navigation {
    Next,
    Previous,
    Page(u8),
    First,
    Last,
    TryNext,
    TryPrevious,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    NextThenLeft,
    NextWithSpace,
    InspectForward,
    DragLeft(u8),
    DragRight(u8),
    DiagonalDrag,
    SwipeDown,
    CancelSwipe,
    WheelPair,
    WheelNext,
    WheelPrevious,
    WheelCrossAxis,
    WheelDiagonalCrossAxis,
}

pub(super) struct Label {
    pub text: String,
    pub height: f32,
}

pub(super) struct Heading {
    pub title: String,
    pub description: String,
    pub title_gap: f32,
    pub description_gap: f32,
    pub example_gap: f32,
    pub indent: f32,
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    pub slides_start: (f32, f32),
}

pub(super) struct Introduction {
    pub title: String,
    pub description: String,
    pub size: String,
    pub examples: Vec<Heading>,
}

pub(super) struct Card {
    pub number: u8,
    pub caption: String,
    pub across: f32,
    pub down: f32,
    pub width: f32,
    pub height: f32,
    pub caption_offset: (f32, f32),
}

pub(super) struct Direction {
    pub available: Option<bool>,
    pub icon: Option<Icon>,
    pub caption: Option<String>,
    pub inset: Option<f32>,
    pub width: f32,
    pub height: f32,
    pub separation: f32,
    pub offset: f32,
}

pub(super) struct PageChoice {
    pub label: Label,
    pub selected: Option<bool>,
    pub separation: f32,
    pub offset: f32,
    pub width: f32,
}

pub(super) struct Report {
    pub text: String,
    pub gap: f32,
    pub commands: Vec<(Label, f32, f32)>,
}

pub(super) struct Example {
    pub focus_unchanged: bool,
    pub section: Section,
    pub centered_by: f32,
    pub width: f32,
    pub height: f32,
    pub cards: Vec<Card>,
    pub directions: [Direction; 2],
    pub accessible_names: Vec<String>,
    pub choices: Vec<PageChoice>,
    pub report: Option<Report>,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum TravelDirection {
    Left,
    Right,
}

pub(super) enum Effect {
    Navigation,
    Attempt {
        keyboard_accepted: bool,
    },
    PointerSelection(Vec<Card>),
    FocusRetained(bool),
    Hint {
        tip: String,
        label: String,
        shown_early: bool,
        above_and_centered: bool,
    },
    Travel {
        direction: TravelDirection,
        distance: f32,
    },
    PageMovement(Vec<f32>),
    Cancellation {
        progress: Vec<f32>,
        page_movement: f32,
    },
    Wheel {
        default_prevented: bool,
    },
}

pub(super) struct Visit {
    pub example: Example,
    pub effect: Effect,
}

pub(super) struct Choice {
    pub name: String,
    pub selected: Option<bool>,
    pub mark: Option<String>,
    pub gap: Option<f32>,
}

pub(super) struct SizeMenu {
    pub current: String,
    pub options: Vec<Choice>,
}

pub(super) struct Selection {
    pub caption: String,
    pub menu_visible: bool,
}

pub(super) trait Gallery {
    fn in_gallery(&self) -> bool;
    fn open_carousel(&mut self) -> Option<(String, Introduction)>;
    fn example(&mut self, section: Section) -> Example;
    fn navigate(&mut self, section: Section, action: Navigation) -> Visit;
    fn size_options(&mut self) -> SizeMenu;
    fn choose_size(&mut self, size: &'static str) -> Selection;
    fn leave_size_options(&mut self) -> Selection;
}
