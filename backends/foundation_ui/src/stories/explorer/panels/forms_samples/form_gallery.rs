//! Render the Kit `Form` gallery using `foundation_ui::components::{Form, FormField, InputGroup, Textarea, Select, DatePicker, ColorSelect, Switch, Checkbox}`.

use chrono::Datelike;
use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{RenderPlatform, template_types::Html, typed_action_reference},
};

use super::{Site, Update, month_label, sample_actions, weekday_labels};
use crate::{
    components::{
        Button, Checkbox, CheckboxSize, Form, FormField, FormLabelPlacement, InputGroup, Switch,
        SwitchSize, TextInput, TextInputSize, Textarea,
        fields::{
            Calendar, CalendarDate, CalendarMonth, CalendarMonthSection, CalendarMonthStyle,
            ColorPickerPanelConfig, ColorPickerSize, ColorPickerTab, ColorSelect,
            ColorSelectOptions, RgbColor,
        },
        navigation::{Separator, SeparatorAxis},
        overlays::Popover,
        pickers::{Select, SelectActions, SelectOption, SelectSize, SelectState},
        visuals::Icon,
    },
    shared::ui_base::{CheckState, SwitchState},
    stories::explorer::document::{input_error, with_state},
};

const TITLES: [(&str, &str); 4] = [("mr", "Mr."), ("mrs", "Mrs."), ("ms", "Ms."), ("dr", "Dr.")];

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum FormSize {
    XSmall,
    Small,
    #[default]
    Medium,
    Large,
}

impl FormSize {
    const ALL: [Self; 4] = [Self::XSmall, Self::Small, Self::Medium, Self::Large];

    const fn key(self) -> &'static str {
        match self {
            Self::XSmall => "xsmall",
            Self::Small => "small",
            Self::Medium => "medium",
            Self::Large => "large",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::XSmall => "XSmall",
            Self::Small => "Small",
            Self::Medium => "Medium",
            Self::Large => "Large",
        }
    }

    const fn height_class(self) -> &'static str {
        match self {
            Self::XSmall => "kit-form-h-xs",
            Self::Small => "kit-form-h-sm",
            Self::Medium => "kit-form-h-md",
            Self::Large => "kit-form-h-lg",
        }
    }

    const fn input_size(self) -> TextInputSize {
        match self {
            Self::XSmall => TextInputSize::XSmall,
            Self::Small => TextInputSize::Small,
            Self::Medium => TextInputSize::Medium,
            Self::Large => TextInputSize::Large,
        }
    }

    const fn select_size(self) -> SelectSize {
        match self {
            Self::XSmall => SelectSize::XSmall,
            Self::Small => SelectSize::Small,
            Self::Medium => SelectSize::Medium,
            Self::Large => SelectSize::Large,
        }
    }

    const fn color_size(self) -> ColorPickerSize {
        match self {
            Self::XSmall => ColorPickerSize::XSmall,
            Self::Small => ColorPickerSize::Small,
            Self::Medium => ColorPickerSize::Medium,
            Self::Large => ColorPickerSize::Large,
        }
    }

    const fn switch_size(self) -> SwitchSize {
        match self {
            Self::XSmall => SwitchSize::XSmall,
            Self::Small => SwitchSize::Small,
            Self::Medium => SwitchSize::Medium,
            Self::Large => SwitchSize::Large,
        }
    }

    const fn checkbox_size(self) -> CheckboxSize {
        match self {
            Self::XSmall => CheckboxSize::XSmall,
            Self::Small => CheckboxSize::Small,
            Self::Medium => CheckboxSize::Medium,
            Self::Large => CheckboxSize::Large,
        }
    }

    fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|item| item.key() == key)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum OpenPopup {
    Size,
    Options,
    Birthday,
    Color,
}

#[derive(Debug)]
pub(in super::super) struct Gallery {
    size: FormSize,
    open_popup: Option<OpenPopup>,
    horizontal: bool,
    multiple_columns: bool,
    title_state: SelectState,
    name: String,
    email: String,
    bio: String,
    birthday: Option<CalendarDate>,
    birthday_month: Option<CalendarMonth>,
    subscribe_and_future: bool,
    color: ColorSelect,
    color_tab: ColorPickerTab,
}

