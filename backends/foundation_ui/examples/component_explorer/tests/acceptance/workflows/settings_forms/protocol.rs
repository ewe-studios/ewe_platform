//! Define the settings and forms actions and the results a person can observe.

#[derive(Clone, Copy, Debug)]
pub(crate) enum Panel {
    InputGroup,
    Switch,
    Radio,
    Settings,
    Slider,
    Toggle,
    Toolbar,
    Select,
    Menu,
    NativeMenu,
    Kbd,
    DatePicker,
    ColorPicker,
    Form,
    Input,
    NumberInput,
    OtpInput,
    Questionnaire,
    Rating,
    Speech,
    Stepper,
    Textarea,
    TimeField,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Preference {
    Editable,
    LockedOff,
    LockedOn,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum QuantityCase {
    Range,
    Correction,
    TrailingText,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Target {
    Panel(Panel),
    Preference(Preference),
    QuantityCase(QuantityCase),
    ComponentsTab,
    StoriesTab,
    ComponentSearch,
    PanelBack,
    InputGroupQuery,
    InputGroupSelectAll,
    InputGroupLockedSearch,
    InputGroupSearchCount,
    PreviewInputGroupQuery,
    Save,
    SaveCount,
    SaveStatus,
    FinishSave,
    EditableSwitch,
    LockedSwitch,
    SwitchCount,
    Express,
    LockedPickup,
    AutoUpdate,
    AutoUpdateStatus,
    SettingsReset,
    LogarithmicSlider,
    SliderValue,
    Day,
    Week,
    ToggleBold,
    ToggleItalic,
    CurrentPeriod,
    CurrentFormatting,
    ToolbarBold,
    ToolbarBoldStatus,
    FontChooser,
    SerifFont,
    ToolbarFont,
    FruitChooser,
    FruitQuery,
    Orange,
    Fruit,
    PrimaryExport,
    ExportMenu,
    MoreExports,
    Report,
    ExportResult,
    OpenMenu,
    SearchCommand,
    MenuResult,
    OpenNativeMenu,
    MoreNativeCommands,
    LockedNativeCommand,
    NativeReport,
    NativeMenuResult,
    PlusHint,
    MinusHint,
    EscapeHint,
    DateRange,
    February29,
    March3,
    ConfirmRange,
    DateResult,
    RedAccent,
    AccentValue,
    Email,
    Bio,
    Birthday,
    FormLabels,
    Phone,
    PhoneDigits,
    FormattedPhone,
    QuantityIncrease,
    NumberQuantity,
    OtpCode,
    LockedOtpCode,
    OtpCount,
    QuestionnaireErrorExample,
    ReasonError,
    ProfileReason,
    ProfileSubmit,
    QuestionnaireResult,
    FourthStar,
    LockedSecondStar,
    LockedFifthStar,
    StartDictation,
    CancelDictation,
    Transcript,
    SecondStep,
    StepperAxis,
    TextNotes,
    Chat,
    ChatCount,
    AppointmentSeconds,
    TimeReset,
    LockedSeconds,
    ProductUpdates,
    AcceptedPreferences,
    CustomerName,
    OrderQuantity,
    QuantityFeedback,
    OrderReceipt,
    AcceptedOrders,
    SectionTitle,
    ComponentCategory,
    SettingsCategory,
    StoryCategory,
    FormsCategory,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Key {
    Down,
    Enter,
    Left,
    Right,
    Up,
    Character(char),
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Action {
    Enter(Target),
    Click(Target),
    Focus(Target),
    Hover(Target),
    Press(Key),
    SubmitText(Target, &'static str),
    Erase(Target),
    EraseTyped(&'static str),
}

#[derive(Clone, Copy)]
pub(crate) enum Start {
    Catalog,
    Panel(Panel),
    Preference(Preference),
    Quantity(QuantityCase),
}

pub(crate) enum Request {
    Text(Target),
    Value(Target),
    Selected(Target),
    Focused(Target),
    Shown(Target),
    Customer,
    Accepted,
}
pub(crate) struct Input {
    pub(super) action: Action,
    pub(super) requests: Vec<Request>,
}
pub(crate) struct Record {
    pub(super) action: Action,
    pub(super) accepted: bool,
    pub(super) readings: Vec<Reading>,
}
#[derive(Default)]
pub(crate) struct History {
    pub(super) setup: Vec<(Target, bool)>,
    pub(super) customer: Option<String>,
    pub(super) records: Vec<Record>,
}
pub(crate) enum Reading {
    Text(Option<String>),
    Value(Option<String>),
    Selected(Option<bool>),
    Focused(bool),
    Shown(bool),
    Customer(Option<String>),
    Accepted(bool),
}

pub(crate) trait SettingsForms {
    fn prepare(&mut self, start: Start, prior: Vec<Input>) -> History {
        let mut history = History::default();
        let path = match start {
            Start::Catalog => None,
            Start::Panel(panel) => Some([Target::ComponentsTab, Target::Panel(panel)]),
            Start::Preference(example) => Some([Target::StoriesTab, Target::Preference(example)]),
            Start::Quantity(example) => Some([Target::StoriesTab, Target::QuantityCase(example)]),
        };
        if let Some(path) = path {
            for target in path {
                history
                    .setup
                    .push((target, self.act(Action::Enter(target))));
            }
        }
        if matches!(start, Start::Quantity(_)) {
            history.customer = self.value(Target::CustomerName);
        }
        for input in prior {
            history.records.push(self.perform(input));
        }
        history
    }

    fn perform(&mut self, input: Input) -> Record {
        let accepted = self.act(input.action);
        let mut readings = Vec::with_capacity(input.requests.len());
        for request in input.requests {
            readings.push(match request {
                Request::Text(t) => Reading::Text(self.text(t)),
                Request::Value(t) => Reading::Value(self.value(t)),
                Request::Selected(t) => Reading::Selected(self.selected(t)),
                Request::Focused(t) => Reading::Focused(self.focused(t)),
                Request::Shown(t) => Reading::Shown(self.shown(t)),
                Request::Customer => Reading::Customer(self.value(Target::CustomerName)),
                Request::Accepted => Reading::Accepted(accepted),
            });
        }
        Record {
            action: input.action,
            accepted,
            readings,
        }
    }

    fn act(&mut self, action: Action) -> bool;
    fn shown(&mut self, target: Target) -> bool;
    fn text(&mut self, target: Target) -> Option<String>;
    fn value(&mut self, target: Target) -> Option<String>;
    fn selected(&mut self, target: Target) -> Option<bool>;
    fn focused(&mut self, target: Target) -> bool;
}
