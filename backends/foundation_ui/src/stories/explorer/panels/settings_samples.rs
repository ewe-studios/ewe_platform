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

use foundation_context::Ctx;
use crate::{
    components::{
        menus::{DropdownButton, Menu, MenuCommand, MenuEntry, NativeMenu},
        ChoiceActions, ChoiceGroup, ChoiceOption, ChoicePicker, Radio, RadioGroup, RadioSize,
        Switch, Toggle, ToggleSize, ToggleVariant,
    },
    shared::ui_base::SwitchState,
};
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
            ("Radio", command) => {
                let (_, _, size) = RADIO_SIZES
                    .iter()
                    .find(|(id, _, _)| *id == command)
                    .ok_or_else(|| input_error("Choose a radio size"))?;
                state.radio.size = *size;
            }
            ("Slider", "reset") => *state.slider = sliders::Examples::default(),
            ("Slider", "options") => state.slider.options = !state.slider.options,
            ("Slider", "disabled") if state.slider.options => {
                state.slider.disabled = !state.slider.disabled;
                state.slider.options = false;
            }
            ("Toggle", "reset") => state.toggle = ToggleSample::default(),
            ("Toggle", command) => {
                let (_, _, class) = TOGGLE_SIZES
                    .iter()
                    .find(|(id, _, _)| *id == command)
                    .ok_or_else(|| input_error("Choose a toggle size"))?;
                state.toggle.size = class;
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
                return state.gallery_menu.change(command)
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
}

impl Default for RadioSample {
    fn default() -> Self {
        Self {
            delivery: "standard",
            billing: "yearly",
            size: RadioSize::Medium,
        }
    }
}

const RADIO_SIZES: [(&str, &str, RadioSize); 4] = [
    ("size-xsmall", "XSmall", RadioSize::XSmall),
    ("size-small", "Small", RadioSize::Small),
    ("size-medium", "Medium", RadioSize::Medium),
    ("size-large", "Large", RadioSize::Large),
];