impl Default for Gallery {
    fn default() -> Self {
        let initial_color = RgbColor::parse("#6366F1");
        Self {
            size: FormSize::Medium,
            open_popup: None,
            horizontal: false,
            multiple_columns: false,
            title_state: SelectState::with_selected("mr"),
            name: String::from("Jason Lee"),
            email: String::new(),
            bio: String::from("Hello 世界，this is GPUI component."),
            birthday: None,
            birthday_month: None,
            subscribe_and_future: false,
            color: ColorSelect::new(initial_color),
            color_tab: ColorPickerTab::Palette,
        }
    }
}

impl Gallery {
    pub(in super::super) fn reset(&mut self) {
        *self = Self::default();
    }

    fn toggle_popup(&mut self, popup: OpenPopup) {
        self.title_state.close();
        self.open_popup = (self.open_popup != Some(popup)).then_some(popup);
    }

    fn active_month(&self, ctx: &Ctx) -> CalendarMonth {
        if let Some(month) = self.birthday_month {
            return month;
        }
        let today = resolve_today(ctx)
            .unwrap_or_else(|_| CalendarDate::new(2026, 12, 16).expect("valid date"));
        CalendarMonth::from_date(today)
    }

    fn handle_tap(&mut self, command: &str, ctx: &Ctx) -> Result<Update, ErrorTrace<ActionError>> {
        if let Some(size_key) = command.strip_prefix("size:") {
            if size_key == "toggle" {
                self.toggle_popup(OpenPopup::Size);
                return Ok(Update::Replace);
            }
            let size =
                FormSize::from_key(size_key).ok_or_else(|| input_error("Choose a form size"))?;
            self.size = size;
            self.open_popup = None;
            return Ok(Update::Replace);
        }
        if let Some(rest) = command.strip_prefix("form-color-") {
            let clean = rest.strip_suffix("/dark").unwrap_or(rest);
            if let Some(hex) = clean.rsplit('-').next() {
                if let Some(rgb) = RgbColor::parse(hex) {
                    self.color.edit(&rgb.to_uppercase_hex());
                    self.color.confirm();
                    self.open_popup = None;
                    return Ok(Update::Replace);
                }
            }
        }
        match command {
            "options:toggle" => {
                self.toggle_popup(OpenPopup::Options);
                Ok(Update::Replace)
            }
            "birthday:toggle" => {
                self.toggle_popup(OpenPopup::Birthday);
                if self.open_popup == Some(OpenPopup::Birthday) && self.birthday_month.is_none() {
                    self.birthday_month = Some(self.active_month(ctx));
                }
                Ok(Update::Replace)
            }
            "birthday:prev" => {
                let current = self.active_month(ctx);
                if let Some(prev) = current.first_date().shift_months(-1) {
                    self.birthday_month = Some(CalendarMonth::from_date(prev));
                }
                Ok(Update::Replace)
            }
            "birthday:next" => {
                let current = self.active_month(ctx);
                if let Some(next) = current.first_date().shift_months(1) {
                    self.birthday_month = Some(CalendarMonth::from_date(next));
                }
                Ok(Update::Replace)
            }
            "color:palette" => {
                self.color_tab = ColorPickerTab::Palette;
                Ok(Update::Replace)
            }
            "color:hsla" => {
                self.color_tab = ColorPickerTab::Hsla;
                Ok(Update::Replace)
            }
            "reset" => {
                self.reset();
                Ok(Update::Replace)
            }
            _ => Err(input_error("Choose a Form gallery action")),
        }
    }

    pub(in super::super) fn render<const SERVER: bool>(&self, site: Site, ctx: &Ctx) -> Html {
        let action = action_ref::<SERVER>();
        if matches!(site, Site::Preview) {
            let email = TextInput::new("form-email", "Email")
                .with_placeholder("Enter text here...")
                .with_change(action)
                .render(self.email.clone());
            return foundation_ui_runtime::html! { <Stack>{email}</Stack> };
        }

        let toolbar = self.render_toolbar::<SERVER>(&action);
        let (name_node, email_node, bio_node) = self.render_text_fields::<SERVER>(&action);
        let (full_width_line, birthday_node, newsletter_node, color_node, future_node) =
            self.render_lower_fields::<SERVER>(&action, ctx);

        let form = Form::new("form-sample")
            .with_columns(if self.multiple_columns { 2 } else { 1 })
            .with_size(self.size.input_size())
            .with_utility_classes("kit-form-grid")
            .with_field(name_node)
            .with_field(email_node)
            .with_field(bio_node)
            .with_full_width_field(full_width_line)
            .with_field(birthday_node)
            .with_field(newsletter_node)
            .with_field(color_node)
            .with_field(future_node)
            .render();

        let divider = Separator::new("form-divider", SeparatorAxis::Horizontal, false)
            .with_utility_classes("kit-form-divider")
            .render(None);

        foundation_ui_runtime::html! {
            <Stack class="kit-form-page" spacing="0">
                {toolbar}
                {divider}
                {form}
            </Stack>
        }
    }

