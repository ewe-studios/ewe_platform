//! Keep the menu, current choice and reports in one gallery state.
use super::{
    change_action, countries::COUNTRIES, input_error, replace_sample_target, ActionResult, Context,
    Document, Html, Interaction, Site,
};

fn select_section(prefix: &str, title: &str, description: &str, body: Html) -> Html {
    let heading = format!("{prefix}-heading");
    let frame = format!("{prefix}-frame");
    let title = title.to_owned();
    let caption = (!description.is_empty()).then(|| {
        let id = format!("{prefix}-description");
        let text = description.to_owned();
        foundation_ui_runtime::html! {<Text id={id} class="select-description">{text}</Text>}
    });
    foundation_ui_runtime::html! {
       <Stack spacing="0">
          <Text id={heading} class="select-title">{title}</Text>
          {caption}
          <Stack id={frame} class="select-frame" align="center">{body}</Stack>
       </Stack>
    }
}
use crate::components::menus::{
    Menu, MenuCheckSide, MenuCommand, MenuEntry, MenuIcons, MenuPopupPlacement,
};
use crate::components::navigation::{Separator, SeparatorAxis};
use crate::components::pickers::{
    PickerPresentation, Select, SelectActions, SelectClearButton, SelectDismissButton, SelectGroup,
    SelectOption, SelectSize, SelectState,
};
use crate::components::{Button, TextInput};
use std::num::NonZeroU32;

type Rows = &'static [(&'static str, &'static str)];
const FRUITS: Rows = &[
    ("apple", "Apple"),
    ("orange", "Orange"),
    ("banana", "Banana"),
    ("grape", "Grape"),
    ("pineapple", "Pineapple"),
    (
        "watermelon",
        "Watermelon & This is a long long long long long long long long long title",
    ),
    ("avocado", "Avocado"),
];
const FRAMEWORKS: Rows = &[
    ("gpui", "GPUI"),
    ("iced", "Iced"),
    ("egui", "egui"),
    ("makepad", "Makepad"),
    ("slint", "Slint"),
    ("qt", "QT"),
    ("imgui", "ImGui"),
    ("cocoa", "Cocoa"),
    ("winui", "WinUI"),
];
const LANGUAGES: Rows = &[
    ("rust", "Rust"),
    ("go", "Go"),
    ("cpp", "C++"),
    ("javascript", "JavaScript"),
];
const REGIONS: Rows = &[
    ("cn", "CN"),
    ("us", "US"),
    ("hk", "HK"),
    ("jp", "JP"),
    ("kr", "KR"),
];
type DetailedRows = &'static [(&'static str, &'static str, Option<&'static str>)];
const SAVE_LOCATIONS: DetailedRows = &[
    ("ask", "Ask every time", None),
    ("computer", "This computer", Some("Documents/Exports")),
    ("server", "Home server", Some("38 GB used of 50 GB (76%)")),
    ("usb", "USB drive", Some("Not connected")),
];
const UPDATE_CHANNELS: DetailedRows = &[
    ("stable", "Stable", Some("Tested releases, once a month.")),
    (
        "beta",
        "Beta",
        Some("New features two weeks early, with fixes along the way."),
    ),
    (
        "nightly",
        "Nightly",
        Some("Last night's build. Expect rough edges, and back up your projects first."),
    ),
    ("pinned", "Pinned", Some("Stay on this version.")),
];
const VARIABLE_FIELDS: [(&str, &str, &str, DetailedRows); 2] = [
    (
        "var-select-location",
        "Variable item height",
        "Size each option to its own content.",
        SAVE_LOCATIONS,
    ),
    (
        "var-select-channel",
        "Variable item height with long text",
        "Text too long for the menu wraps, and its option grows.",
        UPDATE_CHANNELS,
    ),
];
const FIELDS: [(&str, &str, &str, Rows); 8] = [
    (
        "select-country",
        "Search and clear",
        "Search options and clear the value.",
        COUNTRIES,
    ),
    (
        "select-fruit",
        "Menu width",
        "Set trigger and menu widths independently.",
        FRUITS,
    ),
    (
        "select-locked",
        "Disabled",
        "Keep the selected value visible.",
        FRUITS,
    ),
    (
        "select-interface",
        "Title prefix",
        "Prefix the selected value.",
        FRAMEWORKS,
    ),
    (
        "select-compact",
        "Menu height",
        "Limit the popup height.",
        FRAMEWORKS,
    ),
    (
        "select-language",
        "Search",
        "Filter options from the popup.",
        LANGUAGES,
    ),
    ("select-empty", "Empty", "Render a custom empty state.", &[]),
    (
        "select-region",
        "Custom appearance",
        "Compose an appearance-free select with another control.",
        REGIONS,
    ),
];
const SIZES: [(&str, SelectSize); 4] = [
    ("select-size-extra-small", SelectSize::XSmall),
    ("select-size-small", SelectSize::Small),
    ("select-size-medium", SelectSize::Medium),
    ("select-size-large", SelectSize::Large),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuPopup {
    Size,
    Options,
}

#[derive(Debug)]
pub(super) struct Gallery {
    states: [SelectState; 8],
    variable_states: [SelectState; 2],
    menu_open: Option<MenuPopup>,
    phone: String,
    disabled: bool,
    native_mode: bool,
    size: SelectSize,
    sent: Option<String>,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            states: [
                SelectState::with_selected("AR"),
                SelectState::new(),
                SelectState::new(),
                SelectState::with_selected("gpui"),
                SelectState::with_selected("gpui"),
                SelectState::new(),
                SelectState::new(),
                SelectState::with_selected("cn"),
            ],
            variable_states: [
                SelectState::with_selected("ask"),
                SelectState::with_selected("stable"),
            ],
            menu_open: None,
            phone: String::new(),
            disabled: false,
            native_mode: false,
            size: SelectSize::Medium,
            sent: None,
        }
    }
}

