//! Demonstrate named choice, menu, and formatting controls.

mod combobox;
mod command;
mod countries;
mod dropdown;
mod menu;
mod native_menu;
mod select;
mod settings_gallery;
mod sliders;
mod toolbar;

use std::{borrow::Cow, collections::BTreeMap, num::NonZeroU32};

use crate::{
    components::{
        menus::{DropdownButton, Menu, MenuCommand, MenuEntry, MenuPopupPlacement, NativeMenu},
        ChoiceActions, ChoiceGroup, ChoiceOption, ChoicePicker, Radio, RadioGroup, RadioSize,
        Switch, Toggle, ToggleSize, ToggleVariant,
    },
    shared::ui_base::SwitchState,
};
use foundation_context::Ctx;
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};
use foundation_ui_wire::MountSurface;

use crate::stories::explorer::{
    catalog::replace_sample_target,
    document::{input_error, with_state, Document},
};

use super::{
    sample_actions::{self, Family, Update},
    Category, Panel, Site,
};

#[derive(Debug, Default)]
struct Picker {
    open: bool,
    query: String,
    selected: Option<String>,
}

#[derive(Debug, Default)]
struct MenuSample {
    open: bool,
    nested: bool,
    result: Option<String>,
}

#[derive(Debug, Default)]
pub(super) struct State {
    picker: BTreeMap<&'static str, Picker>,
    menu: BTreeMap<&'static str, MenuSample>,
    gallery_menu: Box<menu::Gallery>,
    radio: RadioSample,
    slider: Box<sliders::Examples>,
    select: Box<select::Gallery>,
    combobox: Box<combobox::Gallery>,
    command: Box<command::Gallery>,
    dropdown: Box<dropdown::Gallery>,
    native_menu: Box<native_menu::Gallery>,
    settings_gallery: Box<settings_gallery::Gallery>,
    auto_update: bool,
    toggle: ToggleSample,
    toolbar: Box<toolbar::Gallery>,
}

fn picker_prefix(key: &str) -> &'static str {
    match key {
        "Combobox" => "combobox-food",
        "Command" => "command-stock",
        _ => unreachable!("Use a registered picker"),
    }
}

fn options(key: &str) -> &'static [(&'static str, &'static str, bool)] {
    match key {
        "Combobox" => &[("carrot", "Carrot", true), ("broccoli", "Broccoli", false)],
        "Command" => &[
            ("aapl", "AAPL – Apple", true),
            ("msft", "MSFT – Microsoft", true),
        ],
        _ => &[],
    }
}

fn render_picker<const SERVER: bool>(key: &'static str, state: &State) -> Html {
    let prefix = picker_prefix(key);
    let action = change_action::<SERVER>();
    let actions = ChoiceActions::new(action.clone(), action.clone(), action);
    let choices = options(key)
        .iter()
        .map(|&(value, label, enabled)| ChoiceOption::new(value, label, enabled))
        .collect::<Vec<_>>();
    let control = match key {
        "Combobox" => ChoicePicker::combobox(prefix, "Choose a vegetable", actions, vec![])
            .with_group(ChoiceGroup::new("vegetables", "Vegetables", choices))
            .with_results_panel(NonZeroU32::new(96).unwrap(), "No vegetables found"),
        "Command" => ChoicePicker::command(prefix, "Search stocks", actions, choices)
            .with_results_panel(NonZeroU32::new(320).unwrap(), "No stocks found"),
        _ => ChoicePicker::select(prefix, "Choose a font", actions, choices)
            .with_results_panel(NonZeroU32::new(96).unwrap(), "No fonts found"),
    };
    let picker = state.picker.get(key);
    control.render(
        picker.and_then(|value| value.selected.as_deref()),
        picker.is_some_and(|value| value.open),
        picker.map_or("", |value| value.query.as_str()),
        true,
    )
}

struct Commands;

