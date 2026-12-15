#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    First,
    Second,
    Third,
    Order,
    Shipping,
    Preview,
    Finish,
    Building,
    Asterisk,
    Folder,
    Check,
    CenterFirst,
    CenterSecond,
    CenterThird,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Size {
    ExtraSmall,
    Small,
    Medium,
    Large,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Direction {
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Action {
    Click(Step),
    Activate(Step),
    ChangeDirection,
    ToggleDisabled,
    Reset,
    SelectSize(Size),
}

pub(super) struct Mark {
    pub current: Option<bool>,
    pub disabled: Option<bool>,
}

pub(super) struct Choices {
    pub groups: [Vec<Mark>; 4],
}

pub(super) struct Outcome {
    pub keyboard_activation: Option<bool>,
    pub surface_error: Option<String>,
    pub choices: Choices,
    pub direction: Option<Direction>,
    pub size_selected: Option<bool>,
}

pub(super) trait StepperPanel {
    async fn title(&mut self) -> Option<String>;
    async fn choices(&mut self) -> Choices;
    async fn direction(&mut self) -> Option<Direction>;
    async fn descriptions(&mut self) -> [Vec<Option<String>>; 2];
    async fn size_selected(&mut self, size: Size) -> Option<bool>;
    async fn act(&mut self, action: Action) -> Outcome;
}
