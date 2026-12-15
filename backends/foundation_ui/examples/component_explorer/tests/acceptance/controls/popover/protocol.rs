//! Describe the user inputs and observations for the Popover panel.

#[derive(Clone, Copy, Debug)]
pub(super) enum Anchor {
    TopLeft,
    TopCenter,
    TopRight,
    LeftCenter,
    RightCenter,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Control {
    DefaultTrigger,
    Greeting,
    Close,
    Form,
    DraftInput,
    Submit,
    List,
    Search,
    ListItem(u8),
    ContextTrigger,
    Dismiss,
    Style,
    AsyncMenu,
    Copy,
    Submenu,
    Loading,
    LoadedItem(u8),
    Free,
    Bounded,
    Arrow,
    Placement(Anchor),
}

#[derive(Clone, Copy)]
pub(super) enum Action {
    OpenPanel,
    Enter(Control),
    Click(Control),
    SecondaryClick(Control),
    Escape,
    Confirm,
    ContextKey,
    Type(&'static str),
    ScrollListToEnd,
    WaitHalfSecond,
}

pub(super) trait PopoverPanel {
    async fn act(&mut self, action: Action) -> Option<bool>;
    async fn is_open(&mut self) -> bool;
    async fn shows_text(&mut self, text: &str) -> bool;
    async fn is_visible(&mut self, control: Control) -> bool;
    async fn has_focus(&mut self, control: Control) -> bool;
    async fn draft(&mut self) -> Option<String>;
    async fn result(&mut self) -> Option<String>;
    async fn arrow_enabled(&mut self) -> Option<bool>;
}
