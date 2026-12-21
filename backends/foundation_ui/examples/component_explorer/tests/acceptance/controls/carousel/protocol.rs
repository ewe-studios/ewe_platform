#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Section {
    Basic,
    Custom,
    Multiple,
    Vertical,
    Looping,
    Controlled,
}
#[derive(Clone, Copy, Debug)]
pub(super) enum Action {
    Key(&'static str),
    Click(&'static str),
    Drag(f32),
    PointerThenLeft,
    SpaceOnNext,
    HoverForward,
    CrossAxis,
    PassScroll,
    KeepScroll,
    CancelScroll,
    WheelPair,
    CheckLarge,
    Reject(&'static str),
}

pub(super) trait Gallery {
    fn read_copy(&mut self) -> Vec<(String, String)>;
    fn act(&mut self, section: Section, action: Action);
    fn visible(&mut self, section: Section) -> Vec<String>;
    fn choose_size(&mut self, current: &str, next: &str);
    fn arrows(&mut self, section: Section, height: f32) -> [bool; 2];
    fn pages(&mut self, height: f32) -> [bool; 3];
    fn report(&mut self) -> String;
}
