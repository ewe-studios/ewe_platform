//! Submit a controlled text draft through the public `TextInput`.

use std::borrow::Cow;

use foundation_context::Ctx;
use foundation_ui::{
    components::{Button, TextInput},
    shared::phone_mask::PhoneMask,
};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use super::Site;

use crate::document::{input_error, with_state};

const INPUT: &str = "input-draft";
const PHONE: &str = "input-phone";
const PHONE_RAW: &str = "input-phone-raw";
const PHONE_FORMATTED: &str = "input-phone-formatted";
const RESET: &str = "input-reset";
const STATUS: &str = "input-status";
const SUBMISSIONS: &str = "input-submission-count";

#[derive(Debug, Default)]
pub(super) struct State {
    draft: String,
    phone: String,
    submitted: String,
    submissions: usize,
}

pub(super) fn title(ctx: &Ctx) -> Cow<'static, str> {
    foundation_i18n::text!(ctx, "Input")
}

pub(super) fn render<const SERVER: bool>(state: &State, ctx: &Ctx) -> Html {
    let label = foundation_i18n::text!(ctx, "Message draft");
    let action = if SERVER {
        typed_action_reference::<ServerSubmit, String>()
    } else {
        typed_action_reference::<LocalSubmit, String>()
    };
    let field = TextInput::new(INPUT, label.clone()).with_submit(action.clone());
    let field = if SERVER {
        field.with_action_state()
    } else {
        field
    };
    let mut input = field.render(state.draft.clone());
    let placeholder = foundation_i18n::text!(ctx, "Type a message");
    input
        .attributes
        .push(("placeholder".into(), placeholder.into()));
    input
        .attributes
        .push(("ewe:on:change".into(), action.clone().into()));
    let telephone = foundation_i18n::text!(ctx, "Phone number");
    let phone = TextInput::new(PHONE, telephone.clone())
        .with_phone_mask()
        .with_change(action.clone());
    let phone = if SERVER {
        phone.with_action_state()
    } else {
        phone
    };
    let phone = phone.render(state.phone.clone());
    let raw_label = foundation_i18n::text!(ctx, "Raw digits");
    let formatted_label = foundation_i18n::text!(ctx, "Formatted number");
    let raw = state.phone.clone();
    let formatted = PhoneMask::format(&raw);
    let reset = Button::new(RESET, foundation_i18n::text!(ctx, "Reset example"), action);
    let reset = if SERVER {
        reset.with_action_state()
    } else {
        reset
    }
    .render(true);
    let visible_label = foundation_ui_runtime::html! { <Text>{label}</Text> };
    let status = foundation_i18n::text!(
        ctx,
        "Last submitted text: {draft}",
        draft = state.submitted.as_str()
    );
    let submissions =
        foundation_i18n::text!(ctx, "Submissions: {count}", count = state.submissions);
    foundation_ui_runtime::html! {
        <Stack id="input-sample" align="start" spacing="12">
            {visible_label}{input}
            <Text id={STATUS}>{status}</Text>
            <Text id={SUBMISSIONS}>{submissions}</Text>
            <Stack class="explorer-form-field"><Text>{telephone}</Text>{phone}</Stack>
            <Stack class="explorer-form-field"><Text>{raw_label}</Text><Text id={PHONE_RAW}>{raw}</Text></Stack>
            <Stack class="explorer-form-field"><Text>{formatted_label}</Text><Text id={PHONE_FORMATTED}>{formatted}</Text></Stack>
            {reset}
        </Stack>
    }
}

fn submit<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Input")?;
        if site.owns(document, RESET, event) && event.event_name == "tap" {
            document.panel_state.input = State::default();
            return site.refresh::<SERVER>(
                ctx,
                document,
                "Input",
                &[
                    INPUT,
                    STATUS,
                    SUBMISSIONS,
                    PHONE,
                    PHONE_RAW,
                    PHONE_FORMATTED,
                ],
            );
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