impl Family for Commands {
    const ACTION: &'static str = "explorer_settings_command";
    fn change(
        doc: &mut Document,
        key: &str,
        command: &str,
    ) -> Result<Update, foundation_errstacks::ErrorTrace<foundation_ui_runtime::action::ActionError>>
    {
        let state = &mut doc.panel_state.settings_samples;
        match (key, command) {
            ("Settings", "reset") => state.auto_update = false,
            ("Select", "reset") => *state.select = select::Gallery::default(),
            ("Combobox" | "Command", "reset") => {
                state.picker.remove(key);
            }
            ("Radio", "reset") => state.radio = RadioSample::default(),
            ("Radio", "size") => state.radio.menu = !state.radio.menu,
            ("Radio", command) => {
                let (_, _, size) = RADIO_SIZES
                    .iter()
                    .find(|(id, _, _)| *id == command)
                    .ok_or_else(|| input_error("Choose a radio size"))?;
                state.radio.size = *size;
                state.radio.menu = false;
            }
            ("Slider", "reset") => *state.slider = sliders::Examples::default(),
            ("Slider", "options") => state.slider.options = !state.slider.options,
            ("Slider", "disabled") if state.slider.options => {
                state.slider.disabled = !state.slider.disabled;
                state.slider.options = false;
            }
            ("Toggle", "reset") => state.toggle = ToggleSample::default(),
            ("Toggle", "size") => state.toggle.menu = !state.toggle.menu,
            ("Toggle", command) => {
                let (_, _, class) = TOGGLE_SIZES
                    .iter()
                    .find(|(id, _, _)| *id == command)
                    .ok_or_else(|| input_error("Choose a toggle size"))?;
                state.toggle.size = class;
                state.toggle.menu = false;
            }
            ("Toolbar", "reset") => {
                *state.toolbar = toolbar::Gallery::default();
            }
            ("Menu", command)
                if !matches!(
                    command,
                    "open" | "more" | "search" | "report" | "reset" | "locked"
                ) =>
            {
                return state.gallery_menu.change(command);
            }
            ("Menu" | "NativeMenu" | "DropdownButton", action) => {
                let menu = state.menu.entry(menu_key(key)?).or_default();
                match action {
                    "open" => {
                        menu.open = !menu.open;
                        menu.nested = false;
                    }
                    "more" => menu.nested = !menu.nested,
                    "primary" if key == "DropdownButton" => {
                        menu.result = Some("Default export".into());
                    }
                    "search" | "report" => {
                        menu.result = Some(
                            if action == "search" {
                                "Search opened"
                            } else {
                                "Report exported"
                            }
                            .into(),
                        );
                        menu.open = false;
                        menu.nested = false;
                    }
                    "reset" => *menu = MenuSample::default(),
                    _ => return Err(input_error("Choose an enabled menu command")),
                }
            }
            _ => return Err(input_error("Choose a named settings command")),
        }
        Ok(Update::Replace)
    }
}

fn menu_key(
    key: &str,
) -> Result<
    &'static str,
    foundation_errstacks::ErrorTrace<foundation_ui_runtime::action::ActionError>,
> {
    match key {
        "Menu" => Ok("Menu"),
        "NativeMenu" => Ok("NativeMenu"),
        "DropdownButton" => Ok("DropdownButton"),
        _ => Err(input_error("Open a registered menu")),
    }
}

fn render_menu<const SERVER: bool>(key: &'static str, state: &State) -> Html {
    let name = |command| sample_actions::name(key, command);
    let button = |command, label| sample_actions::button::<SERVER, Commands>(key, command, label);
    let item = |command, label, enabled| {
        MenuEntry::Command(
            MenuCommand::new(
                name(command),
                label,
                sample_actions::action::<SERVER, Commands>(),
                sample_actions::value(key, command),
            )
            .with_enabled(enabled),
        )
    };
    let current = state.menu.get(key);
    let nested = Menu::new(
        name("submenu"),
        "More commands",
        button("more", "More commands"),
        vec![
            item("report", "Export report", true),
            item("locked", "Locked command", false),
        ],
    );
    let menu = Menu::new(
        name("items"),
        "Available commands",
        button("open", "Open menu"),
        vec![
            item("search", "Search", true),
            MenuEntry::Separator,
            MenuEntry::Submenu(nested, current.is_some_and(|state| state.nested)),
        ],
    );
    let open = current.is_some_and(|state| state.open);
    let content = match key {
        "DropdownButton" => {
            DropdownButton::new(name("split"), button("primary", "Export"), menu).render(open)
        }
        "NativeMenu" => NativeMenu::new(menu).render(open),
        _ => menu.render(open),
    };
    let result = current
        .and_then(|state| state.result.as_deref())
        .unwrap_or("No command yet")
        .to_owned();
    let reset = button("reset", "Reset example").render(true);
    let result_name = name("result");
    foundation_ui_runtime::html! { <Stack>{content}<Text id={result_name}>{result}</Text>{reset}</Stack> }
}

#[derive(Debug)]
struct RadioSample {
    delivery: &'static str,
    billing: &'static str,
    size: RadioSize,
    menu: bool,
}

impl Default for RadioSample {
    fn default() -> Self {
        Self {
            delivery: "standard",
            billing: "yearly",
            size: RadioSize::Medium,
            menu: false,
        }
    }
}

const RADIO_SIZES: [(&str, &str, RadioSize); 4] = [
    ("size-xsmall", "XSmall", RadioSize::XSmall),
    ("size-small", "Small", RadioSize::Small),
    ("size-medium", "Medium", RadioSize::Medium),
    ("size-large", "Large", RadioSize::Large),
];

