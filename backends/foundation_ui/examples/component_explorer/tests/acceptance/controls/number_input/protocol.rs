//! Define the Number Input actions and observations used by the examples.

#[derive(Clone, Copy, Debug)]
pub(super) enum Field {
    Default,
    Disabled,
    Suffix,
    Range,
    Formatted,
    Custom,
    Quantity,
    Preview,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Direction {
    Decrease,
    Increase,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Target {
    Input(Field),
    Step(Field, Direction),
    Detail,
    Back,
    Help,
    Reset,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Action {
    Enter(Target),
    Focus(Target),
    Invoke(Target),
    Click(Target),
    Clear(Field),
    Type(Field, &'static str),
    Key(&'static str),
}

pub(super) trait NumberInputPanel {
    async fn act(&mut self, action: Action) -> Option<bool>;
    async fn draft(&mut self, field: Field) -> Option<String>;
    async fn help_text(&mut self) -> Option<String>;
    async fn detail_entry_has_focus(&mut self) -> bool;
}
