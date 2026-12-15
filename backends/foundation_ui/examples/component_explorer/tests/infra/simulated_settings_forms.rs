//! Send native desktop inputs and read the settings and forms examples.

use foundation_ui_native::desktop::HeadlessDesktop;

use crate::settings_workflows::protocol::{
    Action, Key, Panel, Preference, QuantityCase, SettingsForms, Target,
};

pub(crate) struct SimulatedSettingsForms {
    host: HeadlessDesktop,
}

impl SimulatedSettingsForms {
    pub(crate) async fn setup(server: bool) -> Self {
        Self {
            host: crate::explorer(server).await,
        }
    }
}

impl SettingsForms for SimulatedSettingsForms {
    async fn act(&mut self, action: Action) -> bool {
        match action {
            Action::Enter(target) => enter(&mut self.host, target_name(target)),
            Action::Click(target) => click(&mut self.host, target_name(target)),
            Action::Focus(target) => self.host.focus_named(target_name(target)),
            Action::Hover(target) => {
                let Some(bounds) = self.host.named_bounds(target_name(target)) else {
                    return false;
                };
                self.host.pointer_hover(bounds.center());
                true
            }
            Action::Press(key) => {
                match key {
                    Key::Down => self.host.press_key("down"),
                    Key::Enter => self.host.press_key("enter"),
                    Key::Escape => self.host.press_key("escape"),
                    Key::Left => self.host.press_key("left"),
                    Key::Right => self.host.press_key("right"),
                    Key::Up => self.host.press_key("up"),
                    Key::Character(value) => self.host.press_key(&value.to_string()),
                }
                true
            }
            Action::SubmitText(target, text) => {
                crate::type_into(&mut self.host, target_name(target), text);
                true
            }
            Action::Erase(target) => erase(&mut self.host, target_name(target)),
            Action::EraseTyped(text) => {
                for _ in text.chars() {
                    self.host.press_key("backspace");
                }
                true
            }
        }
    }

    async fn shown(&mut self, target: Target) -> bool {
        self.host.named_bounds(target_name(target)).is_some()
    }

    async fn text(&mut self, target: Target) -> Option<String> {
        self.host.named_text(target_name(target))
    }

    async fn value(&mut self, target: Target) -> Option<String> {
        self.host.named_value(target_name(target))
    }

    async fn selected(&mut self, target: Target) -> Option<bool> {
        self.host.checked_flag(target_name(target))
    }

    async fn focused(&mut self, target: Target) -> bool {
        self.host.focused_name().as_deref() == Some(target_name(target))
    }
}

pub(crate) fn enter(host: &mut HeadlessDesktop, target: &str) -> bool {
    let entered = host.enter_named(target);
    host.redraw();
    entered
}

pub(crate) fn click(host: &mut HeadlessDesktop, target: &str) -> bool {
    let Some(bounds) = host.named_bounds(target) else {
        return false;
    };
    let point = bounds.center();
    host.pointer_press(point);
    host.pointer_release(point);
    host.redraw();
    true
}

pub(crate) fn erase(host: &mut HeadlessDesktop, target: &str) -> bool {
    let initial = host.named_value(target).unwrap_or_default();
    if !host.focus_named(target) {
        return false;
    }
    for _ in initial.chars() {
        host.press_key("backspace");
    }
    true
}

