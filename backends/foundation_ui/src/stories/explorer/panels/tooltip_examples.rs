//! Preserve trigger state while the desktop host shows and hides a hint.
use super::{control, sample_actions, Html, Site, Tooltip};
use crate::stories::explorer::document::{input_error, with_state};
use crate::{
    components::{
        messages::Clipboard, overlays::TooltipPlacement, visuals::Icon, Checkbox, CheckboxSize,
        Radio, RadioSize, Switch, SwitchColor, SwitchSize, Toggle,
    },
    shared::ui_base::{CheckState, SwitchState},
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{typed_action_reference, RenderPlatform},
};

#[derive(Debug, Default)]
pub(super) struct Examples {
    removed: bool,
    unchecked: bool,
    off: bool,
    selected: std::collections::BTreeSet<&'static str>,
}

impl Examples {
    pub(super) fn set_removed(&mut self, removed: bool) {
        self.removed = removed;
    }
}

fn change<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Tooltip")?;
        if matches!(event.event_name.as_str(), "tap" | "click")
            && event.input_value == "Hello, World!"
            && site.owns(document, "tooltip-copy", event)
        {
            return Ok(());
        }
        let id = [
            "tooltip-checkbox",
            "tooltip-switch",
            "tooltip-bold",
            "tooltip-favorite",
        ]
        .into_iter()
        .find(|id| site.owns(document, id, event))
        .ok_or_else(|| input_error("Choose a tooltip control"))?;
        if event.event_name != "change" {
            return Err(input_error("Change the tooltip control"));
        }
        let value = event
            .input_value
            .parse::<bool>()
            .map_err(|_| input_error("Choose a checked state"))?;
        let state = &mut document.panel_state.overlays.tips;
        match id {
            "tooltip-checkbox" => state.unchecked = !value,
            "tooltip-switch" => state.off = !value,
            _ if value => {
                state.selected.insert(id);
            }
            _ => {
                state.selected.remove(id);
            }
        }
        site.replace::<SERVER>(ctx, document, "Tooltip")
    })?
}

fn tip(
    id: &str,
    hint: &'static str,
    trigger: Html,
    placement: Option<TooltipPlacement>,
    delay_ms: Option<u64>,
) -> Html {
    let style = match id {
        "check-hint" | "radio-hint" => "kit-hint-option",
        "switch-hint" => "kit-hint-switch",
        "copy-hint" => "kit-hint-copy",
        "custom-hint" => "kit-hint-custom",
        "search-hint" => "kit-hint-button kit-hint-primary",
        _ => "kit-hint-button kit-hint-outline",
    };
    let trigger = sample_actions::with_class(trigger, style);
    let mut tooltip = Tooltip::new(format!("tooltip-{id}"), hint).with_desktop_trigger();
    if let Some(placement) = placement {
        tooltip = tooltip.with_placement(placement);
    }
    if let Some(delay_ms) = delay_ms {
        tooltip = tooltip.with_delay_ms(delay_ms);
    }
    tooltip.render(Some(trigger))
}

fn buttons<const SERVER: bool>() -> Html {
    let make = |command, label| control::<SERVER>("Tooltip", command, label);
    let search = tip(
        "search-hint",
        "This is a search Button.",
        make("search", "Search"),
        Some(TooltipPlacement::RightCenter),
        Some(500),
    );
    let info = tip(
        "info-hint",
        "This is a tooltip with Action for display keybinding.  Control+Shift+Delete",
        make("info", "Info"),
        Some(TooltipPlacement::TopCenter),
        Some(500),
    );
    let hover = tip(
        "hover-hint",
        "This tooltip prefers the right side.",
        make("right", "Hover me"),
        Some(TooltipPlacement::LeftCenter),
        Some(500),
    );
    let row = foundation_ui_runtime::html! {<Stack axis="horizontal" spacing="12">{search}{info}{hover}</Stack>};
    section(
        "tooltip-button",
        "Button",
        "Prefer the left, bottom, or right side, with an optional keyboard shortcut hint.",
        row,
    )
}

fn delay<const SERVER: bool>() -> Html {
    let choices = [
        (
            "immediate",
            "Immediate",
            "Shows as soon as the pointer enters.",
            0,
        ),
        (
            "default",
            "Default",
            "Shows after the application default delay.",
            500,
        ),
        ("slow", "Slow", "Shows after 1 second.", 1000),
    ]
    .map(|(id, label, hint, delay_ms)| {
        tip(
            &format!("{id}-hint"),
            hint,
            control::<SERVER>("Tooltip", id, label),
            None,
            Some(delay_ms),
        )
    })
    .to_vec();
    let row =
        foundation_ui_runtime::html! {<Stack axis="horizontal" spacing="12">{choices}</Stack>};
    section(
        "tooltip-show-delay",
        "Show delay",
        "Override the delay per trigger. Moving between triggers switches without waiting again.",
        row,
    )
}

