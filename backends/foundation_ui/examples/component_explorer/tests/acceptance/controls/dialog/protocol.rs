//! Define the Dialog actions and observations used by all delivery modes.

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
    HeaderClose,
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
    TableRow2,
    Message,
    Options,
    OptionsMenu,
    OptOverlay,
    OptClosable,
    OptCloseButton,
    OptKeyboard,
    EntranceSlide,
    EntranceFade,
    EntranceFadeSlide,
    EntranceNone,
    RunAction,
    ActionNotice,
    ShareOpen,
    ShareBody,
    ShareFile,
    ShareRecipient,
    ShareAccess,
    ShareChoices,
    ShareView,
    ShareEdit,
    ShareNote,
    ShareClose,
    ShareCancel,
    ShareConfirm,
    ShareConfirmed,
    ShareSavedNote,
    ShareReset,
    OpenHeading,
    CustomHeading,
    ScrollHeading,
    TableHeading,
    UntitledHeading,
    PaddingHeading,
    StyleHeading,
    WidthHeading,
    TextHeading,
    FocusHeading,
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
    ClickBackdrop,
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
    async fn checked(&mut self, target: Target) -> Option<bool>;
    async fn draft(&mut self, target: Target) -> Option<String>;
    async fn saved_draft_preserved(&mut self) -> bool;
    async fn text(&mut self, target: Target) -> Option<String>;
    async fn selected(&mut self, target: Target) -> Option<bool>;
    async fn clipboard(&mut self) -> Option<String>;
    async fn layout(&mut self, expected: Layout) -> bool;

    /// Return whether this host exposes desktop keyboard focus tracking and focus restoration on buttons/containers.
    fn supports_focus_restore(&self) -> bool {
        true
    }
}