fn target_name(target: Target) -> &'static str {
    match target {
        Target::Panel(panel) => panel_name(panel),
        Target::Preference(example) => preference_name(example),
        Target::QuantityCase(example) => quantity_name(example),
        Target::ComponentsTab => "catalog-components",
        Target::StoriesTab => "catalog-stories",
        Target::ComponentSearch => "component-search",
        Target::PanelBack => "panel-back",
        Target::StoryBack => "show-catalog",
        Target::InputGroupQuery => "input-group-query",
        Target::InputGroupSelectAll => "input-group-select-all",
        Target::InputGroupLockedSearch => "input-group-locked-search",
        Target::InputGroupSearchCount => "input-group-search-count",
        Target::PreviewInputGroupQuery => "gallery-input-group-query",
        Target::StockChooser => "command-stock-trigger",
        Target::StockQuery => "command-stock-query",
        Target::EmptyStockResult => "command-stock-empty",
        Target::Save => "button-save",
        Target::SaveCount => "button-activation-count",
        Target::SaveStatus => "button-status",
        Target::FinishSave => "button-finish",
        Target::NotesFile => "checkbox-notes",
        Target::PhotosFile => "checkbox-photos",
        Target::AllFiles => "checkbox-all",
        Target::ResetFiles => "checkbox-reset",
        Target::SelectedFileCount => "checkbox-selected-count",
        Target::EditableSwitch => "switch-enabled",
        Target::LockedSwitch => "switch-locked",
        Target::SwitchCount => "switch-activation-count",
        Target::Express => "radio-express",
        Target::LockedPickup => "radio-pickup",
        Target::AutoUpdate => "settings-auto-update",
        Target::AutoUpdateStatus => "settings-auto-update-status",
        Target::SettingsReset => "settings-reset",
        Target::LogarithmicSlider => "slider-logarithmic",
        Target::SliderValue => "slider-current",
        Target::Day => "toggle-day",
        Target::Week => "toggle-week",
        Target::ToggleBold => "toggle-bold",
        Target::ToggleItalic => "toggle-italic",
        Target::CurrentPeriod => "toggle-current-period",
        Target::CurrentFormatting => "toggle-current-formatting",
        Target::ToolbarBold => "toolbar-bold",
        Target::ToolbarBoldStatus => "toolbar-bold-status",
        Target::FontChooser => "toolbar-font-trigger",
        Target::SerifFont => "toolbar-font-serif",
        Target::ToolbarFont => "toolbar-font",
        Target::FoodChooser => "combobox-food-trigger",
        Target::FoodQuery => "combobox-food-query",
        Target::Food => "combobox-food",
        Target::Broccoli => "combobox-food-broccoli",
        Target::Carrot => "combobox-food-carrot",
        Target::FruitChooser => "select-fruit-trigger",
        Target::FruitQuery => "select-fruit-query",
        Target::Pear => "select-fruit-pear",
        Target::Fruit => "select-fruit",
        Target::PrimaryExport => "dropdown-button-primary",
        Target::ExportMenu => "dropdown-button-open",
        Target::MoreExports => "dropdown-button-more",
        Target::Report => "dropdown-button-report",
        Target::ExportResult => "dropdown-button-result",
        Target::OpenMenu => "menu-open",
        Target::SearchCommand => "menu-search",
        Target::MenuResult => "menu-result",
        Target::OpenNativeMenu => "native-menu-open",
        Target::MoreNativeCommands => "native-menu-more",
        Target::LockedNativeCommand => "native-menu-locked",
        Target::NativeReport => "native-menu-report",
        Target::NativeMenuResult => "native-menu-result",
        Target::PlusHint => "kbd-plus",
        Target::MinusHint => "kbd-minus",
        Target::EscapeHint => "kbd-escape",
        Target::DateRange => "date-picker-range-open",
        Target::February29 => "date-picker-range-calendar-2028-02-29",
        Target::March3 => "date-picker-range-calendar-2028-03-03",
        Target::ConfirmRange => "date-picker-range-confirm",
        Target::DateResult => "date-picker-result",
        Target::RedAccent => "color-picker-accent-red",
        Target::AccentValue => "color-picker-accent-value",
        Target::Email => "form-email",
        Target::Bio => "form-bio",
        Target::Birthday => "form-birthday",
        Target::FormLabels => "form-labels",
        Target::Phone => "input-phone",
        Target::PhoneDigits => "input-phone-raw",
        Target::FormattedPhone => "input-phone-formatted",
        Target::QuantityIncrease => "number-input-quantity-increase",
        Target::NumberQuantity => "number-input-quantity",
        Target::OtpCode => "otp-input-code",
        Target::LockedOtpCode => "otp-input-locked",
        Target::OtpCount => "otp-input-entered",
        Target::QuestionnaireErrorExample => "questionnaire-error",
        Target::ReasonError => "questionnaire-profile-reason-error",
        Target::ProfileReason => "questionnaire-profile-reason",
        Target::ProfileSubmit => "questionnaire-profile-submit",
        Target::QuestionnaireResult => "questionnaire-result",
        Target::FourthStar => "rating-stars-4",
        Target::LockedThirdStar => "rating-locked-3",
        Target::LockedFifthStar => "rating-locked-5",
        Target::StartDictation => "speech-sample-start",
        Target::CancelDictation => "speech-sample-cancel",
        Target::Transcript => "speech-sample-transcript",
        Target::SecondStep => "stepper-second",
        Target::StepperAxis => "stepper-axis",
        Target::TextNotes => "textarea-notes",
        Target::Chat => "textarea-chat",
        Target::ChatCount => "textarea-chat-count",
        Target::AppointmentSeconds => "time-field-appointment-second",
        Target::TimeReset => "time-field-reset",
        Target::LockedSeconds => "time-field-locked-second",
        Target::ProductUpdates => "product-updates-switch",
        Target::AcceptedPreferences => "accepted-setting-changes",
        Target::CustomerName => "customer-name",
        Target::OrderQuantity => "order-quantity",
        Target::QuantityFeedback => "quantity-feedback",
        Target::OrderReceipt => "order-receipt",
        Target::AcceptedOrders => "accepted-order-count",
        Target::SectionTitle => "catalog-section-title",
        Target::RelatedProductUpdates => "related-product-updates",
        Target::ComponentCategory => "gallery-category",
        Target::SettingsCategory => "category-settings",
        Target::StoryCategory => "story-category",
        Target::FormsCategory => "story-category-forms",
    }
}