fn selection(state: &Examples, action: &str) -> (Html, Html, Html) {
    let checkbox = Checkbox::new("tooltip-checkbox", "Remember me", action.to_owned())
        .with_size(CheckboxSize::Medium)
        .with_visible_label()
        .with_utility_classes("kit-checkbox")
        .render(
            if state.unchecked {
                CheckState::Unchecked
            } else {
                CheckState::Checked
            },
            true,
        );
    let check = section(
        "tooltip-checkbox",
        "Checkbox",
        "Tooltips work on selection controls.",
        tip(
            "check-hint",
            "This is a tooltip",
            checkbox,
            Some(TooltipPlacement::TopCenter),
            Some(500),
        ),
    );
    let radio = Radio::new(
        "tooltip-radio",
        "Radio with tooltip",
        "radio",
        action.to_owned(),
    )
    .with_size(RadioSize::Small)
    .render(true, true);
    let choice = section(
        "tooltip-radio",
        "Radio",
        "Explain an individual radio option.",
        tip(
            "radio-hint",
            "This is a radio button",
            radio,
            Some(TooltipPlacement::TopCenter),
            Some(500),
        ),
    );
    let switch = Switch::new("tooltip-switch", "Switch", action.to_owned())
        .with_size(SwitchSize::Medium)
        .with_color(SwitchColor::Neutral)
        .without_label()
        .render(SwitchState {
            checked: !state.off,
            enabled: true,
        });
    let switch = section(
        "tooltip-switch",
        "Switch",
        "Add context without extending the visible label.",
        tip(
            "switch-hint",
            "This is a switch",
            switch,
            Some(TooltipPlacement::TopCenter),
            Some(500),
        ),
    );
    (check, choice, switch)
}

pub(super) fn render<const SERVER: bool>(state: &Examples) -> Html {
    let action = if SERVER {
        typed_action_reference::<ServerChange, String>()
    } else {
        typed_action_reference::<LocalChange, String>()
    };
    let buttons = buttons::<SERVER>();
    let delays = delay::<SERVER>();
    let (check, choice, switch) = selection(state, &action);
    let toggle = |id: &'static str, label| {
        Toggle::new(id, label, action.clone())
            .with_text(label)
            .with_utility_classes("kit-tooltip-toggle center-face")
            .render(state.selected.contains(id), true)
    };
    let bold = tip(
        "bold-hint",
        "Toggle bold",
        toggle("tooltip-bold", "Bold"),
        Some(TooltipPlacement::TopCenter),
        Some(500),
    );
    let heart = tip(
        "favorite-hint",
        "Toggle favorite",
        toggle("tooltip-favorite", "♡"),
        Some(TooltipPlacement::TopCenter),
        Some(500),
    );
    let toggles = section(
        "tooltip-toggle",
        "Toggle",
        "Describe text and icon-only toggles.",
        foundation_ui_runtime::html! {<Stack axis="horizontal" spacing="8">{bold}{heart}</Stack>},
    );
    let mut copy_icon = Icon::new("tooltip-copy-icon", "")
        .with_utility_classes("decorative-icon icon-tint clip-ink")
        .render("/explorer-media/copy.svg");
    copy_icon.attributes.extend([
        ("width".into(), "14".into()),
        ("height".into(), "14".into()),
    ]);
    let copy = Clipboard::new("tooltip-copy", "Copy", action).render_with_content(
        "Hello, World!",
        copy_icon,
        "clip-action center-face kit-hint-copy",
    );
    let clipboard = section(
        "tooltip-clipboard",
        "Clipboard",
        "Clarify the copy action.",
        tip(
            "copy-hint",
            "Copy to clipboard",
            copy,
            Some(TooltipPlacement::TopCenter),
            Some(500),
        ),
    );
    let (custom, removed) = extra::<SERVER>(state);
    foundation_ui_runtime::html! {
        <Stack spacing="36">{buttons}{delays}{check}{choice}{switch}{toggles}{clipboard}{custom}{removed}</Stack>
    }
}

fn extra<const SERVER: bool>(state: &Examples) -> (Html, Html) {
    let custom = section(
        "tooltip-custom-content",
        "Custom content",
        "Build tooltip content with an action hint.",
        tip(
            "custom-hint",
            "This is a default tooltip style by GPUI.  Control+Shift+Delete",
            control::<SERVER>("Tooltip", "custom", "Hover me"),
            Some(TooltipPlacement::TopCenter),
            Some(500),
        ),
    );
    let replaceable = if state.removed {
        sample_actions::with_class(
            control::<SERVER>("Tooltip", "restore", "Restore button"),
            "kit-hint-button restore-trigger",
        )
    } else {
        tip(
            "shortcut",
            "Clicking this button removes the trigger.",
            sample_actions::with_class(
                control::<SERVER>("Tooltip", "remove", "Remove me"),
                "remove-trigger",
            ),
            Some(TooltipPlacement::TopCenter),
            Some(500),
        )
    };
    let removed = section(
        "tooltip-removed-trigger",
        "Removed trigger",
        "Dismiss cleanly when the trigger leaves the view.",
        replaceable,
    );
    (custom, removed)
}

fn section(id: &str, title: &str, description: &str, body: Html) -> Html {
    let heading = format!("{id}-heading");
    let caption = format!("{id}-caption");
    let frame = format!("{id}-frame");
    let title = title.to_owned();
    let description = description.to_owned();
    foundation_ui_runtime::html! {
        <Stack class="example-block" spacing="0">
            <Text id={heading} class="att-heading">{title}</Text>
            <Text id={caption} class="att-caption">{description}</Text>
            <Stack id={frame} class="att-frame" align="center">{body}</Stack>
        </Stack>
    }
}

struct LocalChange;
struct ServerChange;

impl RenderPlatform for LocalChange {
    type State = ();
    type Input = String;
    const NAME: &'static str = "explorer_tooltip_change";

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
    const NAME: &'static str = "explorer_tooltip_change";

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
    if SERVER {
        actions.register(ServerChange)
    } else {
        actions.register(LocalChange)
    }
}
