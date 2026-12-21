//! Define the actions and visible state of the Date Picker examples.

#[derive(Clone, Copy, Debug)]
pub(super) enum Picker {
    Default,
    Filled,
    Range,
    Interval,
    Excluded,
    Custom,
    Minute,
    Seconds,
    Twelve,
    Birthday,
    Plain,
    Preview,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum TimePart {
    Hour,
    Minute,
    Second,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Size {
    ExtraSmall,
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Target {
    Open(Picker),
    Confirm(Picker),
    Day(Picker, &'static str),
    Preset(Picker, u8),
    Clear(Picker),
    Time(Picker, TimePart),
    ChooseSize(Size),
    Detail,
}

#[derive(Clone, Copy)]
pub(super) enum Action {
    Enter(Target),
    ClickDay(Picker, &'static str),
    Focus(Target),
    TypeBirthday(&'static str),
    Increment,
    ConfirmFocused,
    Escape,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Display {
    Value(Picker),
    Result,
    PreviewResult,
    TimeResult,
    Changes,
}

pub(super) trait DatePickerPanel {
    async fn act(&mut self, action: Action) -> Option<bool>;
    async fn display(&mut self, display: Display) -> Option<String>;
    async fn draft(&mut self, picker: Picker) -> Option<String>;
    async fn expanded(&mut self, picker: Picker) -> Option<bool>;
    async fn focused(&mut self, target: Target) -> bool;
    async fn can_focus(&mut self, target: Target) -> bool;
}