fn settings_section(id: &str, title: &str, description: &str, body: Html) -> Html {
    let heading = format!("{id}-heading");
    let caption = format!("{id}-description");
    let frame = format!("{id}-frame");
    let title = title.to_owned();
    let description = description.to_owned();
    foundation_ui_runtime::html! {
        <Stack class="kit-combo-section" spacing="0">
            <Text id={heading} class="kit-combo-heading">{title}</Text>
            <Text id={caption} class="kit-combo-description">{description}</Text>
            <Stack id={frame} class="kit-combo-frame" align="center">
                {body}
            </Stack>
        </Stack>
    }
}

#[allow(clippy::too_many_lines)]
fn render_radio<const SERVER: bool>(state: &RadioSample, site: Site) -> Html {
    let option = |name: &'static str, label: &'static str, value: &'static str| {
        let radio = Radio::new(name, label, value, change_action::<SERVER>())
            .with_size(state.size)
            .with_property_updates()
            .with_utility_classes("kit-radio-option");
        if SERVER {
            radio.with_action_state()
        } else {
            radio
        }
    };
    let preview = matches!(site, Site::Preview);
    let mut delivery = RadioGroup::new("radio-delivery", "Delivery");
    for (name, label, value, description) in [
        (
            "radio-standard",
            "Standard delivery",
            "standard",
            "Arrives in 3–5 business days.",
        ),
        (
            "radio-express",
            "Express delivery",
            "express",
            "Arrives the next business day.",
        ),
        (
            "radio-pickup",
            "Store pickup",
            "pickup",
            "Unavailable for this order.",
        ),
    ] {
        let mut radio = option(name, label, value);
        if !preview {
            radio = radio.with_description(description);
        }
        delivery = delivery.with_option(radio, value != "pickup");
    }
    let mut delivery = delivery.render(state.delivery, true);
    if preview {
        return delivery;
    }
    if let Some((_, classes)) = delivery
        .attributes
        .iter_mut()
        .find(|(key, _)| key.name() == Some("class"))
    {
        *classes = format!("{classes} kit-radio-delivery-col").into();
    } else {
        delivery
            .attributes
            .push(("class".into(), "kit-radio-delivery-col".into()));
    }
    let mut billing = RadioGroup::new("radio-billing", "Billing cycle")
        .with_option(option("radio-monthly", "Monthly", "monthly"), true)
        .with_option(option("radio-yearly", "Yearly", "yearly"), true)
        .with_option(option("radio-lifetime", "Lifetime", "lifetime"), true)
        .render(state.billing, false);
    if let Some((_, classes)) = billing
        .attributes
        .iter_mut()
        .find(|(key, _)| key.name() == Some("class"))
    {
        *classes = format!("{classes} kit-radio-billing-row").into();
    } else {
        billing
            .attributes
            .push(("class".into(), "kit-radio-billing-row".into()));
    }

    let current_size = RADIO_SIZES
        .iter()
        .find(|(_, _, sz)| *sz == state.size)
        .map_or("Medium", |(_, label, _)| *label);
    let size_trigger = sample_actions::button::<SERVER, Commands>(
        "Radio",
        "size",
        format!("Size: {current_size}"),
    )
    .with_utility_classes("kit-alert-trigger");
    let size_entries = RADIO_SIZES
        .into_iter()
        .map(|(command, label, size)| {
            let mut item = MenuCommand::new(
                sample_actions::name("Radio", command),
                label,
                sample_actions::action::<SERVER, Commands>(),
                sample_actions::value("Radio", command),
            )
            .with_checked(state.size == size)
            .with_utility_classes("kit-alert-choice");
            if SERVER {
                item = item.with_action_state();
            }
            MenuEntry::Command(item)
        })
        .collect();
    let size_menu = Menu::new("radio-size-menu", "Size", size_trigger, size_entries)
        .with_popup_id("radio-size-choices")
        .with_popup_anchor("radio-size")
        .with_popup_placement(MenuPopupPlacement::Dropdown)
        .with_popup_classes("kit-alert-menu popup-top-right popup-gap-4")
        .render(state.menu);

    let delivery_sec = settings_section(
        "radio-delivery-sec",
        "Delivery",
        "Choose one option from a clearly described set.",
        foundation_ui_runtime::html! {
            <Stack class="kit-radio-card" spacing="12">{delivery}</Stack>
        },
    );
    let billing_sec = settings_section(
        "radio-billing-sec",
        "Billing cycle",
        "Horizontal groups work for short, related choices.",
        foundation_ui_runtime::html! {
            <Stack class="kit-radio-card kit-radio-row-between">{billing}</Stack>
        },
    );

    let reset = sample_actions::button::<SERVER, Commands>("Radio", "reset", "Reset example")
        .with_utility_classes("kit-alert-trigger")
        .render(true);

    foundation_ui_runtime::html! {
        <Stack class="kit-radio-page" spacing="12">
            <Stack class="example-toolbar" axis="horizontal">{size_menu}</Stack>
            <Stack class="kit-radio-page" spacing="36">
                {delivery_sec}
                {billing_sec}
                {reset}
            </Stack>
        </Stack>
    }
}

