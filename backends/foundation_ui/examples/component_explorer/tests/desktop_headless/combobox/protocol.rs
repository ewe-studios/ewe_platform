//! Name the visible examples and their parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Picker {
    Default,
    Multiple,
    Groups,
    Disabled,
    Icons,
    Check,
    Footer,
    Custom,
    Badges,
    Maximum,
    Pinned,
    Rich,
    Overflow,
    Count,
    Values,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Report {
    Basic,
    Grouped,
    Badges,
    Count,
}
#[derive(Clone, Copy, Debug)]
pub(super) enum Key {
    Enter,
    Escape,
    Down,
    Up,
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
#[derive(Clone, Copy, Debug)]
pub(super) struct SurfaceFrame {
    pub offset: (f32, f32),
    pub width: f32,
    pub opacity: f32,
    pub shadow: f32,
}