fn trigger_button<const SERVER: bool>(
    name: &'static str,
    label: impl Into<String>,
    class: &'static str,
) -> Button {
    let button = Button::new(name, label.into(), change_action::<SERVER>())
        .with_value(name)
        .with_utility_classes(class);
    if SERVER {
        button.with_action_state()
    } else {
        button
    }
}

fn command<const SERVER: bool>(
    name: &'static str,
    label: impl Into<String>,
    enabled: bool,
) -> Html {
    let class = match name {
        "select-size" => "select-size-btn",
        "select-options" => "select-size-btn select-options-btn",
        "select-send" => "select-send-ghost",
        _ => "select-choice",
    };
    trigger_button::<SERVER>(name, label, class).render(enabled)
}

fn option(&(key, label): &(&'static str, &'static str), with_code: bool) -> SelectOption {
    let entry = SelectOption::new(key.to_ascii_lowercase(), label);
    if with_code {
        entry.with_trigger_label(format!("{label} ({key})"))
    } else {
        entry
    }
}

fn build_select<const SERVER: bool>(index: usize, size: SelectSize, native_mode: bool) -> Select {
    let (name, _, _, rows) = FIELDS[index];
    let actions = SelectActions::single(change_action::<SERVER>());
    let placeholder = match index {
        3 | 4 => "UI",
        5 => "Language",
        _ => "Please select",
    };
    let mut select = if index == 0 {
        let mut select = Select::new(name, placeholder, actions, Vec::new());
        for group in rows.chunk_by(|a, b| a.1.chars().next() == b.1.chars().next()) {
            let initial = group[0]
                .1
                .chars()
                .next()
                .expect("Country names have initials")
                .to_string();
            select = select.with_group(SelectGroup::new(
                format!("group-{initial}"),
                initial,
                group.iter().map(|row| option(row, true)).collect(),
            ));
        }
        select
            .with_plain_trigger_when_selected(true)
            .with_clear_trigger_width(280)
            .with_clear_button(
                SelectClearButton::new(
                    "select-clear-country",
                    "Clear",
                    "/explorer-media/close.svg",
                )
                .with_class("input-gallery-clear select-clear-inside"),
            )
    } else {
        Select::new(
            name,
            placeholder,
            actions,
            rows.iter().map(|row| option(row, false)).collect(),
        )
    };

    let height = match index {
        1 => 228,
        4 | 6 => 96,
        5 => 136,
        7 => 168,
        _ => 240,
    };
    select = select
        .with_size(size)
        .with_presentation(if native_mode {
            PickerPresentation::Native
        } else {
            PickerPresentation::BuiltIn
        })
        .with_searchable(matches!(index, 0 | 1 | 5))
        .with_search_placeholder("Search…")
        .with_results_panel(NonZeroU32::new(height).expect("Menu height is positive"))
        .with_empty_label("No Data")
        .with_menu_width(match index {
            1 => 400,
            7 => 140,
            _ => 280,
        })
        .with_trigger_width(if index == 7 { 80 } else { 280 })
        .with_label_width(if index == 7 { 36 } else { 234 })
        .with_max_title_chars(34)
        .with_dismiss_button(SelectDismissButton::new(
            "select-dismiss",
            "Close",
            "select-dismiss",
        ))
        .with_action_state(SERVER);

    if index == 1 {
        select = select
            .with_option_width(392)
            .with_trigger_icon("/explorer-media/select-search.svg", "Search");
    }
    if index == 7 {
        select = select
            .with_trigger_classes("select-appearance-none", "select-appearance-none-disabled");
    }
    if matches!(index, 3 | 4) {
        select = select.with_title_prefix("UI: ");
    } else if index == 5 {
        select = select.with_title_prefix("Language: ");
    }
    select
}

