//! Demonstrate named choice, menu, and formatting controls.

use std::{borrow::Cow, collections::BTreeMap, num::NonZeroU32};

use foundation_context::Ctx;
use foundation_ui::{
    components::{
        menus::{DropdownButton, Menu, MenuCommand, MenuEntry, NativeMenu},
        ChoiceActions, ChoiceGroup, ChoiceOption, ChoicePicker, Radio, RadioGroup, RadioSize,
        Slider, Switch, Toggle, Toolbar,
    },
    shared::{
        slider::{SliderRange, SliderScale},
        ui_base::SwitchState,
    },
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};
use foundation_ui_wire::MountSurface;

use crate::{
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
#[expect(
    clippy::struct_excessive_bools,
    reason = "The controls store independent sample choices"
)]
pub(super) struct State {
    picker: BTreeMap<&'static str, Picker>,
    menu: BTreeMap<&'static str, MenuSample>,
    radio: RadioSample,
    slider: Option<u32>,
    auto_update: bool,
    week: bool,
    bold: bool,
    italic: bool,
    toolbar_bold: bool,
}

fn picker_prefix(key: &str) -> &'static str {
    match key {
        "Combobox" => "combobox-food",
        "Command" => "command-stock",
        "Select" => "select-fruit",
        "Toolbar" => "toolbar-font",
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
        "Select" => &[("apple", "Apple", true), ("pear", "Pear", true)],
        "Toolbar" => &[("serif", "Serif", true), ("sans", "Sans", true)],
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
        "Select" => ChoicePicker::select(prefix, "Choose a fruit", actions, choices)
            .with_results_panel(NonZeroU32::new(96).unwrap(), "No fruit found"),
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
            ("Combobox" | "Command" | "Select", "reset") => {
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
            ("Slider", "reset") => state.slider = None,
            ("Toggle", "reset") => {
                state.week = false;
                state.bold = false;
                state.italic = false;
            }
            ("Toolbar", "reset") => {
                state.toolbar_bold = false;
                state.picker.remove(key);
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

fn render<const SERVER: bool>(
    document: &Document,
    _ctx: &Ctx,
    _surface: MountSurface,
    site: Site,
    key: &'static str,
) -> Html {
    let state = &document.panel_state.settings_samples;
    let action = change_action::<SERVER>();
    let button = |command, label| sample_actions::button::<SERVER, Commands>(key, command, label);
    let content = match key {
        "Menu" | "NativeMenu" | "DropdownButton" => render_menu::<SERVER>(key, state),
        "Combobox" | "Command" | "Select" => render_picker::<SERVER>(key, state),
        "Radio" => render_radio::<SERVER>(&state.radio, site),
        "Settings" => {
            let switch =
                Switch::new("settings-auto-update", "Auto Update", action).render(SwitchState {
                    checked: state.auto_update,
                    enabled: true,
                });
            let reset = button("reset", "Reset example").render(true);
            let status = if state.auto_update {
                "Auto Update on"
            } else {
                "Auto Update off"
            };
            foundation_ui_runtime::html! { <Stack>{switch}<Text id="settings-auto-update-status">{status}</Text>{reset}</Stack> }
        }
        "Slider" => {
            let range = SliderRange::new(1, 1000, NonZeroU32::new(1).unwrap()).unwrap();
            let value = state.slider.unwrap_or(10);
            let slider = Slider::new("slider-logarithmic", "Logarithmic slider", range, action)
                .with_scale(SliderScale::Logarithmic)
                .unwrap()
                .render(value, true);
            foundation_ui_runtime::html! { <Stack>{slider}<Text id="slider-current">{value.to_string()}</Text></Stack> }
        }
        "Toggle" => {
            let day = Toggle::new("toggle-day", "Day", action.clone()).render(!state.week, true);
            let week = Toggle::new("toggle-week", "Week", action.clone()).render(state.week, true);
            let bold = Toggle::new("toggle-bold", "Bold", action.clone()).render(state.bold, true);
            let italic = Toggle::new("toggle-italic", "Italic", action).render(state.italic, true);
            let period = if state.week { "Week" } else { "Day" };
            let formatting = match (state.bold, state.italic) {
                (true, true) => "Bold, Italic",
                (true, false) => "Bold",
                (false, true) => "Italic",
                (false, false) => "None",
            };
            foundation_ui_runtime::html! {
                <Stack>
                    <Stack a11y_label="Period" axis="horizontal">{day}{week}</Stack>
                    <Stack a11y_label="Formatting" axis="horizontal">{bold}{italic}</Stack>
                    <Text id="toggle-current-period">{period}</Text>
                    <Text id="toggle-current-formatting">{formatting}</Text>
                </Stack>
            }
        }
        "Toolbar" => {
            let picker = render_picker::<SERVER>(key, state);
            let bold = Toggle::new("toolbar-bold", "Bold", action).render(state.toolbar_bold, true);
            let mut toolbar = Toolbar::new("toolbar-format", "Formatting commands").render();
            toolbar.children.extend([bold, picker]);
            let status = if state.toolbar_bold {
                "Bold on"
            } else {
                "Bold off"
            };
            foundation_ui_runtime::html! { <Stack>{toolbar}<Text id="toolbar-bold-status">{status}</Text></Stack> }
        }
        "Kbd" => keyboard_hints(),
        _ => unreachable!("Render a registered settings panel"),
    };
    if matches!(site, Site::Preview)
        || matches!(
            key,
            "Settings" | "Menu" | "NativeMenu" | "DropdownButton" | "Kbd"
        )
    {
        return content;
    }
    let reset = button("reset", "Reset example").render(true);
    foundation_ui_runtime::html! { <Stack>{content}{reset}</Stack> }
}

fn keyboard_hints() -> Html {
    let hints = [
        ("kbd-plus", "secondary-+", "+"),
        ("kbd-minus", "secondary--", "-"),
        ("kbd-escape", "escape", "Escape"),
    ];
    let controls = hints
        .map(|(id, chord, fallback)| keyboard_hint(id, chord, fallback))
        .to_vec();
    foundation_ui_runtime::html! {
        <Stack id="kbd-hints" axis="horizontal">{controls}</Stack>
    }
}

fn keyboard_hint(id: &'static str, chord: &str, fallback: &'static str) -> Html {
    #[cfg(all(
        feature = "desktop",
        any(target_os = "macos", target_os = "linux", target_os = "windows")
    ))]
    {
        use foundation_ui::gpui::Kbd;
        use gpui::OperatingSystem;
        let os = match std::env::consts::OS {
            "macos" => OperatingSystem::Mac,
            "windows" => OperatingSystem::Windows,
            _ => OperatingSystem::Linux,
        };
        if let Ok(hint) = Kbd::parse(id, chord, os) {
            let mut keycap = hint.render();
            crate::catalog::sample_class(&mut keycap, "explorer-keycap");
            return keycap;
        }
    }
    let _ = chord;
    foundation_ui_runtime::html! { <Text id={id} class="explorer-keycap">{fallback}</Text> }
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
    for key in ["Combobox", "Command", "Select", "Toolbar"] {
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
        if let Some(update) = change_picker::<SERVER, _>(ctx, document, event) {
            return update;
        }
        let key = ["Radio", "Settings", "Slider", "Toggle", "Toolbar"]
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
        let expected_event = if key == "Radio" { "tap" } else { "change" };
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
                state.slider = Some(
                    event
                        .input_value
                        .parse::<u32>()
                        .ok()
                        .filter(|value| (1..=1000).contains(value))
                        .ok_or_else(|| input_error("Choose a slider value from 1 to 1000"))?,
                );
            }
            "Toggle" => match field {
                Some("toggle-bold") => state.bold = checked()?,
                Some("toggle-italic") => state.italic = checked()?,
                Some("toggle-week") if checked()? => state.week = true,
                Some("toggle-day") if checked()? => state.week = false,
                _ => {}
            },
            "Toolbar" => state.toolbar_bold = checked()?,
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
        "Slider" => &["slider-logarithmic", "slider-current"],
        "Toggle" => &[
            "toggle-day",
            "toggle-week",
            "toggle-bold",
            "toggle-italic",
            "toggle-current-period",
            "toggle-current-formatting",
        ],
        "Toolbar" => &["toolbar-bold", "toolbar-bold-status"],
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
    foundation_i18n::text!(ctx, "Search grouped choices.")
}

fn title_command(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Command")
}

fn description_command(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Search stocks and choose a result.")
}

fn title_dropdown(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "DropdownButton")
}

fn description_dropdown(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Export directly or choose a report.")
}

fn title_kbd(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Kbd")
}

fn description_kbd(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Read keys for the available commands.")
}

fn title_menu(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Menu")
}

fn description_menu(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Open a menu and choose a named command.")
}

fn title_native_menu(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "NativeMenu")
}

fn description_native_menu(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Choose a nested menu command.")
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
    foundation_i18n::text!(ctx, "Filter and choose a fruit.")
}

fn title_settings_panel(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Settings")
}

fn description_settings_panel(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Change a saved preference and reset it.")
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
    foundation_i18n::text!(ctx, "Format text and choose a font.")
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
