//! Compare settings, locked values, track sizes and colors with the public Switch.

use std::{borrow::Cow, collections::BTreeSet};

use foundation_context::Ctx;
use crate::{
    components::{
        menus::{Menu, MenuCommand, MenuEntry, MenuPopupPlacement},
        navigation::{Separator, SeparatorAxis},
        Button, Switch, SwitchColor, SwitchSize,
    },
    shared::ui_base::SwitchState,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use foundation_ui_wire::MountSurface;

use super::Site;

use crate::stories::explorer::document::{input_error, with_state};

const ENABLED: &str = "switch-enabled";
const SECURITY: &str = "switch-security";
const TRANSCRIBE: &str = "switch-transcribe";
const SUCCESS: &str = "switch-success";
const DESTRUCTIVE: &str = "switch-destructive";
const LOCKED: &str = "switch-locked";
const DOWNLOAD: &str = "switch-download";
const AIRPLANE: &str = "switch-airplane";
const DISABLED: &str = "switch-disabled";
const STATUS: &str = "switch-status";
const ACCEPTED: &str = "switch-activation-count";
const RESET: &str = "switch-reset";
const SIZE_MENU: &str = "switch-size";
const EDITABLE: [&str; 5] = [ENABLED, SECURITY, TRANSCRIBE, SUCCESS, DESTRUCTIVE];
const SIZES: [(&str, SwitchSize); 4] = [
    ("switch-size-xsmall", SwitchSize::XSmall),
    ("switch-size-small", SwitchSize::Small),
    ("switch-size-medium", SwitchSize::Medium),
    ("switch-size-large", SwitchSize::Large),
];

#[derive(Debug)]
pub(super) struct State {
    checked: BTreeSet<&'static str>,
    activations: usize,
    size: SwitchSize,
    menu: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            checked: BTreeSet::from([ENABLED, SUCCESS, LOCKED, DOWNLOAD, AIRPLANE, DISABLED]),
            activations: 0,
            size: SwitchSize::Medium,
            menu: false,
        }
    }
}

pub(super) fn title(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Switch")
}

fn control<const SERVER: bool>(
    state: &State,
    id: &'static str,
    label: Cow<'static, str>,
    surface: MountSurface,
) -> Html {
    let action = if SERVER {
        typed_action_reference::<ServerChange, String>()
    } else {
        typed_action_reference::<LocalChange, String>()
    };
    let mut control = Switch::new(id, label.clone(), action)
        .with_size(state.size)
        .without_label();
    control = match id {
        SUCCESS | DISABLED => control.with_color(SwitchColor::Success),
        DESTRUCTIVE => control.with_color(SwitchColor::Destructive),
        _ => control.with_color(SwitchColor::Neutral),
    };
    if SERVER {
        control = control.with_action_state();
    }
    let control = control.render(SwitchState {
        checked: state.checked.contains(id),
        enabled: EDITABLE.contains(&id),
    });
    if matches!(id, ENABLED | SECURITY | LOCKED) {
        control
    } else if surface == MountSurface::Web {
        foundation_ui_runtime::html! {
            <Stack axis="horizontal" align="center" spacing="10"><Text>{label}</Text>{control}</Stack>
        }
    } else {
        let label_class = if matches!(id, TRANSCRIBE | DOWNLOAD) {
            "kit-switch-long-label"
        } else if matches!(id, AIRPLANE | DISABLED) {
            "kit-switch-disabled-label"
        } else {
            "kit-switch-inline-label"
        };
        foundation_ui_runtime::html! {
            <Stack axis="horizontal" align="center" spacing="10">
                {control}
                <Text class={label_class}>{label}</Text>
            </Stack>
        }
    }
}

pub(super) fn preview<const SERVER: bool>(state: &State, ctx: &Ctx, surface: MountSurface) -> Html {
    let label = foundation_i18n::text!(ctx, "Product updates");
    let enabled = control::<SERVER>(state, ENABLED, label, surface);
    foundation_ui_runtime::html! {
        <Stack id="switch-sample" align="start" width="340" spacing="12">
            <Stack axis="horizontal" align="center" spacing="10">{enabled}</Stack>
        </Stack>
    }
}

