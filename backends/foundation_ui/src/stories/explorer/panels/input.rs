//! Submit a controlled text draft through the public `TextInput`.

mod content;
mod layout;
mod menus;
mod tokens;

use std::borrow::Cow;

use foundation_context::Ctx;
use crate::{
    components::{Button, InputGroup, TextInput},
    shared::{input_format::InputFormat, phone_mask::PhoneMask},
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use foundation_ui_wire::{MountSurface, Platform};

use super::Site;

use crate::stories::explorer::document::{input_error, with_state};

const INPUT: &str = "input-draft";
const CLEAR: &str = "input-clear";
const EXAMPLE: &str = "input-example";
const CLEAR_EXAMPLE: &str = "input-example-clear";
const EMAIL: &str = "input-email";
const CURRENCY: &str = "input-currency";
const CURRENCY_DISPLAY: &str = "input-currency-formatted";
const PATTERN: &str = "input-pattern";
const PATTERN_RAW: &str = "input-pattern-raw";
const PATTERN_DISPLAY: &str = "input-pattern-formatted";
const VALIDATION: &str = "input-validation";
const PASSWORD: &str = "input-password";
const REVEAL: &str = "input-password-reveal";
const PHONE: &str = "input-phone";
const PHONE_RAW: &str = "input-phone-raw";
const PHONE_FORMATTED: &str = "input-phone-formatted";
const RESET: &str = "input-reset";
const STATUS: &str = "input-status";
const SUBMISSIONS: &str = "input-submission-count";

#[derive(Debug, Default)]
pub(super) struct State {
    size: layout::Size,
    menus: menus::State,
    tokens: tokens::State,
    draft: String,
    phone: String,
    example: Option<String>,
    email: String,
    currency: String,
    pattern: String,
    validation: String,
    password: String,
    revealed: bool,
    submitted: String,
    submissions: usize,
}

pub(super) fn title(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Input")
}

fn field<const SERVER: bool>(
    name: &'static str,
    label: Cow<'static, str>,
    action: &str,
    size_class: &str,
) -> TextInput {
    let input = TextInput::new(name, label)
        .with_change(action.to_owned())
        .with_utility_classes(size_class.to_owned());
    if SERVER {
        input.with_action_state()
    } else {
        input
    }
}

fn button<const SERVER: bool>(
    name: &'static str,
    label: Cow<'static, str>,
    action: &str,
) -> Button {
    let button = Button::new(name, label, action.to_owned());
    if SERVER {
        button.with_action_state()
    } else {
        button
    }
}

fn defaults<const SERVER: bool>(state: &State, ctx: &Ctx, action: &str, size_class: &str) -> Html {
    let title = foundation_i18n::text!(ctx, "Example text");
    let initial = state
        .example
        .clone()
        .unwrap_or_else(|| "Hello 世界, the workshop starts this afternoon.".to_owned());
    let sample = field::<SERVER>(EXAMPLE, title.clone(), action, size_class);
    let clear = button::<SERVER>(
        CLEAR_EXAMPLE,
        foundation_i18n::text!(ctx, "Clear text"),
        action,
    );
    let sample = InputGroup::new("input-example-group", sample)
        .with_clear_action(clear)
        .render(initial, true);
    let address = foundation_i18n::text!(ctx, "Email");
    let email = field::<SERVER>(EMAIL, address.clone(), action, size_class)
        .with_email_role()
        .with_placeholder("name@example.com")
        .render(state.email.clone());
    foundation_ui_runtime::html! {
        <Stack spacing="12">
            <Text class="explorer-detail-label">{title}</Text>{sample}
            <Stack class="explorer-input-row"><Text class="explorer-detail-label">{address}</Text>{email}</Stack>
        </Stack>
    }
}

fn appearances(ctx: &Ctx, size_class: &str) -> Html {
    let examples = [
        (
            "input-center",
            "explorer-input-center",
            foundation_i18n::text!(ctx, "Centered text"),
        ),
        (
            "input-right",
            "explorer-input-right",
            foundation_i18n::text!(ctx, "Right-aligned text"),
        ),
        (
            "input-custom",
            "explorer-input-custom",
            foundation_i18n::text!(ctx, "Monospace text"),
        ),
        (
            "input-color",
            "explorer-input-color",
            foundation_i18n::text!(ctx, "Accent text"),
        ),
    ]
    .into_iter()
    .map(|(name, style, label)| {
        TextInput::new(name, label.clone())
            .with_utility_classes(style)
            .with_utility_classes(size_class.to_owned())
            .render(label)
    })
    .collect::<Vec<_>>();
    foundation_ui_runtime::html! { <Stack spacing="12">{examples}</Stack> }
}

fn amount_format() -> InputFormat<'static> {
    InputFormat::Decimal { fraction_digits: 3 }
}