fn build_variable_select<const SERVER: bool>(
    index: usize,
    size: SelectSize,
    native_mode: bool,
) -> Select {
    let (name, _, _, rows) = VARIABLE_FIELDS[index];
    let actions = SelectActions::single(change_action::<SERVER>());
    let options = rows
        .iter()
        .map(|&(key, label, detail)| {
            let entry = SelectOption::new(key, label);
            match detail {
                Some(description) => entry.with_description(description),
                None => entry,
            }
        })
        .collect();
    Select::new(name, "Please select", actions, options)
        .with_size(size)
        .with_presentation(if native_mode {
            PickerPresentation::Native
        } else {
            PickerPresentation::BuiltIn
        })
        .with_variable_item_height(true)
        .with_results_panel(NonZeroU32::new(220).expect("Menu height is positive"))
        .with_menu_width(280)
        .with_trigger_width(280)
        .with_label_width(234)
        .with_max_title_chars(34)
        .with_dismiss_button(SelectDismissButton::new(
            "select-dismiss",
            "Close",
            "select-dismiss",
        ))
        .with_action_state(SERVER)
}

impl Gallery {
    fn enabled(&self, index: usize) -> bool {
        index == 7 || (index != 2 && !self.disabled)
    }

    fn label(&self, index: usize) -> Option<&'static str> {
        let selected = self.states[index].selected()?;
        FIELDS[index]
            .3
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(selected))
            .map(|&(_, label)| label)
    }

    fn close_all(&mut self) {
        self.menu_open = None;
        for state in &mut self.states {
            state.close();
        }
        for state in &mut self.variable_states {
            state.close();
        }
    }

    fn variable_example<const SERVER: bool>(&self, index: usize) -> Html {
        let (prefix, title, caption, _) = VARIABLE_FIELDS[index];
        let mut select = build_variable_select::<SERVER>(index, self.size, self.native_mode);
        let enabled_class = if self.variable_states[index].selected().is_none() {
            "select-choice select-choice-placeholder"
        } else {
            "select-choice"
        };
        select = select.with_trigger_classes(enabled_class, "select-choice select-choice-muted");
        let control = select.render(&self.variable_states[index], !self.disabled);
        select_section(prefix, title, caption, control)
    }

    fn example<const SERVER: bool>(&self, index: usize) -> Html {
        let (prefix, title, caption, _) = FIELDS[index];
        let mut select = build_select::<SERVER>(index, self.size, self.native_mode);
        if index != 7 {
            let enabled_class = if self.states[index].selected().is_none() {
                "select-choice select-choice-placeholder"
            } else {
                "select-choice"
            };
            select =
                select.with_trigger_classes(enabled_class, "select-choice select-choice-muted");
        }
        let control = select.render(&self.states[index], self.enabled(index));
        let body = match index {
            7 => {
                let divider =
                    Separator::new("select-region-separator", SeparatorAxis::Vertical, false)
                        .with_utility_classes("select-region-separator")
                        .render(None);
                let mut phone = TextInput::new("select-phone", "Your phone number")
                    .with_placeholder("Your phone number")
                    .with_change(change_action::<SERVER>())
                    .with_utility_classes("input-gallery-phone select-phone-grow");
                if SERVER {
                    phone = phone.with_action_state();
                }
                let phone = phone.render(self.phone.clone());
                let send = command::<SERVER>("select-send", "Send", true);
                let receipt = self.sent.clone().map(
                    |text| foundation_ui_runtime::html! {<Text id="select-sent">{text}</Text>},
                );
                foundation_ui_runtime::html! {
                    <Stack>
                        <Stack axis="horizontal" align="center" class="input-gallery-region">{control}{divider}{phone}{send}</Stack>
                        {receipt}
                    </Stack>
                }
            }
            _ => control,
        };
        select_section(prefix, title, caption, body)
    }

    fn reports(&self) -> Html {
        let country = format!("Country: {:?}", self.states[0].selected());
        let fruit = format!("fruit: {:?}", self.label(1));
        let interface = format!("UI: {:?}", self.label(3));
        let language = format!("Language: {:?}", self.label(5));
        let body = foundation_ui_runtime::html! {
            <Stack class="input-gallery-lines">
                <Text id="select-country-summary">{country}</Text>
                <Text id="select-fruit-summary">{fruit}</Text>
                <Text id="select-interface-summary">{interface}</Text>
                <Text id="select-language-summary">{language}</Text>
                <Text id="select-other-text">{"This is other text."}</Text>
            </Stack>
        };
        select_section(
            "select-values",
            "Values",
            "Read selected values from state.",
            body,
        )
    }

    pub(super) fn render<const SERVER: bool>(&self) -> Html {
        let size_trigger = trigger_button::<SERVER>(
            "select-size",
            format!("Size: {}", self.size.label()),
            "select-size-btn",
        );
        let size_entries = SIZES
            .map(|(id, option)| {
                let mut cmd = MenuCommand::radio(
                    id,
                    option.label(),
                    change_action::<SERVER>(),
                    id,
                    self.size == option,
                );
                if SERVER {
                    cmd = cmd.with_action_state();
                }
                MenuEntry::Command(cmd)
            })
            .to_vec();
        let size = Menu::new("select-size-wrap", "Size", size_trigger, size_entries)
            .with_rich_items(true)
            .with_check_side(MenuCheckSide::Left)
            .with_icons(MenuIcons::from_root("/explorer-media"))
            .with_popup_id("select-size-menu")
            .with_popup_anchor("select-size")
            .with_popup_placement(MenuPopupPlacement::Dropdown)
            .with_popup_classes("kit-menu-popup kit-alert-menu")
            .render(self.menu_open == Some(MenuPopup::Size));

        let options_trigger = trigger_button::<SERVER>(
            "select-options",
            "Options",
            "select-size-btn select-options-btn",
        );
        let mut disabled_cmd = MenuCommand::checkbox(
            "select-disabled",
            "Disabled",
            change_action::<SERVER>(),
            "select-disabled",
            self.disabled,
        );
        let mut native_cmd = MenuCommand::checkbox(
            "select-native-mode",
            "Native dropdown",
            change_action::<SERVER>(),
            "select-native-mode",
            self.native_mode,
        );
        if SERVER {
            disabled_cmd = disabled_cmd.with_action_state();
            native_cmd = native_cmd.with_action_state();
        }
        let options = Menu::new(
            "select-options-wrap",
            "Options",
            options_trigger,
            vec![
                MenuEntry::Command(disabled_cmd),
                MenuEntry::Separator,
                MenuEntry::Command(native_cmd),
            ],
        )
        .with_rich_items(true)
        .with_check_side(MenuCheckSide::Left)
        .with_icons(MenuIcons::from_root("/explorer-media"))
        .with_popup_id("select-options-menu")
        .with_popup_anchor("select-options")
        .with_popup_placement(MenuPopupPlacement::Dropdown)
        .with_popup_classes("kit-menu-popup kit-alert-menu")
        .render(self.menu_open == Some(MenuPopup::Options));

        let mut fields = Vec::with_capacity(FIELDS.len() + VARIABLE_FIELDS.len());
        for i in 0..FIELDS.len() {
            fields.push(self.example::<SERVER>(i));
            if i == 4 {
                fields.push(self.variable_example::<SERVER>(0));
                fields.push(self.variable_example::<SERVER>(1));
            }
        }
        let reports = self.reports();
        foundation_ui_runtime::html! {
            <Stack spacing="15">
                <Stack id="select-toolbar" align="end" class="input-gallery-toolbar"><Stack axis="horizontal">{size}{options}</Stack></Stack>
                <Stack spacing="39">{fields}{reports}</Stack>
            </Stack>
        }
    }

    fn activate(&mut self, target: &str) -> bool {
        let previous_menu = self.menu_open;
        let any_field_open = self.states.iter().any(SelectState::is_open)
            || self.variable_states.iter().any(SelectState::is_open);
        let mut next_menu = None;
        match target {
            "select-dismiss" if any_field_open => {}
            "select-size" => {
                next_menu = (previous_menu != Some(MenuPopup::Size)).then_some(MenuPopup::Size);
            }
            "select-options" => {
                next_menu =
                    (previous_menu != Some(MenuPopup::Options)).then_some(MenuPopup::Options);
            }
            "select-disabled" if previous_menu == Some(MenuPopup::Options) => {
                self.disabled = !self.disabled;
            }
            "select-native-mode" if previous_menu == Some(MenuPopup::Options) => {
                self.native_mode = !self.native_mode;
            }
            "select-clear-country" if !self.disabled => {
                self.states[0].clear();
            }
            "select-send" => {
                let prefix = build_select::<false>(7, self.size, self.native_mode)
                    .formatted_title(self.states[7].selected());
                self.sent = Some(format!("{prefix} {}", self.phone));
            }
            _ if previous_menu == Some(MenuPopup::Size) => {
                let Some(&(_, size)) = SIZES.iter().find(|(id, _)| *id == target) else {
                    return false;
                };
                self.size = size;
            }
            _ => return false,
        }
        self.close_all();
        self.menu_open = next_menu;
        true
    }
}