    fn placement(&self) -> (FormLabelPlacement, Option<u32>) {
        let placement = if self.horizontal {
            FormLabelPlacement::Horizontal
        } else {
            FormLabelPlacement::Above
        };
        let label_width = if self.horizontal {
            Some(if self.multiple_columns { 100 } else { 140 })
        } else {
            None
        };
        (placement, label_width)
    }

    fn wrap_field(&self, id: &'static str, label: &'static str, control: Html) -> Html {
        let (placement, label_width) = self.placement();
        let mut field = FormField::new(id, label)
            .with_label_placement(placement)
            .with_utility_classes("kit-form-field");
        if let Some(width) = label_width {
            field = field.with_label_width(width);
        }
        field.render(control)
    }

    fn render_text_fields<const SERVER: bool>(&self, action: &str) -> (Html, Html, Html) {
        let (placement, label_width) = self.placement();
        let size_cls = self.size.height_class();
        let title_select = Select::new(
            "form-title-select",
            "Mr.",
            SelectActions::single(action.to_owned()),
            TITLES
                .into_iter()
                .map(|(value, label)| SelectOption::new(value, label))
                .collect(),
        )
        .with_size(self.size.select_size())
        .with_trigger_width(60)
        .with_menu_width(110)
        .with_trigger_classes("kit-form-prefix-trigger", "kit-form-prefix-trigger")
        .with_action_state(SERVER)
        .render(&self.title_state, true);

        let mut name_input = TextInput::new("form-name", "Name")
            .with_size(self.size.input_size())
            .with_utility_classes("kit-form-name-input")
            .with_change(action.to_owned());
        if SERVER {
            name_input = name_input.with_action_state();
        }
        let name_group = InputGroup::new("form-name-group", name_input)
            .with_size(self.size.input_size())
            .with_utility_classes(format!("kit-ig-frame kit-form-field-frame {size_cls}"))
            .with_inline_start(title_select)
            .render_frame(self.name.clone(), true);
        let name_node = self.wrap_field("form-name-field", "Name", name_group);

        let mut email_input = TextInput::new("form-email", "Email")
            .with_placeholder("Enter text here...")
            .with_size(self.size.input_size())
            .with_utility_classes(format!("kit-form-input {size_cls}"))
            .with_change(action.to_owned());
        if SERVER {
            email_input = email_input.with_action_state();
        }
        let mut email_field = FormField::new("form-email-field", "Email")
            .with_required(true)
            .with_label_placement(placement)
            .with_utility_classes("kit-form-field");
        if let Some(width) = label_width {
            email_field = email_field.with_label_width(width);
        }
        let email_node = email_field.render(email_input.render(self.email.clone()));

        let mut bio_input = Textarea::new("form-bio", "Bio")
            .with_placeholder("Enter text here...")
            .with_auto_grow(5, 20)
            .with_size(self.size.input_size())
            .with_utility_classes("kit-form-bio")
            .with_change(action.to_owned());
        if SERVER {
            bio_input = bio_input.with_action_state();
        }
        let mut bio_field = FormField::new("form-bio-field", "Bio")
            .with_label_placement(placement)
            .with_helper("Use at most 100 words to describe yourself.")
            .with_utility_classes("kit-form-field");
        if let Some(width) = label_width {
            bio_field = bio_field.with_label_width(width);
        }
        let bio_node = bio_field.render(bio_input.render(self.bio.clone(), true));
        (name_node, email_node, bio_node)
    }