pub(crate) fn panel_name(panel: Panel) -> &'static str {
    match panel {
        Panel::InputGroup => "InputGroup",
        Panel::Command => "Command",
        Panel::Button => "Button",
        Panel::Checkbox => "Checkbox",
        Panel::Switch => "Switch",
        Panel::Radio => "Radio",
        Panel::Settings => "Settings",
        Panel::Slider => "Slider",
        Panel::Toggle => "Toggle",
        Panel::Toolbar => "Toolbar",
        Panel::Combobox => "Combobox",
        Panel::Select => "Select",
        Panel::DropdownButton => "DropdownButton",
        Panel::Menu => "Menu",
        Panel::NativeMenu => "NativeMenu",
        Panel::Kbd => "Kbd",
        Panel::DatePicker => "DatePicker",
        Panel::ColorPicker => "ColorPicker",
        Panel::Form => "Form",
        Panel::Input => "Input",
        Panel::NumberInput => "NumberInput",
        Panel::OtpInput => "OtpInput",
        Panel::Questionnaire => "Questionnaire",
        Panel::Rating => "Rating",
        Panel::Speech => "Speech",
        Panel::Stepper => "Stepper",
        Panel::Textarea => "Textarea",
        Panel::TimeField => "TimeField",
    }
}

pub(crate) fn preference_name(example: Preference) -> &'static str {
    match example {
        Preference::Editable => "product-updates",
        Preference::LockedOff => "locked-updates-off",
        Preference::LockedOn => "locked-updates-on",
    }
}

pub(crate) fn quantity_name(example: QuantityCase) -> &'static str {
    match example {
        QuantityCase::Range => "quantity-range",
        QuantityCase::Correction => "quantity-correction",
        QuantityCase::TrailingText => "quantity-trailing-text",
    }
}
