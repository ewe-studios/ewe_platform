//! Describe the user actions and evidence the Input scenarios need.

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum Field {
    Message,
    PreviewMessage,
    Prefilled,
    Email,
    Phone,
    Currency,
    Pattern,
    Validation,
    ReadOnly,
    Disabled,
    Password,
    Centered,
    RightAligned,
    Plain,
    Colored,
    Search,
    FilteredSearch,
    ComposedSearch,
    DisabledSearch,
    Context,
    Tokens,
    List,
    Completion,
    Customer,
    Quantity,
    Content(Content),
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum Content {
    Name,
    Username,
    CurrentPassword,
    NewPassword,
    OneTimeCode,
    Email,
    Telephone,
    Url,
    Card,
    Expiration,
    SecurityCode,
    PostalCode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum InputRole {
    Text,
    Password,
    Email,
    Phone,
    Url,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum Readout {
    MessageStatus,
    MessageCount,
    FocusedValue,
    PhoneDigits,
    FormattedPhone,
    FormattedCurrency,
    PatternCode,
    FormattedPattern,
    QuantityFeedback,
    AcceptedOrders,
    OrderReceipt,
    ContextStatus,
    References,
    SubmittedList,
    SubmittedCompletion,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum Value {
    Draft(Field),
    Text(Readout),
    Clipboard,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Size {
    ExtraSmall,
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Clear {
    Message,
    Prefilled,
    ComposedSearch,
    DisabledSearch,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum MenuCommand {
    Custom,
    Copy,
    Paste,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum TokenAction {
    Save,
    Restore,
    ReadOnly,
    Disable,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Target {
    Input(Field),
    Clear(Clear),
    RevealPassword,
    Reset,
    Back,
    Detail,
    Size(Size),
    Context(MenuCommand),
    Token(TokenAction),
    FirstMatch,
    SecondMatch,
    FirstCompletion,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Key {
    Character(char),
    Escape,
    Backspace,
    Enter,
    Delete,
    Down,
    Up,
    OpenContextMenu,
    ExtendSelectionLeft,
    Copy,
    Undo,
}

#[derive(Clone, Copy)]
pub(super) enum Action {
    Observe,
    Focus(Target, bool),
    Activate(Target, bool),
    Click(Target),
    Type(&'static str),
    Press(Key),
}

pub(super) struct MaskEvidence {
    pub value: String,
    pub text_is_exposed: bool,
}

pub(super) trait InputPanel {
    async fn focus(&mut self, target: Target) -> bool;
    async fn activate(&mut self, target: Target) -> bool;
    async fn click(&mut self, target: Target);
    async fn press(&mut self, key: Key);

    async fn value(&mut self, value: Value) -> Option<String>;
    async fn focused(&mut self, target: Target) -> bool;
    async fn visible(&mut self, target: Target) -> bool;
    async fn selected(&mut self, target: Target) -> Option<bool>;
    async fn announces_role(&mut self, field: Field, role: InputRole) -> bool;
    async fn mask(&mut self, field: Field, private_text: &str) -> MaskEvidence;
    async fn announces_text(&mut self, text: &str) -> bool;
}