    fn render_lower_fields<const SERVER: bool>(
        &self,
        action: &str,
        ctx: &Ctx,
    ) -> (Html, Html, Html, Html, Html) {
        let (placement, label_width) = self.placement();
        let full_width_line = foundation_ui_runtime::html! {
            <Stack id="form-full-width-field" class="kit-form-full-width">
                <Text id="form-full-width-text" class="kit-form-plain-line">{"This is a full width form field."}</Text>
            </Stack>
        };

        let birthday_control = self.render_birthday::<SERVER>(action, ctx);
        let mut birthday_field =
            FormField::new("form-birthday-field", "Please select your birthday")
                .with_label_placement(placement)
                .with_helper("Select your birthday, we will send you a gift.")
                .with_utility_classes("kit-form-field-compact");
        if let Some(width) = label_width {
            birthday_field = birthday_field.with_label_width(width);
        }
        let birthday_node = birthday_field.render(birthday_control);

        let mut newsletter = Switch::new(
            "form-newsletter",
            "Subscribe our newsletter",
            action.to_owned(),
        )
        .with_size(self.size.switch_size())
        .without_label();
        if SERVER {
            newsletter = newsletter.with_action_state();
        }
        let newsletter_switch = newsletter.render(SwitchState {
            checked: self.subscribe_and_future,
            enabled: true,
        });
        let newsletter_row = foundation_ui_runtime::html! {
            <Stack id="form-newsletter-row" axis="horizontal" align="center" spacing="8" class="kit-form-choice-row">
                {newsletter_switch}
                <Text id="form-newsletter-label" class="kit-form-choice-label">{"Subscribe our newsletter"}</Text>
            </Stack>
        };
        let newsletter_node = self.render_unlabeled_choice("form-newsletter-field", newsletter_row);

        let color_node = self.wrap_field(
            "form-color-field",
            "Theme color",
            self.render_color::<SERVER>(action),
        );

        let mut future_box = Checkbox::new(
            "form-future-events",
            "Use this color for future events",
            action.to_owned(),
        )
        .with_size(self.size.checkbox_size())
        .with_visible_label()
        .with_utility_classes("kit-form-checkbox");
        if SERVER {
            future_box = future_box.with_action_state();
        }
        let future_row = future_box.render(
            if self.subscribe_and_future {
                CheckState::Checked
            } else {
                CheckState::Unchecked
            },
            true,
        );
        let future_node = self.render_unlabeled_choice("form-future-events-field", future_row);
        (
            full_width_line,
            birthday_node,
            newsletter_node,
            color_node,
            future_node,
        )
    }

    fn render_unlabeled_choice(&self, id: &'static str, row: Html) -> Html {
        if self.horizontal && !self.multiple_columns {
            FormField::new(id, "")
                .with_label_placement(FormLabelPlacement::Horizontal)
                .with_label_width(140)
                .with_utility_classes("kit-form-field")
                .render(row)
        } else {
            foundation_ui_runtime::html! {
                <Stack id={id} class="form-field kit-form-field">{row}</Stack>
            }
        }
    }

    fn render_toolbar<const SERVER: bool>(&self, action: &str) -> Html {
        let size_btn = make_button::<SERVER>(
            "form-size",
            &format!("Size: {}", self.size.label()),
            "size:toggle",
            "kit-otp-toolbar-btn joined-left",
            action,
        )
        .render(true);
        let options_btn = make_button::<SERVER>(
            "form-options",
            "Options",
            "options:toggle",
            "kit-otp-toolbar-btn kit-otp-options-btn joined-right",
            action,
        )
        .render(true);

        let size_menu = (self.open_popup == Some(OpenPopup::Size))
            .then(|| {
                let items = FormSize::ALL
                    .into_iter()
                    .map(|choice| {
                        make_button::<SERVER>(
                            &format!("form-size-{}", choice.key()),
                            choice.label(),
                            &format!("size:{}", choice.key()),
                            "menu-item",
                            action,
                        )
                        .with_selected(choice == self.size)
                        .render(true)
                    })
                    .collect::<Vec<_>>();
                let mut popup = Popover::new("form-size-menu", "Select size")
                    .with_anchor("form-size")
                    .with_utility_classes("kit-otp-popup");
                popup.open();
                popup.render(foundation_ui_runtime::html! {
                    <Stack width="126" spacing="2">{items}</Stack>
                })
            })
            .flatten();

        let options_menu = (self.open_popup == Some(OpenPopup::Options))
            .then(|| {
                let mut horiz =
                    Checkbox::new("form-option-horizontal", "Horizontal", action.to_owned())
                        .with_size(CheckboxSize::Small)
                        .with_visible_label()
                        .with_utility_classes("kit-otp-option-check");
                let mut cols =
                    Checkbox::new("form-option-columns", "Multiple columns", action.to_owned())
                        .with_size(CheckboxSize::Small)
                        .with_visible_label()
                        .with_utility_classes("kit-otp-option-check");
                if SERVER {
                    horiz = horiz.with_action_state();
                    cols = cols.with_action_state();
                }
                let horiz_node = horiz.render(
                    if self.horizontal {
                        CheckState::Checked
                    } else {
                        CheckState::Unchecked
                    },
                    true,
                );
                let cols_node = cols.render(
                    if self.multiple_columns {
                        CheckState::Checked
                    } else {
                        CheckState::Unchecked
                    },
                    true,
                );
                let mut popup = Popover::new("form-options-menu", "Options")
                    .with_anchor("form-options")
                    .with_utility_classes("kit-otp-popup");
                popup.open();
                popup.render(foundation_ui_runtime::html! {
                    <Stack width="156" spacing="6" class="kit-otp-options-panel">
                        {horiz_node}
                        {cols_node}
                    </Stack>
                })
            })
            .flatten();

        foundation_ui_runtime::html! {
            <Stack class="kit-form-toolbar" align="end">
                <Stack axis="horizontal" spacing="0" class="kit-otp-toolbar-group">
                    <Stack>{size_btn}{size_menu}</Stack>
                    <Stack>{options_btn}{options_menu}</Stack>
                </Stack>
            </Stack>
        }
    }