fn code_format() -> InputFormat<'static> {
    InputFormat::Pattern("AAA-###-AAA")
}

fn formats<const SERVER: bool>(state: &State, ctx: &Ctx, action: &str, size_class: &str) -> Html {
    let amount_label = foundation_i18n::text!(ctx, "Currency");
    let amount = field::<SERVER>(CURRENCY, amount_label.clone(), action, size_class)
        .with_format(amount_format())
        .render(state.currency.clone());
    let grouped = amount_format().display(&state.currency).unwrap_or_default();
    let code_label = foundation_i18n::text!(ctx, "Reference code");
    let code = field::<SERVER>(PATTERN, code_label.clone(), action, size_class)
        .with_format(code_format())
        .with_placeholder("AAA-###-AAA")
        .render(state.pattern.clone());
    let formatted = code_format().display(&state.pattern).unwrap_or_default();
    let raw = state.pattern.clone();
    let validation = foundation_i18n::text!(ctx, "Decimal number");
    let number = field::<SERVER>(VALIDATION, validation.clone(), action, size_class)
        .with_format(InputFormat::Float)
        .render(state.validation.clone());
    foundation_ui_runtime::html! {
        <Stack spacing="12">
            <Stack class="explorer-input-row"><Text>{amount_label}</Text>{amount}
                <Text id={CURRENCY_DISPLAY}>{grouped}</Text>
            </Stack>
            <Stack class="explorer-input-row"><Text>{code_label}</Text>{code}
                <Text id={PATTERN_DISPLAY}>{formatted}</Text>
                <Text id={PATTERN_RAW}>{raw}</Text>
            </Stack>
            <Stack class="explorer-input-row"><Text>{validation}</Text>{number}</Stack>
        </Stack>
    }
}

fn states<const SERVER: bool>(state: &State, ctx: &Ctx, action: &str, size_class: &str) -> Html {
    let disabled_label = foundation_i18n::text!(ctx, "Disabled field");
    let disabled = TextInput::new("input-disabled", disabled_label.clone())
        .with_utility_classes(size_class.to_owned())
        .render_enabled(disabled_label, false);
    let locked_label = foundation_i18n::text!(ctx, "Read-only field");
    let locked = TextInput::new("input-readonly", locked_label.clone())
        .read_only()
        .with_utility_classes(size_class.to_owned())
        .render(locked_label);
    let password_label = foundation_i18n::text!(ctx, "Sample password");
    let password = field::<SERVER>(PASSWORD, password_label.clone(), action, size_class)
        .masked(!state.revealed)
        .render(state.password.clone());
    let label = if state.revealed {
        foundation_i18n::text!(ctx, "Hide password")
    } else {
        foundation_i18n::text!(ctx, "Show password")
    };
    let reveal = button::<SERVER>(REVEAL, label, action)
        .with_selected(state.revealed)
        .render(true);
    foundation_ui_runtime::html! {
        <Stack spacing="12">
            {disabled}{locked}
            <Stack class="explorer-input-row"><Text>{password_label}</Text>{password}{reveal}</Stack>
        </Stack>
    }
}

