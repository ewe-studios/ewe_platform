//! Names used by the Checkbox examples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Choice {
    Updates,
    Remember,
    Bare,
    All,
    Readme,
    Cargo,
    Main,
    Checked,
    Unchecked,
    Automatic,
    Notify,
    Terms,
}
use Choice::*;
pub(super) const CHOICES: [Choice; 12] = [
    Updates, Remember, Bare, All, Readme, Cargo, Main, Checked, Unchecked, Automatic, Notify, Terms,
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Size {
    XSmall,
    Small,
    Medium,
    Large,
}
pub(super) const SIZES: [Size; 4] = [Size::XSmall, Size::Small, Size::Medium, Size::Large];
#[derive(Clone, Copy, Debug)]
pub(super) enum Window {
    Narrow,
    Wide,
}
#[derive(Clone, Copy, Debug)]
pub(super) enum Activation {
    Pointer,
    Space,
    Enter,
    LastLine,
    Help,
}
#[derive(Clone, Copy, Debug)]
pub(super) enum Preview {
    Notes,
    Group,
    Locked,
    Reset,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum State {
    Clear,
    Checked,
    Mixed,
}