    fn render_birthday<const SERVER: bool>(&self, action: &str, ctx: &Ctx) -> Html {
        let label = self.birthday.map_or_else(
            || String::from("Select date"),
            |date| format!("{:04}/{:02}/{:02}", date.year(), date.month(), date.day()),
        );
        let text_class = if self.birthday.is_some() {
            "kit-form-picker-value"
        } else {
            "kit-form-picker-placeholder"
        };
        let mut cal_icon = Icon::new("form-birthday-icon", "Calendar")
            .with_utility_classes("icon-tint kit-form-picker-icon")
            .render("/explorer-media/calendar.svg");
        cal_icon.attributes.extend([
            ("width".into(), "16".into()),
            ("height".into(), "16".into()),
        ]);
        let face = foundation_ui_runtime::html! {
            <Stack axis="horizontal" align="center" class="kit-form-picker-face">
                <Text id="form-birthday-value" class={text_class}>{label.clone()}</Text>
                {cal_icon}
            </Stack>
        };
        let size_cls = self.size.height_class();
        let mut opener = Button::new("form-birthday-open", label, action.to_owned())
            .with_value("birthday:toggle")
            .with_utility_classes(format!("kit-form-picker-trigger {size_cls} center-face"));
        if SERVER {
            opener = opener.with_action_state();
        }
        let opener_node = opener.render_with_content(face, true);

        let popup = (self.open_popup == Some(OpenPopup::Birthday)).then(|| {
            let month = self.active_month(ctx);
            let month_name = month_label(month, ctx);
            let year_text = month.year().to_string();
            let prev = make_button::<SERVER>(
                "form-birthday-prev",
                "Previous month",
                "birthday:prev",
                "kit-calendar-trigger kit-calendar-arrow center-face",
                action,
            )
            .render_with_content(
                Icon::new("form-birthday-prev-icon", "Previous")
                    .with_utility_classes("icon-tint")
                    .render("/explorer-media/chevron-left.svg"),
                true,
            );
            let next = make_button::<SERVER>(
                "form-birthday-next",
                "Next month",
                "birthday:next",
                "kit-calendar-trigger kit-calendar-arrow center-face",
                action,
            )
            .render_with_content(
                Icon::new("form-birthday-next-icon", "Next")
                    .with_utility_classes("icon-tint")
                    .render("/explorer-media/chevron-right.svg"),
                true,
            );

            let mut calendar = Calendar::new(
                "form-birthday",
                "Birthday",
                action.to_owned(),
            );
            if let Some(selected) = self.birthday {
                calendar.select(selected);
            }
            let grid = calendar.render_month_grid_with(
                &weekday_labels(ctx),
                &[CalendarMonthSection::new(month, format!("{month_name} {year_text}"))],
                &CalendarMonthStyle::compact(),
                |title, day| format!("{title}, day {day}").into(),
            );
            // Prefix day values with `birthday:day:` or intercept date parse in handle!
            let mut pop = Popover::new("form-birthday-popup", "Birthday calendar")
                .with_anchor("form-birthday-open");
            pop.open();
            pop.render(foundation_ui_runtime::html! {
                <Stack width="280" spacing="8" class="kit-form-calendar-pop">
                    <Stack axis="horizontal" align="center" class="kit-calendar-nav">
                        {prev}
                        <Stack axis="horizontal" spacing="4">
                            <Text id="form-birthday-month-label" class="kit-calendar-title">{month_name.into_owned()}</Text>
                            <Text id="form-birthday-year-label" class="kit-calendar-title">{year_text}</Text>
                        </Stack>
                        {next}
                    </Stack>
                    {grid}
                </Stack>
            })
        }).flatten();

        foundation_ui_runtime::html! {
            <Stack class="kit-form-picker-wrap">
                {opener_node}
                {popup}
            </Stack>
        }
    }