fn render_radio<const SERVER: bool>(state: &RadioSample, site: Site) -> Html {
    let option = |name: &'static str, label: &'static str, value: &'static str| {
        let radio = Radio::new(name, label, value, change_action::<SERVER>())
            .with_size(state.size)
            .with_property_updates();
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
    let delivery = delivery.render(state.delivery, true);
    if preview {
        return delivery;
    }
    let billing = RadioGroup::new("radio-billing", "Billing cycle")
        .with_option(option("radio-monthly", "Monthly", "monthly"), true)
        .with_option(option("radio-yearly", "Yearly", "yearly"), true)
        .with_option(option("radio-lifetime", "Lifetime", "lifetime"), true)
        .render(state.billing, false);
    let sizes = RADIO_SIZES
        .into_iter()
        .map(|(command, label, size)| {
            sample_actions::button::<SERVER, Commands>("Radio", command, label)
                .with_selected(state.size == size)
                .render(true)
        })
        .collect::<Vec<_>>();
    foundation_ui_runtime::html! {
        <Stack align="start" spacing="8">
            <Stack axis="horizontal" align="center" spacing="6">{sizes}</Stack>
            <Text>{"Delivery"}</Text>
            {delivery}
            <Text>{"Billing cycle"}</Text>
            {billing}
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
}

impl Default for ToggleSample {
    fn default() -> Self {
        Self {
            pressed: ["toggle-preview", "toggle-week"].into(),
            size: "button-demo-medium",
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

fn render_toggle<const SERVER: bool>(state: &ToggleSample, site: Site) -> Html {
    let scale = toggle_size(state.size);
    let row = |options: &[(&'static str, &'static str)],
               variant: ToggleVariant,
               style: &'static str| {
        let classes = format!("{style} {}", state.size);
        options
            .iter()
            .map(|&(name, label)| {
                Toggle::new(name, label, change_action::<SERVER>())
                    .with_size(scale)
                    .with_variant(variant)
                    .with_utility_classes(classes.clone())
                    .render(state.pressed.contains(name), true)
            })
            .collect::<Vec<_>>()
    };
    let defaults = row(
        &[
            ("toggle-preview", "Preview"),
            ("toggle-favorite", "★ Favorite"),
        ],
        ToggleVariant::Ghost,
        "button-demo-ghost",
    );
    let default_row = foundation_ui_runtime::html! {
        <Stack axis="horizontal" a11y_label="Default">{defaults}</Stack>
    };
    if matches!(site, Site::Preview) {
        return default_row;
    }
    let sizes = TOGGLE_SIZES
        .into_iter()
        .map(|(command, label, class)| {
            sample_actions::button::<SERVER, Commands>("Toggle", command, label)
                .with_selected(state.size == class)
                .render(true)
        })
        .collect::<Vec<_>>();
    let ghost = row(
        &[
            ("toggle-ghost-bell", "🔔 Bell"),
            ("toggle-ghost-inbox", "📥 Inbox"),
            ("toggle-ghost-check", "✓ Check"),
        ],
        ToggleVariant::Ghost,
        "button-demo-ghost",
    );
    let outline = row(
        &[
            ("toggle-outline-bell", "🔔 Bell"),
            ("toggle-outline-inbox", "📥 Inbox"),
            ("toggle-outline-check", "✓ Check"),
        ],
        ToggleVariant::Outline,
        "button-demo-default",
    );
    let segment = "button-demo-default button-demo-segment";
    let formats = row(&FORMATS, ToggleVariant::Outline, segment);
    let periods = row(&PERIODS, ToggleVariant::Outline, segment);
    let densities = row(&DENSITIES, ToggleVariant::Ghost, "button-demo-ghost");
    let period = state.summary(&PERIODS);
    let formatting = state.summary(&FORMATS);
    foundation_ui_runtime::html! {
        <Stack align="start">
            <Stack axis="horizontal" a11y_label="Size">{sizes}</Stack>
            <Text>{"Default"}</Text>
            {default_row}
            <Text>{"Variants"}</Text>
            <Text>{"Ghost"}</Text>
            <Stack axis="horizontal" a11y_label="Ghost">{ghost}</Stack>
            <Text>{"Outline"}</Text>
            <Stack axis="horizontal" a11y_label="Outline">{outline}</Stack>
            <Text>{"Group"}</Text>
            <Stack axis="horizontal" class="button-demo-joined" a11y_label="Formatting">{formats}</Stack>
            <Text id="toggle-current-formatting">{formatting}</Text>
            <Text>{"Single selection"}</Text>
            <Stack axis="horizontal" class="button-demo-joined" a11y_label="Period">{periods}</Stack>
            <Text id="toggle-current-period">{period}</Text>
            <Stack axis="horizontal" a11y_label="Density">{densities}</Stack>
        </Stack>
    }
}

fn render_legacy_settings<const SERVER: bool>(
    state: &State,
    action: String,
    reset: Html,
) -> Html {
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
        "DropdownButton" | "Menu"
            if matches!(site, Site::Detail)
                && surface == MountSurface::Native
                && ctx
                    .get::<foundation_ui_wire::Platform>()
                    .is_some_and(|p| *p == foundation_ui_wire::Platform::Desktop) =>
        {
            if key == "Menu" {
                return state.gallery_menu.render::<SERVER>();
            }
            state.dropdown.render::<SERVER>()
        }
        "NativeMenu"
            if matches!(site, Site::Detail)
                && surface == MountSurface::Native
                && ctx
                    .get::<foundation_ui_wire::Platform>()
                    .is_some_and(|p| *p == foundation_ui_wire::Platform::Desktop) =>
        {
            let gallery = state.native_menu.render::<SERVER>();
            let legacy = render_menu::<SERVER>(key, state);
            return foundation_ui_runtime::html! {
                <Stack class="kit-combo-section" spacing="0">
                    {gallery}
                    <Stack class="kit-combo-commands" axis="horizontal">{legacy}</Stack>
                </Stack>
            };
        }
        "Menu" | "NativeMenu" | "DropdownButton" => render_menu::<SERVER>(key, state),
        "Select" => state.select.render::<SERVER>(),
        "Combobox" | "Command"
            if matches!(site, Site::Detail)
                && surface == MountSurface::Native
                && ctx
                    .get::<foundation_ui_wire::Platform>()
                    .is_some_and(|p| *p == foundation_ui_wire::Platform::Desktop) =>
        {
            return if key == "Command" {
                state.command.render::<SERVER>()
            } else {
                state.combobox.render::<SERVER>()
            };
        }
        "Combobox" | "Command" => render_picker::<SERVER>(key, state),
        "Radio" => render_radio::<SERVER>(&state.radio, site),
        "Settings"
            if matches!(site, Site::Detail)
                && surface == MountSurface::Native
                && ctx
                    .get::<foundation_ui_wire::Platform>()
                    .is_some_and(|p| *p == foundation_ui_wire::Platform::Desktop) =>
        {
            let legacy = render_legacy_settings::<SERVER>(
                state,
                action,
                button("reset", "Reset example").render(true),
            );
            return state
                .settings_gallery
                .render::<SERVER>(document, Some(legacy));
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
            "Settings" | "Menu" | "NativeMenu" | "DropdownButton" | "Kbd" | "Select" | "Toolbar"
        )
    {
        return content;
    }
    let reset = button("reset", "Reset example").render(true);
    foundation_ui_runtime::html! { <Stack>{content}{reset}</Stack> }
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
        if event.event_name == "tap" && site.owns(document, &trigger, event) {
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
        if matches!(event.event_name.as_str(), "tap" | "change")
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
        let expected_event =
            if key == "Radio" || (key == "Slider" && site.owns(document, "slider-copy", event)) {
                "tap"
            } else {
                "change"
            };
        if event.event_name != expected_event {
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
        "product-updates",
        Category::Settings,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Command",
        title_command,
        description_command,
        "product-updates",
        Category::Actions,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "DropdownButton",
        title_dropdown,
        description_dropdown,
        "product-updates",
        Category::Actions,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Kbd",
        title_kbd,
        description_kbd,
        "product-updates",
        Category::Actions,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Menu",
        title_menu,
        description_menu,
        "product-updates",
        Category::Actions,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "NativeMenu",
        title_native_menu,
        description_native_menu,
        "product-updates",
        Category::Actions,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Radio",
        title_radio,
        description_radio,
        "product-updates",
        Category::Settings,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Select",
        title_select,
        description_select,
        "product-updates",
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
        "product-updates",
        Category::Settings,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Toggle",
        title_toggle,
        description_toggle,
        "product-updates",
        Category::Settings,
        [render::<false>, render::<true>],
    ),
    Panel::new(
        "Toolbar",
        title_toolbar,
        description_toolbar,
        "product-updates",
        Category::Actions,
        [render::<false>, render::<true>],
    ),
];