const TOGGLE_SIZES: [(&str, &str, &str); 4] = [
    ("size-xsmall", "XSmall", "button-demo-xs"),
    ("size-small", "Small", "button-demo-small"),
    ("size-medium", "Medium", "button-demo-medium"),
    ("size-large", "Large", "button-demo-large"),
];

const PERIODS: [(&str, &str); 3] = [
    ("toggle-day", "Day"),
    ("toggle-week", "Week"),
    ("toggle-month", "Month"),
];
const DENSITIES: [(&str, &str); 3] = [
    ("toggle-compact", "Compact"),
    ("toggle-comfortable", "Comfortable"),
    ("toggle-spacious", "Spacious"),
];
const FORMATS: [(&str, &str); 3] = [
    ("toggle-bold", "Bold"),
    ("toggle-italic", "Italic"),
    ("toggle-code", "Code"),
];

#[derive(Debug)]
struct ToggleSample {
    pressed: std::collections::BTreeSet<&'static str>,
    size: &'static str,
    menu: bool,
}

impl Default for ToggleSample {
    fn default() -> Self {
        Self {
            pressed: ["toggle-preview", "toggle-week"].into(),
            size: "button-demo-medium",
            menu: false,
        }
    }
}

impl ToggleSample {
    fn change(&mut self, name: &'static str, checked: bool) {
        if !checked {
            self.pressed.remove(name);
            return;
        }
        for group in [PERIODS, DENSITIES] {
            if group.iter().any(|(id, _)| *id == name) {
                for (id, _) in group {
                    self.pressed.remove(id);
                }
            }
        }
        self.pressed.insert(name);
    }

    fn summary(&self, options: &[(&str, &str)]) -> String {
        let labels = options
            .iter()
            .filter_map(|&(id, label)| self.pressed.contains(id).then_some(label))
            .collect::<Vec<_>>();
        if labels.is_empty() {
            "None".into()
        } else {
            labels.join(", ")
        }
    }
}

fn toggle_size(class: &str) -> ToggleSize {
    match class {
        "button-demo-xs" => ToggleSize::XSmall,
        "button-demo-small" => ToggleSize::Small,
        "button-demo-large" => ToggleSize::Large,
        _ => ToggleSize::Medium,
    }
}