    fn render_color<const SERVER: bool>(&self, action: &str) -> Html {
        let size_cls = self.size.height_class();
        let mut options = ColorSelectOptions {
            size: self.size.color_size(),
            attach_state: SERVER,
            ..ColorSelectOptions::default()
        };
        options.caret_asset = "/explorer-media/chevron-down.svg".into();
        let mut trigger =
            self.color
                .render_trigger("form-theme-color", action.to_owned(), &options);
        sample_actions::add_classes(&mut trigger, "kit-form-color-wrap");
        if let Some(button) = trigger.children.first_mut() {
            sample_actions::add_classes(button, &format!("kit-form-color-trigger {size_cls}"));
        }
        if let Some(face) = trigger.children.get_mut(1) {
            if let Some(value_node) = face.children.get_mut(1) {
                sample_actions::add_classes(value_node, "kit-form-color-value");
            }
        }

        let popup = (self.open_popup == Some(OpenPopup::Color))
            .then(|| {
                let palette_btn = make_button::<SERVER>(
                    "form-color-tab-palette",
                    "Palette",
                    "color:palette",
                    "picker-tab",
                    action,
                );
                let hsla_btn = make_button::<SERVER>(
                    "form-color-tab-hsla",
                    "HSLA",
                    "color:hsla",
                    "picker-tab",
                    action,
                );
                let config = ColorPickerPanelConfig::new(
                    "form-color",
                    action.to_owned(),
                    palette_btn,
                    hsla_btn,
                )
                .with_action_state(SERVER);
                self.color.render_popover(
                    "form-color-popup",
                    "Theme color",
                    "form-theme-color",
                    &config,
                    self.color_tab,
                    false,
                )
            })
            .flatten();

        foundation_ui_runtime::html! {
            <Stack class="kit-form-picker-wrap">
                {trigger}
                {popup}
            </Stack>
        }
    }
}

fn resolve_today(ctx: &Ctx) -> Result<CalendarDate, ErrorTrace<ActionError>> {
    if let Some(day) = ctx.get::<crate::stories::explorer::CalendarToday>() {
        return Ok(day.0);
    }
    let seconds = foundation_compact::time::unix_seconds(ctx.clock().wall_now());
    let local = chrono::DateTime::from_timestamp(seconds, 0)
        .ok_or_else(|| input_error("Calendar clock outside the supported range"))?;
    #[cfg(not(target_family = "wasm"))]
    let local = local.with_timezone(&chrono::Local);
    let year = u16::try_from(local.year()).map_err(|_| input_error("Invalid Calendar year"))?;
    CalendarDate::new(
        year,
        u8::try_from(local.month()).expect("Use a month"),
        u8::try_from(local.day()).expect("Use a day"),
    )
    .ok_or_else(|| input_error("Invalid Calendar date"))
}

fn make_button<const SERVER: bool>(
    id: &str,
    label: &str,
    value: &str,
    classes: &str,
    action: &str,
) -> Button {
    let btn = Button::new(id.to_owned(), label.to_owned(), action.to_owned())
        .with_value(value.to_owned())
        .with_utility_classes(classes.to_owned());
    if SERVER { btn.with_action_state() } else { btn }
}

struct LocalForm;
struct ServerForm;