fn toolbar<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let action = if SERVER {
        typed_action_reference::<ServerChange, String>()
    } else {
        typed_action_reference::<LocalChange, String>()
    };
    let size_name = |size| match size {
        SwitchSize::XSmall => foundation_i18n::text!(ctx, "XSmall"),
        SwitchSize::Small => foundation_i18n::text!(ctx, "Small"),
        SwitchSize::Medium => foundation_i18n::text!(ctx, "Medium"),
        SwitchSize::Large => foundation_i18n::text!(ctx, "Large"),
    };
    let size_label = foundation_i18n::text!(ctx, "Size");
    let mut trigger = Button::new(
        SIZE_MENU,
        format!("{size_label}: {}", size_name(state.size)),
        action.clone(),
    )
    .with_value(SIZE_MENU)
    .with_utility_classes("kit-alert-trigger");
    if SERVER {
        trigger = trigger.with_action_state();
    }
    let entries = SIZES
        .into_iter()
        .map(|(id, size)| {
            let mut item = MenuCommand::new(id, size_name(size), action.clone(), id)
                .with_checked(state.size == size)
                .with_utility_classes("kit-alert-choice");
            if SERVER {
                item = item.with_action_state();
            }
            MenuEntry::Command(item)
        })
        .collect();
    let size_menu = Menu::new("switch-size-menu", size_label, trigger, entries)
        .with_popup_id("switch-size-choices")
        .with_popup_anchor(SIZE_MENU)
        .with_popup_placement(MenuPopupPlacement::Dropdown)
        .with_popup_classes("kit-alert-menu popup-top-right popup-gap-4")
        .render(state.menu);
    let value = if state.checked.contains(ENABLED) {
        foundation_i18n::text!(ctx, "Product updates are on")
    } else {
        foundation_i18n::text!(ctx, "Product updates are off")
    };
    let count = foundation_i18n::text!(ctx, "Accepted changes: {count}", count = state.activations);
    foundation_ui_runtime::html! {
        <Stack class="example-toolbar" axis="horizontal" align="center">
            <Text id={STATUS} class="input-gallery-status">{value}</Text>
            <Text id={ACCEPTED} class="input-gallery-status">{count}</Text>
            {size_menu}
        </Stack>
    }
}