#[allow(clippy::too_many_lines)]
fn render_toggle<const SERVER: bool>(state: &ToggleSample, site: Site) -> Html {
    let scale = toggle_size(state.size);
    let size_token = match scale {
        ToggleSize::XSmall => "kit-toggle-xs",
        ToggleSize::Small => "kit-toggle-sm",
        ToggleSize::Medium => "kit-toggle-md",
        ToggleSize::Large => "kit-toggle-lg",
    };
    let make_toggle = |name: &'static str,
                       label: &'static str,
                       icon: Option<&'static str>,
                       variant: ToggleVariant,
                       extra: &str| {
        let pressed = state.pressed.contains(name);
        let variant_class = match variant {
            ToggleVariant::Default | ToggleVariant::Ghost => "kit-toggle-ghost",
            ToggleVariant::Outline => "kit-toggle-outline",
        };
        let pressed_class = if pressed { " kit-toggle-pressed" } else { "" };
        let classes = format!("kit-toggle {size_token} {variant_class}{pressed_class} {extra}");
        let mut toggle = Toggle::new(name, label, change_action::<SERVER>())
            .with_size(scale)
            .with_variant(variant)
            .with_utility_classes(classes);
        if let Some(asset) = icon {
            toggle = toggle
                .with_icon(asset)
                .with_icon_classes("kit-icon-primary");
        }
        toggle.render(pressed, true)
    };
    let favorite_icon = if state.pressed.contains("toggle-favorite") {
        "/explorer-media/star-fill.svg"
    } else {
        "/explorer-media/star.svg"
    };
    let defaults = vec![
        make_toggle("toggle-preview", "Preview", None, ToggleVariant::Ghost, ""),
        make_toggle(
            "toggle-favorite",
            "Favorite",
            Some(favorite_icon),
            ToggleVariant::Ghost,
            "kit-toggle-icon",
        ),
    ];
    let default_row = foundation_ui_runtime::html! {
        <Stack axis="horizontal" spacing="8" a11y_label="Default">{defaults}</Stack>
    };
    if matches!(site, Site::Preview) {
        return default_row;
    }

    let current_size = TOGGLE_SIZES
        .iter()
        .find(|(_, _, class)| *class == state.size)
        .map_or("Medium", |(_, label, _)| *label);
    let size_trigger = sample_actions::button::<SERVER, Commands>(
        "Toggle",
        "size",
        format!("Size: {current_size}"),
    )
    .with_utility_classes("kit-alert-trigger");
    let size_entries = TOGGLE_SIZES
        .into_iter()
        .map(|(command, label, class)| {
            let mut item = MenuCommand::new(
                sample_actions::name("Toggle", command),
                label,
                sample_actions::action::<SERVER, Commands>(),
                sample_actions::value("Toggle", command),
            )
            .with_checked(state.size == class)
            .with_utility_classes("kit-alert-choice");
            if SERVER {
                item = item.with_action_state();
            }
            MenuEntry::Command(item)
        })
        .collect();
    let size_menu = Menu::new("toggle-size-menu", "Size", size_trigger, size_entries)
        .with_popup_id("toggle-size-choices")
        .with_popup_anchor("toggle-size")
        .with_popup_placement(MenuPopupPlacement::Dropdown)
        .with_popup_classes("kit-alert-menu popup-top-right popup-gap-4")
        .render(state.menu);

    let icon_toggles = |prefix: &'static str, variant: ToggleVariant| {
        [
            ("bell", "Bell", "/explorer-media/bell.svg"),
            ("inbox", "Inbox", "/explorer-media/inbox.svg"),
            ("check", "Check", "/explorer-media/check.svg"),
        ]
        .into_iter()
        .map(|(suffix, label, asset)| {
            let id: &'static str = match (prefix, suffix) {
                ("ghost", "bell") => "toggle-ghost-bell",
                ("ghost", "inbox") => "toggle-ghost-inbox",
                ("ghost", "check") => "toggle-ghost-check",
                (_, "bell") => "toggle-outline-bell",
                (_, "inbox") => "toggle-outline-inbox",
                _ => "toggle-outline-check",
            };
            make_toggle(id, label, Some(asset), variant, "kit-toggle-icon")
        })
        .collect::<Vec<_>>()
    };
    let ghost = icon_toggles("ghost", ToggleVariant::Ghost);
    let outline = icon_toggles("outline", ToggleVariant::Outline);

    let segmented_row = |options: &[(&'static str, &'static str)]| {
        let len = options.len();
        options
            .iter()
            .enumerate()
            .map(|(index, &(name, label))| {
                let edge = if len == 1 {
                    ""
                } else if index == 0 {
                    "kit-toggle-seg-start"
                } else if index + 1 == len {
                    "kit-toggle-seg-end"
                } else {
                    "kit-toggle-seg-mid"
                };
                make_toggle(name, label, None, ToggleVariant::Outline, edge)
            })
            .collect::<Vec<_>>()
    };
    let formats = segmented_row(&FORMATS);
    let periods = segmented_row(&PERIODS);
    let densities = DENSITIES
        .iter()
        .map(|&(name, label)| make_toggle(name, label, None, ToggleVariant::Ghost, ""))
        .collect::<Vec<_>>();
    let period = state.summary(&PERIODS);
    let formatting = state.summary(&FORMATS);

    let default_sec = settings_section(
        "toggle-default-sec",
        "Default",
        "Text and icon toggles with clear selected states.",
        default_row,
    );
    let variants_sec = settings_section(
        "toggle-variants-sec",
        "Variants",
        "Ghost and outline treatments for different surfaces.",
        foundation_ui_runtime::html! {
            <Stack align="center" spacing="18">
                <Stack align="center" spacing="10">
                    <Text class="kit-toggle-subheading">{"Ghost"}</Text>
                    <Stack axis="horizontal" spacing="4" a11y_label="Ghost">{ghost}</Stack>
                </Stack>
                <Stack align="center" spacing="10">
                    <Text class="kit-toggle-subheading">{"Outline"}</Text>
                    <Stack axis="horizontal" spacing="5" a11y_label="Outline">{outline}</Stack>
                </Stack>
            </Stack>
        },
    );
    let group_sec = settings_section(
        "toggle-group-sec",
        "Group",
        "Connected toggles keep related choices together.",
        foundation_ui_runtime::html! {
            <Stack align="center" spacing="4">
                <Stack axis="horizontal" spacing="0" a11y_label="Formatting">{formats}</Stack>
                <Text id="toggle-current-formatting" class="input-gallery-status">{formatting}</Text>
            </Stack>
        },
    );
    let single_sec = settings_section(
        "toggle-single-sec",
        "Single selection",
        "One item at a time. Selecting the chosen item again clears it.",
        foundation_ui_runtime::html! {
            <Stack align="center" spacing="12">
                <Stack axis="horizontal" spacing="0" a11y_label="Period">{periods}</Stack>
                <Text id="toggle-current-period" class="input-gallery-status">{period}</Text>
                <Stack axis="horizontal" spacing="4" a11y_label="Density">{densities}</Stack>
            </Stack>
        },
    );

    foundation_ui_runtime::html! {
        <Stack class="kit-toggle-page" spacing="12">
            <Stack class="example-toolbar" axis="horizontal">{size_menu}</Stack>
            <Stack class="kit-toggle-page" spacing="36">
                {default_sec}
                {variants_sec}
                {group_sec}
                {single_sec}
            </Stack>
        </Stack>
    }
}

