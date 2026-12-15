//! Define the Dialog actions and observations used by both delivery modes.

#[derive(Clone, Copy, Debug)]
pub(crate) enum Target {
    Open,
    Other,
    Untitled,
    Restart,
    Reset,
    Scroll,
    Table,
    SelectableText,
    Padding,
    Style,
    Compact,
    Content,
    Title,
    Draft,
    DraftStatus,
    Reply,
    Birth,
    Cancel,
    Confirm,
    Result,
    Count,
    Rows,
    Notes,
    Brief,
    Message,
}

#[derive(Clone, Copy)]
pub(crate) enum Key {
    X,
    Escape,
    Home,
    End,
    Tab,
    ShiftTab,
    SelectAll,
    Copy,
}

#[derive(Clone, Copy)]
pub(crate) enum Action {
    Enter(Target),
    Click(Target),
    Focus(Target),
    Type(Target, &'static str),
    Key(Key),
    Wheel,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Layout {
    FirstRowVisible,
    LastRowVisible,
    CancelReachable,
    ConfirmReachable,
}

pub(crate) trait DialogPanel {
    async fn act(&mut self, action: Action);
    async fn closed(&mut self) -> bool;
    async fn visible(&mut self, target: Target) -> bool;
    async fn focused(&mut self, target: Target) -> bool;
    async fn draft(&mut self, target: Target) -> Option<String>;
    async fn saved_draft_preserved(&mut self) -> bool;
    async fn text(&mut self, target: Target) -> Option<String>;
    async fn selected(&mut self, target: Target) -> Option<bool>;
    async fn clipboard(&mut self) -> Option<String>;
    async fn layout(&mut self, expected: Layout) -> bool;
}
