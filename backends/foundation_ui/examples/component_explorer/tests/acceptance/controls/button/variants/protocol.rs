#[derive(Clone, Copy, Debug)]
pub(crate) enum Variant {
    Default,
    Primary,
    Secondary,
    Danger,
    Warning,
    Success,
    Info,
    Ghost,
    Link,
    Text,
    OutlinePrimary,
    OutlineNormal,
    OutlineDanger,
    OutlineWarning,
    OutlineSuccess,
    OutlineInfo,
    OutlineGhost,
    OutlineLink,
    OutlineText,
}

pub(crate) struct VariantExample {
    pub(crate) variant: Variant,
    pub(crate) label: &'static str,
    pub(crate) key: Key,
}

pub(crate) const VARIANTS: [VariantExample; 19] = {
    use Key::{Enter, Space};
    use Variant::*;

    [
        VariantExample::new(Default, "Default", Enter),
        VariantExample::new(Primary, "Primary", Space),
        VariantExample::new(Secondary, "Secondary", Enter),
        VariantExample::new(Danger, "Danger", Space),
        VariantExample::new(Warning, "Warning", Enter),
        VariantExample::new(Success, "Success", Space),
        VariantExample::new(Info, "Info", Enter),
        VariantExample::new(Ghost, "Ghost", Space),
        VariantExample::new(Link, "Link", Enter),
        VariantExample::new(Text, "Text", Space),
        VariantExample::new(OutlinePrimary, "Primary Button", Enter),
        VariantExample::new(OutlineNormal, "Normal Button", Space),
        VariantExample::new(OutlineDanger, "Danger Button", Enter),
        VariantExample::new(OutlineWarning, "Warning Button", Space),
        VariantExample::new(OutlineSuccess, "Success Button", Enter),
        VariantExample::new(OutlineInfo, "Info Button", Space),
        VariantExample::new(OutlineGhost, "Ghost Button", Enter),
        VariantExample::new(OutlineLink, "Link Button", Space),
        VariantExample::new(OutlineText, "Text Button", Enter),
    ]
};

impl VariantExample {
    const fn new(variant: Variant, label: &'static str, key: Key) -> Self {
        Self {
            variant,
            label,
            key,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Example {
    PressMe,
    IconConfirm,
    IconAbort,
    IconMaximize,
    IconCustomChild,
    IconGhostConfirm,
    IconLink,
    IconText,
    CaretPrimary,
    CaretDefault,
    CaretSecondary,
    CaretGhost,
    CaretLink,
    CaretSmall,
    HorizontalOne,
    HorizontalTwo,
    HorizontalThree,
    VerticalOne,
    VerticalTwo,
    VerticalThree,
    Search,
    Info,
    Close,
    SmallSearch,
    OutlineSearch,
    GhostBack,
    Favorite,
    Custom,
    CustomOutline,
    CustomOutlineWithIcon,
}

pub(crate) const ADDITIONAL_ACTIONS: [Example; 23] = {
    use Example::*;

    [
        PressMe,
        IconConfirm,
        IconAbort,
        IconMaximize,
        IconCustomChild,
        IconGhostConfirm,
        IconLink,
        IconText,
        CaretPrimary,
        CaretDefault,
        CaretSecondary,
        CaretGhost,
        CaretLink,
        CaretSmall,
        HorizontalOne,
        HorizontalTwo,
        HorizontalThree,
        VerticalOne,
        VerticalTwo,
        VerticalThree,
        Custom,
        CustomOutline,
        CustomOutlineWithIcon,
    ]
};

#[derive(Clone, Copy, Debug)]
pub(crate) enum GalleryOption {
    Disabled,
    Loading,
    Selected,
    Compact,
    Shadow,
    Multiple,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum GroupChoice {
    Disabled,
    Loading,
    Selected,
    Compact,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ButtonSize {
    ExtraSmall,
    Small,
    Medium,
    Large,
}

pub(crate) const SIZES: [ButtonSize; 4] = [
    ButtonSize::ExtraSmall,
    ButtonSize::Small,
    ButtonSize::Medium,
    ButtonSize::Large,
];

#[derive(Clone, Copy, Debug)]
pub(crate) enum Progress {
    Percent25,
    Percent35,
    Percent68,
    Percent85,
}

pub(crate) const PROGRESS: [(Progress, &str); 4] = [
    (Progress::Percent25, "25%"),
    (Progress::Percent35, "35%"),
    (Progress::Percent68, "68%"),
    (Progress::Percent85, "85%"),
];

#[derive(Clone, Copy, Debug)]
pub(crate) enum Control {
    Variant(Variant),
    Example(Example),
    Progress(Progress),
    Option(GalleryOption),
    Choice(GroupChoice),
    Size(ButtonSize),
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Text {
    Title,
    Label(Control),
    LastAction,
    ExampleCount,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Key {
    Enter,
    Space,
    Tab,
    ShiftTab,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InputResult {
    Accepted,
    Rejected,
}

impl From<bool> for InputResult {
    fn from(accepted: bool) -> Self {
        if accepted {
            Self::Accepted
        } else {
            Self::Rejected
        }
    }
}

pub(crate) trait ButtonVariantsPanel {
    fn focus(&mut self, control: Control) -> InputResult;
    fn press(&mut self, key: Key);
    fn enter(&mut self, control: Control) -> InputResult;
    fn invoke(&mut self, control: Control) -> InputResult;
    fn reveal_final_example(&mut self);
    fn click_final_example(&mut self);
    fn is_focused(&mut self, control: Control) -> bool;
    fn surface_error(&self) -> Option<String>;
    fn open_choices(&mut self, control: Control) -> bool;
    fn show_progress(&mut self, value: Progress);
    fn ring(&mut self, value: Progress) -> Ring;
    fn selection(&mut self, control: Control) -> Option<bool>;
    fn text(&mut self, text: Text) -> Option<String>;
}

pub(crate) struct Ring {
    pub percentage: String,
    pub visible: bool,
    pub dark: bool,
    pub fill: Option<u32>,
    pub track: Option<u32>,
}