pub(super) fn change<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    event: &Interaction<T>,
) -> ActionResult {
    let site = Site::for_panel(document, "Select")?;
    let owns = |id: &str| site.owns(document, id, event);
    let input = event.input_value.as_str();
    if matches!(event.event_name.as_str(), "change" | "input") && owns("select-phone") {
        input.clone_into(&mut document.panel_state.settings_samples.select.phone);
        return Ok(());
    }
    for (index, (name, _, _, rows)) in FIELDS.iter().enumerate() {
        let current = &document.panel_state.settings_samples.select;
        if !current.enabled(index) {
            continue;
        }
        let open = current.states[index].is_open();
        if matches!(event.event_name.as_str(), "tap" | "click") && owns(&format!("{name}-trigger"))
        {
            let state = &mut document.panel_state.settings_samples.select;
            state.close_all();
            if !open {
                state.states[index].open();
            }
            return site.replace::<SERVER>(ctx, document, "Select");
        }
        if !open {
            continue;
        }
        if matches!(event.event_name.as_str(), "change" | "input") && owns(&format!("{name}-query"))
        {
            document.panel_state.settings_samples.select.states[index].set_query(input);
            return replace_sample_target::<SERVER>(
                ctx,
                document,
                "Select",
                site,
                &format!("{name}-results"),
            );
        }
        if matches!(event.event_name.as_str(), "tap" | "click" | "change")
            && owns(&format!("{name}-{input}"))
        {
            let query = current.states[index].query();
            let select = build_select::<SERVER>(index, current.size, current.native_mode);
            if !select.matches_query(input, query) {
                return Err(input_error("Choose a visible option"));
            }
            let &(key, _) = rows
                .iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(input))
                .ok_or_else(|| input_error("Choose a visible option"))?;
            let state = &mut document.panel_state.settings_samples.select;
            state.states[index].choose(key);
            return site.replace::<SERVER>(ctx, document, "Select");
        }
    }
    for (index, (name, _, _, rows)) in VARIABLE_FIELDS.iter().enumerate() {
        let current = &document.panel_state.settings_samples.select;
        if current.disabled {
            continue;
        }
        let open = current.variable_states[index].is_open();
        if matches!(event.event_name.as_str(), "tap" | "click") && owns(&format!("{name}-trigger"))
        {
            let state = &mut document.panel_state.settings_samples.select;
            state.close_all();
            if !open {
                state.variable_states[index].open();
            }
            return site.replace::<SERVER>(ctx, document, "Select");
        }
        if !open {
            continue;
        }
        if matches!(event.event_name.as_str(), "tap" | "click" | "change")
            && owns(&format!("{name}-{input}"))
        {
            let &(key, _, _) = rows
                .iter()
                .find(|(key, _, _)| key.eq_ignore_ascii_case(input))
                .ok_or_else(|| input_error("Choose a visible option"))?;
            let state = &mut document.panel_state.settings_samples.select;
            state.variable_states[index].choose(key);
            return site.replace::<SERVER>(ctx, document, "Select");
        }
    }
    if matches!(event.event_name.as_str(), "tap" | "click")
        && owns(input)
        && document.panel_state.settings_samples.select.activate(input)
    {
        return site.replace::<SERVER>(ctx, document, "Select");
    }
    Err(input_error("Activate an enabled Select control"))
}

pub(super) fn owns<T>(document: &Document, event: &Interaction<T>) -> bool {
    let Ok(site) = Site::for_panel(document, "Select") else {
        return false;
    };
    let named = |id: &str| site.owns(document, id, event);
    named("select-phone")
        || (event.input_value.starts_with("select-") && named(event.input_value.as_str()))
        || FIELDS.iter().any(|(base, _, _, _)| {
            named(&format!("{base}-trigger"))
                || named(&format!("{base}-query"))
                || named(&format!("{base}-{}", event.input_value))
        })
        || VARIABLE_FIELDS.iter().any(|(base, _, _, _)| {
            named(&format!("{base}-trigger")) || named(&format!("{base}-{}", event.input_value))
        })
}