fn render_legacy_settings<const SERVER: bool>(state: &State, action: String, reset: Html) -> Html {
    let switch = Switch::new("settings-auto-update", "Auto Update", action).render(SwitchState {
        checked: state.auto_update,
        enabled: true,
    });
    let status = if state.auto_update {
        "Auto Update on"
    } else {
        "Auto Update off"
    };
    foundation_ui_runtime::html! {
        <Stack>{switch}<Text id="settings-auto-update-status">{status}</Text>{reset}</Stack>
    }
}

fn render_menu_detail<const SERVER: bool>(
    state: &State,
    ctx: &Ctx,
    surface: MountSurface,
    key: &'static str,
) -> Html {
    if key == "Menu" {
        let mut gallery = state.gallery_menu.render::<SERVER>();
        let is_android = surface == MountSurface::Native
            && ctx
                .get::<foundation_ui_wire::Platform>()
                .is_some_and(|p| *p == foundation_ui_wire::Platform::Android);
        if is_android {
            rename_id(&mut gallery, "menu-result", "menu-gallery-result");
            let legacy = render_menu::<SERVER>(key, state);
            return foundation_ui_runtime::html! {
                <Stack class="kit-combo-section" spacing="0">
                    <Stack class="kit-combo-commands" axis="horizontal">{legacy}</Stack>
                    {gallery}
                </Stack>
            };
        }
        return gallery;
    }
    if key == "NativeMenu" {
        let platform = ctx
            .get::<foundation_ui_wire::Platform>()
            .as_deref()
            .copied();
        let is_desktop = surface == MountSurface::Native
            && platform == Some(foundation_ui_wire::Platform::Desktop);
        let is_mobile = surface == MountSurface::Native
            && matches!(
                platform,
                Some(foundation_ui_wire::Platform::Ios | foundation_ui_wire::Platform::Android)
            );
        let gallery = state.native_menu.render::<SERVER>(is_desktop, is_mobile);
        if is_desktop {
            let legacy = render_menu::<SERVER>(key, state);
            return foundation_ui_runtime::html! {
                <Stack class="kit-combo-section" spacing="0">
                    {gallery}
                    <Stack class="kit-combo-commands" axis="horizontal">{legacy}</Stack>
                </Stack>
            };
        }
        return gallery;
    }
    state.dropdown.render::<SERVER>()
}

fn render<const SERVER: bool>(
    document: &Document,
    ctx: &Ctx,
    surface: MountSurface,
    site: Site,
    key: &'static str,
) -> Html {
    let state = &document.panel_state.settings_samples;
    let action = change_action::<SERVER>();
    let button = |command, label| sample_actions::button::<SERVER, Commands>(key, command, label);
    let content = match key {
        "DropdownButton" | "Menu" | "NativeMenu" if matches!(site, Site::Detail) => {
            return render_menu_detail::<SERVER>(state, ctx, surface, key);
        }
        "Menu" | "NativeMenu" | "DropdownButton" => render_menu::<SERVER>(key, state),
        "Select" => state.select.render::<SERVER>(),
        "Combobox" | "Command" if matches!(site, Site::Detail) => {
            return if key == "Command" {
                state.command.render::<SERVER>()
            } else {
                state.combobox.render::<SERVER>()
            };
        }
        "Combobox" | "Command" => render_picker::<SERVER>(key, state),
        "Radio" => render_radio::<SERVER>(&state.radio, site),
        "Settings" if matches!(site, Site::Detail) => {
            let is_desktop = surface == MountSurface::Native
                && ctx
                    .get::<foundation_ui_wire::Platform>()
                    .is_some_and(|p| *p == foundation_ui_wire::Platform::Desktop);
            let legacy = is_desktop.then(|| {
                render_legacy_settings::<SERVER>(
                    state,
                    action,
                    button("reset", "Reset example").render(true),
                )
            });
            return state.settings_gallery.render::<SERVER>(document, legacy);
        }
        "Settings" => {
            let reset = button("reset", "Reset example").render(true);
            render_legacy_settings::<SERVER>(state, action, reset)
        }
        "Slider" => state.slider.render::<SERVER>(site, ctx),
        "Toggle" => render_toggle::<SERVER>(&state.toggle, site),
        "Toolbar" => state.toolbar.render::<SERVER>(),
        "Kbd" => keyboard_hints(),
        _ => unreachable!("Render a registered settings panel"),
    };
    if matches!(site, Site::Preview)
        || matches!(
            key,
            "Settings"
                | "Menu"
                | "NativeMenu"
                | "DropdownButton"
                | "Kbd"
                | "Radio"
                | "Select"
                | "Slider"
                | "Toggle"
                | "Toolbar"
        )
    {
        return content;
    }
    let reset = button("reset", "Reset example").render(true);
    foundation_ui_runtime::html! { <Stack>{content}{reset}</Stack> }
}