fn switch_section(
    id: &str,
    title: Cow<'static, str>,
    description: Cow<'static, str>,
    body: Html,
) -> Html {
    let heading = format!("{id}-heading");
    let caption = format!("{id}-description");
    let frame = format!("{id}-frame");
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
pub(super) fn render<const SERVER: bool>(state: &State, ctx: &Ctx, surface: MountSurface) -> Html {
    let toolbar = toolbar::<SERVER>(state, ctx);
    let row = |id, label| control::<SERVER>(state, id, label, surface);
    let default_title = foundation_i18n::text!(ctx, "Default");
    let default_desc = foundation_i18n::text!(ctx, "Switches work well in a compact settings list.");
    let updates_title = foundation_i18n::text!(ctx, "Product updates");
    let updates_help = foundation_i18n::text!(ctx, "New features and release notes.");
    let enabled = row(ENABLED, updates_title.clone());
    let security_title = foundation_i18n::text!(ctx, "Security alerts");
    let security_help = foundation_i18n::text!(ctx, "Important activity on your account.");
    let security = row(SECURITY, security_title.clone());
    let long_title = foundation_i18n::text!(ctx, "Long labels");
    let long_desc = foundation_i18n::text!(ctx, "Long setting names wrap while the track keeps its size.");
    let transcribe = row(
        TRANSCRIBE,
        foundation_i18n::text!(ctx, "Automatically transcribe downloaded episodes"),
    );
    let download = row(
        DOWNLOAD,
        foundation_i18n::text!(ctx, "Automatically download new episodes"),
    );
    let disabled_title = foundation_i18n::text!(ctx, "Disabled");
    let disabled_desc = foundation_i18n::text!(ctx, "Unavailable switches preserve their current value.");
    let locked = row(LOCKED, foundation_i18n::text!(ctx, "Locked preference"));
    let airplane = row(AIRPLANE, foundation_i18n::text!(ctx, "Airplane mode"));
    let color_title = foundation_i18n::text!(ctx, "Color");
    let color_desc = foundation_i18n::text!(ctx, "Semantic colors can reinforce the setting state.");
    let success = row(SUCCESS, foundation_i18n::text!(ctx, "Success"));
    let destructive = row(DESTRUCTIVE, foundation_i18n::text!(ctx, "Destructive"));
    let disabled = row(DISABLED, disabled_title.clone());
    let default_divider =
        Separator::new("switch-default-divider", SeparatorAxis::Horizontal, false).render(None);
    let long_divider =
        Separator::new("switch-long-divider", SeparatorAxis::Horizontal, false).render(None);

    let default_sec = switch_section(
        "switch-default",
        default_title,
        default_desc,
        foundation_ui_runtime::html! {
            <Stack class="kit-switch-list-card" spacing="0">
                <Stack class="kit-switch-list-row" axis="horizontal" align="center" spacing="24">
                    <Stack class="kit-switch-list-copy" spacing="4">
                        <Text class="kit-switch-list-label">{updates_title}</Text>
                        <Text class="kit-switch-list-help">{updates_help}</Text>
                    </Stack>
                    {enabled}
                </Stack>
                {default_divider}
                <Stack class="kit-switch-list-row" axis="horizontal" align="center" spacing="24">
                    <Stack class="kit-switch-list-copy" spacing="4">
                        <Text class="kit-switch-list-label">{security_title}</Text>
                        <Text class="kit-switch-list-help">{security_help}</Text>
                    </Stack>
                    {security}
                </Stack>
            </Stack>
        },
    );
    let long_sec = switch_section(
        "switch-long",
        long_title,
        long_desc,
        foundation_ui_runtime::html! {
            <Stack class="kit-switch-long-card" spacing="0">
                <Stack class="kit-switch-long-row">{transcribe}</Stack>
                {long_divider}
                <Stack class="kit-switch-long-row">{download}</Stack>
            </Stack>
        },
    );
    let disabled_sec = switch_section(
        "switch-disabled-sec",
        disabled_title,
        disabled_desc,
        foundation_ui_runtime::html! {
            <Stack axis="horizontal" align="center" spacing="12">
                {locked}
                <Stack class="kit-switch-airplane">{airplane}</Stack>
            </Stack>
        },
    );
    let color_sec = switch_section(
        "switch-color",
        color_title,
        color_desc,
        foundation_ui_runtime::html! {
            <Stack axis="horizontal" align="center" spacing="12">
                {success}
                {destructive}
                {disabled}
            </Stack>
        },
    );

    foundation_ui_runtime::html! {
        <Stack id="switch-sample" class="kit-switch-page" spacing="12">
            {toolbar}
            <Stack class="kit-switch-page" spacing="36">
                {default_sec}
                {long_sec}
                {disabled_sec}
                {color_sec}
            </Stack>
        </Stack>
    }
}

fn change<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Switch")?;
        if matches!(event.event_name.as_str(), "click" | "tap") {
            if site.owns(document, SIZE_MENU, event) {
                document.panel_state.switch.menu = !document.panel_state.switch.menu;
            } else if site.owns(document, RESET, event) {
                document.panel_state.switch = State::default();
            } else {
                let (_, chosen_size) = SIZES
                    .into_iter()
                    .find(|(id, _)| site.owns(document, id, event))
                    .ok_or_else(|| input_error("Choose a mounted size or reset the example"))?;
                document.panel_state.switch.size = chosen_size;
                document.panel_state.switch.menu = false;
            }
            return site.replace::<SERVER>(ctx, document, "Switch");
        }
        if event.event_name != "change" {
            return Err(input_error("Change an enabled preference switch"));
        }
        let id = EDITABLE
            .into_iter()
            .find(|id| site.owns(document, id, event))
            .ok_or_else(|| input_error("Change a mounted preference switch"))?;
        let state = &mut document.panel_state.switch;
        let changed = match event.input_value.as_str() {
            "true" => state.checked.insert(id),
            "false" => state.checked.remove(id),
            _ => return Err(input_error("Use a Boolean checked value")),
        };
        if changed {
            state.activations = state.activations.saturating_add(1);
        }
        site.refresh::<SERVER>(ctx, document, "Switch", &[id, STATUS, ACCEPTED])
    })?
}

struct LocalChange;
struct ServerChange;

#[foundation_ui_runtime::view_defaults(name = "change_explorer_switch")]
impl RenderPlatform for LocalChange {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The switch queues its changes immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        change::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerChange {
    type State = String;
    type Input = String;
    const NAME: &'static str = "change_explorer_switch";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The switch queues its changes immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        change::<true, _>(ctx, &event.state, &event)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerChange)
    } else {
        actions.register(LocalChange)
    }
}