pub(super) fn render<const SERVER: bool>(
    state: &State,
    ctx: &Ctx,
    site: Site,
    surface: MountSurface,
) -> Html {
    let label = foundation_i18n::text!(ctx, "Message draft");
    let action = if SERVER {
        typed_action_reference::<ServerSubmit, String>()
    } else {
        typed_action_reference::<LocalSubmit, String>()
    };
    let desktop = surface == MountSurface::Native
        && ctx
            .get::<Platform>()
            .is_some_and(|p| *p == Platform::Desktop);
    let size_class = if desktop { state.size.class() } else { "" };
    let draft = field::<SERVER>(INPUT, label.clone(), &action, size_class)
        .with_submit(action.clone())
        .with_placeholder(foundation_i18n::text!(ctx, "Type a message"))
        .with_clear_on_escape()
        .with_public_draft();
    if matches!(site, Site::Preview) {
        let input = draft.render(state.draft.clone());
        return foundation_ui_runtime::html! {
            <Stack id="input-sample" align="start" spacing="12">
                <Text>{label}</Text>{input}
            </Stack>
        };
    }
    let clear = button::<SERVER>(CLEAR, foundation_i18n::text!(ctx, "Clear draft"), &action);
    let input = InputGroup::new("input-message-group", draft)
        .with_clear_action(clear)
        .render(state.draft.clone(), true);
    let telephone = foundation_i18n::text!(ctx, "Phone number");
    let phone = field::<SERVER>(PHONE, telephone.clone(), &action, size_class)
        .with_phone_mask()
        .with_public_draft()
        .render(state.phone.clone());
    let raw_label = foundation_i18n::text!(ctx, "Raw digits");
    let formatted_label = foundation_i18n::text!(ctx, "Formatted number");
    let raw = state.phone.clone();
    let formatted = PhoneMask::format(&raw);
    let reset =
        button::<SERVER>(RESET, foundation_i18n::text!(ctx, "Reset example"), &action).render(true);
    let status = foundation_i18n::text!(
        ctx,
        "Last submitted text: {draft}",
        draft = state.submitted.as_str()
    );
    let submissions =
        foundation_i18n::text!(ctx, "Submissions: {count}", count = state.submissions);
    let focus = desktop.then(|| {
        let readout = TextInput::focused_value(
            "input-focused-value",
            foundation_i18n::text!(ctx, "No public value"),
        );
        let focus_label = foundation_i18n::text!(ctx, "Focused value");
        foundation_ui_runtime::html! {
            <Stack class="explorer-input-row"><Text>{focus_label}</Text>{readout}</Stack>
        }
    });
    let defaults = desktop.then(|| defaults::<SERVER>(state, ctx, &action, size_class));
    let menus = desktop.then(|| menus::render::<SERVER>(&state.menus, ctx, &action, size_class));
    let tokens = desktop.then(|| tokens::render::<SERVER>(&state.tokens, ctx, &action, size_class));
    let content = desktop.then(|| content::render::<SERVER>(ctx, &action, size_class));
    let appearances = desktop.then(|| appearances(ctx, size_class));
    let formats = desktop.then(|| formats::<SERVER>(state, ctx, &action, size_class));
    let state_examples = desktop.then(|| states::<SERVER>(state, ctx, &action, size_class));
    if desktop {
        let body = foundation_ui_runtime::html! {
            <Stack id="input-sample" spacing="12">
                <Text>{label}</Text>{input}
                <Text id={STATUS}>{status}</Text>
                <Text id={SUBMISSIONS}>{submissions}</Text>
                {defaults}
                <Stack class="explorer-input-row"><Text>{telephone}</Text>{phone}</Stack>
                <Stack class="explorer-input-row"><Text>{raw_label}</Text><Text id={PHONE_RAW}>{raw}</Text></Stack>
                <Stack class="explorer-input-row"><Text>{formatted_label}</Text><Text id={PHONE_FORMATTED}>{formatted}</Text></Stack>
                {focus}
                {formats}{state_examples}{appearances}{content}{tokens}{menus}{reset}
            </Stack>
        };
        layout::wrap::<SERVER>(body, state.size, ctx, &action)
    } else {
        foundation_ui_runtime::html! {
            <Stack id="input-sample" align="start" spacing="12">
                <Text>{label}</Text>{input}
                <Text id={STATUS}>{status}</Text>
                <Text id={SUBMISSIONS}>{submissions}</Text>
                <Stack class="explorer-form-field"><Text>{telephone}</Text>{phone}</Stack>
                <Stack class="explorer-form-field"><Text>{raw_label}</Text><Text id={PHONE_RAW}>{raw}</Text></Stack>
                <Stack class="explorer-form-field"><Text>{formatted_label}</Text><Text id={PHONE_FORMATTED}>{formatted}</Text></Stack>
                {reset}
            </Stack>
        }
    }
}