#[foundation_ui_runtime::view_defaults(name = "explorer_form_action")]
impl RenderPlatform for LocalForm {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action updates the mounted document synchronously"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        handle::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerForm {
    type State = String;
    type Input = String;
    const NAME: &'static str = "explorer_form_action";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action updates the mounted document synchronously"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        handle::<true, _>(ctx, &event.state, &event)
    }
}

fn action_ref<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerForm, String>()
    } else {
        typed_action_reference::<LocalForm, String>()
    }
}

pub(in super::super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerForm)
    } else {
        actions.register(LocalForm)
    }
}

fn handle<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Form")?;
        if event.event_name == "tap" {
            handle_tap::<SERVER, _>(ctx, document, site, event)
        } else {
            handle_input::<SERVER, _>(ctx, document, site, event)
        }
    })?
}

fn handle_tap<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut crate::stories::explorer::document::Document,
    site: Site,
    event: &Interaction<T>,
) -> ActionResult {
    if site.owns(document, "form-theme-color", event) {
        document
            .panel_state
            .forms_samples
            .form
            .toggle_popup(OpenPopup::Color);
        return site.replace::<SERVER>(ctx, document, "Form");
    }
    if site.owns(document, "form-title-select-trigger", event) {
        let state = &mut document.panel_state.forms_samples.form;
        state.title_state.toggle();
        state.open_popup = None;
        return site.replace::<SERVER>(ctx, document, "Form");
    }
    if TITLES.iter().any(|(value, _)| *value == event.input_value)
        && site.owns(
            document,
            &format!("form-title-select-{}", event.input_value),
            event,
        )
    {
        document
            .panel_state
            .forms_samples
            .form
            .title_state
            .choose(event.input_value.clone());
        return site.replace::<SERVER>(ctx, document, "Form");
    }
    if let Ok(day) = event.input_value.parse::<CalendarDate>() {
        if site.owns(document, &format!("form-birthday-{day}"), event) {
            let state = &mut document.panel_state.forms_samples.form;
            state.birthday = Some(day);
            state.birthday_month = Some(CalendarMonth::from_date(day));
            state.open_popup = None;
            return site.replace::<SERVER>(ctx, document, "Form");
        }
    }
    let update = document
        .panel_state
        .forms_samples
        .form
        .handle_tap(&event.input_value, ctx.inner())?;
    match update {
        Update::Replace => site.replace::<SERVER>(ctx, document, "Form"),
        Update::Refresh(names) => site.refresh::<SERVER>(ctx, document, "Form", names),
        Update::None => Ok(()),
    }
}

fn handle_input<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut crate::stories::explorer::document::Document,
    site: Site,
    event: &Interaction<T>,
) -> ActionResult {
    if site.owns(document, "form-option-horizontal", event) && event.event_name == "change" {
        let state = &mut document.panel_state.forms_samples.form;
        state.horizontal = !state.horizontal;
        state.open_popup = None;
        return site.replace::<SERVER>(ctx, document, "Form");
    }
    if site.owns(document, "form-option-columns", event) && event.event_name == "change" {
        let state = &mut document.panel_state.forms_samples.form;
        state.multiple_columns = !state.multiple_columns;
        state.open_popup = None;
        return site.replace::<SERVER>(ctx, document, "Form");
    }
    if (site.owns(document, "form-newsletter", event)
        || site.owns(document, "form-future-events", event))
        && event.event_name == "change"
    {
        let state = &mut document.panel_state.forms_samples.form;
        state.subscribe_and_future = !state.subscribe_and_future;
        return site.replace::<SERVER>(ctx, document, "Form");
    }
    if site.owns(document, "form-color-hex", event) {
        let state = &mut document.panel_state.forms_samples.form;
        state.color.edit(&event.input_value);
        if event.event_name == "submit" && state.color.confirm() {
            state.open_popup = None;
            return site.replace::<SERVER>(ctx, document, "Form");
        }
        return Ok(());
    }
    if event.event_name == "change" {
        let field = ["form-name", "form-email", "form-bio"]
            .into_iter()
            .find(|id| site.owns(document, id, event));
        if let Some(id) = field {
            let state = &mut document.panel_state.forms_samples.form;
            match id {
                "form-name" => state.name.clone_from(&event.input_value),
                "form-email" => state.email.clone_from(&event.input_value),
                _ => state.bio.clone_from(&event.input_value),
            }
            return Ok(());
        }
    }

    Err(input_error("Use a named Form control"))
}