fn rename_id(node: &mut Html, from: &str, to: &str) {
    if let Some((_, value)) = node
        .attributes
        .iter_mut()
        .find(|(name, value)| name.name() == Some("id") && value.as_ref() == from)
    {
        *value = to.to_owned().into();
    }
    for child in &mut node.children {
        rename_id(child, from, to);
    }
}

fn keyboard_hints() -> Html {
    super::examples::keyboard()
}

fn change_action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerChange, String>()
    } else {
        typed_action_reference::<LocalChange, String>()
    }
}

fn change_picker<const SERVER: bool, T>(
    ctx: &Context,
    document: &mut Document,
    event: &Interaction<T>,
) -> Option<ActionResult> {
    for key in ["Combobox", "Command"] {
        let Ok(site) = Site::for_panel(document, key) else {
            continue;
        };
        let prefix = picker_prefix(key);
        let query = format!("{prefix}-query");
        let trigger = format!("{prefix}-trigger");
        let input = event.input_value.as_str();
        if event.event_name == "change" && site.owns(document, &query, event) {
            let picker = document
                .panel_state
                .settings_samples
                .picker
                .entry(key)
                .or_default();
            input.clone_into(&mut picker.query);
            return Some(replace_sample_target::<SERVER>(
                ctx,
                document,
                key,
                site,
                &format!("{prefix}-results"),
            ));
        }
        if matches!(event.event_name.as_str(), "tap" | "click")
            && site.owns(document, &trigger, event)
        {
            let picker = document
                .panel_state
                .settings_samples
                .picker
                .entry(key)
                .or_default();
            picker.open = match input {
                "open" => true,
                "close" => false,
                _ => return Some(Err(input_error("Open or close the named picker"))),
            };
            picker.query.clear();
            return Some(site.replace::<SERVER>(ctx, document, key));
        }
        if matches!(event.event_name.as_str(), "tap" | "click" | "change")
            && options(key).iter().any(|&(value, _, enabled)| {
                enabled
                    && value == input
                    && site.owns(document, &format!("{prefix}-{value}"), event)
            })
        {
            let picker = document
                .panel_state
                .settings_samples
                .picker
                .entry(key)
                .or_default();
            picker.selected = Some(input.to_owned());
            picker.open = false;
            picker.query.clear();
            return Some(site.replace::<SERVER>(ctx, document, key));
        }
    }
    None
}

fn change<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        if let Some(update) = command::change::<SERVER, _>(ctx, document, event) {
            return update;
        }
        if let Some(update) = combobox::change::<SERVER, _>(ctx, document, event) {
            return update;
        }
        if let Some(update) = dropdown::change::<SERVER, _>(ctx, document, event) {
            return update;
        }
        if let Some(update) = toolbar::change::<SERVER, _>(ctx, document, event) {
            return update;
        }
        if let Some(update) = native_menu::change::<SERVER, _>(ctx, document, event) {
            return update;
        }
        if let Some(update) = settings_gallery::change::<SERVER, _>(ctx, document, event) {
            return update;
        }
        if let Some(update) = change_picker::<SERVER, _>(ctx, document, event) {
            return update;
        }
        if Site::for_panel(document, "Select").is_ok() && select::owns(document, event) {
            return select::change::<SERVER, _>(ctx, document, event);
        }
        let key = ["Radio", "Settings", "Slider", "Toggle"]
            .into_iter()
            .find(|&key| {
                let Ok(site) = Site::for_panel(document, key) else {
                    return false;
                };
                fields(key)
                    .iter()
                    .any(|name| site.owns(document, name, event))
            })
            .ok_or_else(|| input_error("Change the named settings control"))?;
        let site = Site::for_panel(document, key)?;
        let expects_tap =
            key == "Radio" || (key == "Slider" && site.owns(document, "slider-copy", event));
        let valid_event = if expects_tap {
            matches!(event.event_name.as_str(), "tap" | "click")
        } else if key == "Slider" {
            matches!(event.event_name.as_str(), "change" | "input")
        } else {
            event.event_name == "change"
        };
        if !valid_event {
            return Err(input_error("Use the named settings control"));
        }
        let checked = || {
            event
                .input_value
                .parse::<bool>()
                .map_err(|_| input_error("Use a Boolean checked value"))
        };
        let field = fields(key)
            .iter()
            .find(|name| site.owns(document, name, event))
            .copied();
        let state = &mut document.panel_state.settings_samples;
        match key {
            "Radio" => {
                let value = field
                    .and_then(|name| name.strip_prefix("radio-"))
                    .filter(|value| *value == event.input_value)
                    .ok_or_else(|| input_error("Choose the named radio option"))?;
                match value {
                    "standard" | "express" => state.radio.delivery = value,
                    "monthly" | "yearly" | "lifetime" => state.radio.billing = value,
                    _ => return Err(input_error("Choose an enabled radio option")),
                }
            }
            "Settings" => state.auto_update = checked()?,
            "Slider" => {
                let names = field
                    .and_then(|id| state.slider.update(id, &event.input_value))
                    .ok_or_else(|| input_error("Choose an enabled slider value"))?;
                return site.refresh::<SERVER>(ctx, document, key, names);
            }
            "Toggle" => {
                let name = field.ok_or_else(|| input_error("Choose a toggle"))?;
                state.toggle.change(name, checked()?);
            }
            _ => return Err(input_error("Use a valid settings value")),
        }
        site.refresh::<SERVER>(ctx, document, key, fields(key))
    })?
}