fn submit<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Input")?;
        if let Some(result) = layout::apply::<SERVER, _>(site, ctx, document, event) {
            return result;
        }
        if let Some(result) = menus::apply::<SERVER, _>(site, ctx, document, event) {
            return result;
        }
        if let Some(result) = tokens::apply::<SERVER, _>(site, ctx, document, event) {
            return result;
        }
        if site.owns(document, RESET, event) && event.event_name == "tap" {
            *document.panel_state.input = State::default();
            return site.replace::<SERVER>(ctx, document, "Input");
        }
        if site.owns(document, CLEAR_EXAMPLE, event) && event.event_name == "tap" {
            document.panel_state.input.example = Some(String::new());
            return site.refresh::<SERVER>(ctx, document, "Input", &[EXAMPLE]);
        }
        if site.owns(document, CLEAR, event) && event.event_name == "tap" {
            document.panel_state.input.draft.clear();
            return site.refresh::<SERVER>(ctx, document, "Input", &[INPUT]);
        }
        if site.owns(document, REVEAL, event) && event.event_name == "tap" {
            let state = &mut document.panel_state.input;
            state.revealed = !state.revealed;
            return site.refresh::<SERVER>(ctx, document, "Input", &[PASSWORD, REVEAL]);
        }
        if event.event_name == "change" {
            if site.owns(document, EXAMPLE, event) {
                document.panel_state.input.example = Some(event.input_value.clone());
                return Ok(());
            }
            if site.owns(document, EMAIL, event) {
                document
                    .panel_state
                    .input
                    .email
                    .clone_from(&event.input_value);
                return Ok(());
            }
            if site.owns(document, PASSWORD, event) {
                document
                    .panel_state
                    .input
                    .password
                    .clone_from(&event.input_value);
                return Ok(());
            }
            for (name, format, updates) in [
                (CURRENCY, amount_format(), &[CURRENCY_DISPLAY][..]),
                (PATTERN, code_format(), &[PATTERN_RAW, PATTERN_DISPLAY][..]),
                (VALIDATION, InputFormat::Float, &[][..]),
            ] {
                if site.owns(document, name, event) {
                    if format.display(&event.input_value).is_none() {
                        return site.refresh::<SERVER>(ctx, document, "Input", &[name]);
                    }
                    let state = &mut document.panel_state.input;
                    let value = match name {
                        CURRENCY => &mut state.currency,
                        PATTERN => &mut state.pattern,
                        _ => &mut state.validation,
                    };
                    value.clone_from(&event.input_value);
                    if updates.is_empty() {
                        return Ok(());
                    }
                    return site.refresh::<SERVER>(ctx, document, "Input", updates);
                }
            }
        }
        if site.owns(document, PHONE, event) && event.event_name == "change" {
            document.panel_state.input.phone = PhoneMask::raw(&event.input_value);
            return site.refresh::<SERVER>(
                ctx,
                document,
                "Input",
                &[PHONE, PHONE_RAW, PHONE_FORMATTED],
            );
        }
        if !matches!(event.event_name.as_str(), "submit" | "input" | "change")
            || !site.owns(document, INPUT, event)
        {
            return Err(input_error("Edit or submit the mounted text field"));
        }
        let state = &mut document.panel_state.input;
        state.draft.clone_from(&event.input_value);
        if event.event_name != "submit" {
            return Ok(());
        }
        state.submitted.clone_from(&event.input_value);
        state.submissions = state.submissions.saturating_add(1);
        site.refresh::<SERVER>(ctx, document, "Input", &[INPUT, STATUS, SUBMISSIONS])
    })?
}

struct LocalSubmit;
struct ServerSubmit;

#[foundation_ui_runtime::view_defaults(name = "submit_explorer_input")]
impl RenderPlatform for LocalSubmit {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        submit::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerSubmit {
    type State = String;
    type Input = String;
    const NAME: &'static str = "submit_explorer_input";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        submit::<true, _>(ctx, &event.state, &event)
    }
}

pub(super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerSubmit)
    } else {
        actions.register(LocalSubmit)
    }
}