fn fields(key: &str) -> &'static [&'static str] {
    match key {
        "Radio" => &[
            "radio-standard",
            "radio-express",
            "radio-monthly",
            "radio-yearly",
            "radio-lifetime",
        ],
        "Settings" => &["settings-auto-update", "settings-auto-update-status"],
        "Slider" => sliders::FIELDS,
        "Toggle" => &[
            "toggle-preview",
            "toggle-favorite",
            "toggle-ghost-bell",
            "toggle-ghost-inbox",
            "toggle-ghost-check",
            "toggle-outline-bell",
            "toggle-outline-inbox",
            "toggle-outline-check",
            "toggle-day",
            "toggle-week",
            "toggle-month",
            "toggle-compact",
            "toggle-comfortable",
            "toggle-spacious",
            "toggle-bold",
            "toggle-italic",
            "toggle-code",
            "toggle-current-period",
            "toggle-current-formatting",
        ],
        _ => &[],
    }
}

struct LocalChange;
struct ServerChange;

impl RenderPlatform for LocalChange {
    type State = ();
    type Input = String;
    const NAME: &'static str = "explorer_settings_change";

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        change::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerChange {
    type State = String;
    type Input = String;
    const NAME: &'static str = "explorer_settings_change";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        change::<true, _>(ctx, &event.state, &event)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    sample_actions::register::<SERVER, Commands>(actions)?;
    if SERVER {
        actions.register(ServerChange)
    } else {
        actions.register(LocalChange)
    }
}

fn title_settings(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Combobox")
}

fn description_settings(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(
        ctx,
        "An autocomplete input paired with a searchable dropdown list."
    )
}

fn title_command(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Command")
}

fn description_command(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "A searchable list of commands and quick actions.")
}

fn title_dropdown(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "DropdownButton")
}

fn description_dropdown(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(
        ctx,
        "A button with an attached dropdown menu for additional options."
    )
}

fn title_kbd(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Kbd")
}

fn description_kbd(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "A tag style to display keyboard shortcuts")
}

fn title_menu(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Menu")
}

fn description_menu(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Popup menu and context menu")
}

fn title_native_menu(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "NativeMenu")
}

fn description_native_menu(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(
        ctx,
        "A menu rendered by the operating system. Unlike `PopupMenu`, it is drawn by the OS and can extend beyond the window bounds — useful for small windows."
    )
}

fn title_radio(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Radio")
}

fn description_radio(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Choose a delivery option and a billing cycle.")
}

fn title_select(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Select")
}

fn description_select(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(
        ctx,
        "Displays a list of options for the user to pick from—triggered by a button."
    )
}

fn title_settings_panel(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Settings")
}

fn description_settings_panel(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(
        ctx,
        "A collection of settings groups and items for the application."
    )
}

fn title_slider(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Slider")
}

fn description_slider(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Adjust a logarithmic value.")
}

fn title_toggle(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Toggle")
}

fn description_toggle(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Choose a period and formatting options.")
}

fn title_toolbar(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Toolbar")
}

fn description_toolbar(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(
        ctx,
        "Groups commands and controls into one keyboard-navigable row."
    )
}

pub(super) const PANELS: &[Panel] = &[
    Panel::new(
        "Combobox",
        title_settings,
        description_settings,
        "",
        Category::Settings,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Command",
        title_command,
        description_command,
        "",
        Category::Actions,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "DropdownButton",
        title_dropdown,
        description_dropdown,
        "",
        Category::Actions,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Kbd",
        title_kbd,
        description_kbd,
        "",
        Category::Actions,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Menu",
        title_menu,
        description_menu,
        "",
        Category::Actions,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "NativeMenu",
        title_native_menu,
        description_native_menu,
        "",
        Category::Actions,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Radio",
        title_radio,
        description_radio,
        "",
        Category::Settings,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Select",
        title_select,
        description_select,
        "",
        Category::Settings,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Settings",
        title_settings_panel,
        description_settings_panel,
        "product-updates",
        Category::Settings,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Slider",
        title_slider,
        description_slider,
        "",
        Category::Settings,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Toggle",
        title_toggle,
        description_toggle,
        "",
        Category::Settings,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Toolbar",
        title_toolbar,
        description_toolbar,
        "",
        Category::Actions,
        [render::<false>, render::<true>],
    ),
];
