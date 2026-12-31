//! Route each sample command through its active named preview or detail view.

use std::marker::PhantomData;

use crate::components::Button;
use foundation_errstacks::ErrorTrace;
use foundation_ui_runtime::{
    action::{
        ActionError, ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError,
    },
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use crate::stories::explorer::document::{input_error, with_state, Document};

use super::Site;

pub(super) fn with_class(mut node: Html, classes: &str) -> Html {
    add_classes(&mut node, classes);
    node
}

pub(super) fn add_classes(node: &mut Html, classes: &str) {
    if let Some((_, current)) = node
        .attributes
        .iter_mut()
        .find(|(name, _)| name.name() == Some("class"))
    {
        *current = format!("{} {classes}", current.as_ref()).into();
    } else {
        node.attributes
            .push(("class".into(), classes.to_owned().into()));
    }
}

pub(super) enum Update {
    None,
    Replace,
    Refresh(&'static [&'static str]),
}

pub(super) trait Family: Send + Sync + 'static {
    const ACTION: &'static str;

    fn change(
        document: &mut Document,
        key: &str,
        command: &str,
    ) -> Result<Update, ErrorTrace<ActionError>>;

    fn change_mobile(
        document: &mut Document,
        key: &str,
        command: &str,
    ) -> Result<Update, ErrorTrace<ActionError>> {
        Self::change(document, key, command)
    }
}

struct Local<F>(PhantomData<F>);
struct Server<F>(PhantomData<F>);

impl<F: Family> RenderPlatform for Local<F> {
    type State = ();
    type Input = String;
    const NAME: &'static str = F::ACTION;

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        apply::<false, F, _>(ctx, "", &event, false)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named mobile update immediately"
    )]
    async fn mobile(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        apply::<false, F, _>(ctx, "", &event, true)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named desktop update immediately"
    )]
    async fn desktop(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        apply::<false, F, _>(ctx, "", &event, false)
    }
}

impl<F: Family> RenderPlatform for Server<F> {
    type State = String;
    type Input = String;
    const NAME: &'static str = F::ACTION;

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named update immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        apply::<true, F, _>(ctx, &event.state, &event, false)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named mobile update immediately"
    )]
    async fn mobile(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        apply::<true, F, _>(ctx, &event.state, &event, true)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The action queues its named desktop update immediately"
    )]
    async fn desktop(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        apply::<true, F, _>(ctx, &event.state, &event, false)
    }
}

fn apply<const SERVER: bool, F: Family, S>(
    ctx: &Context,
    token: &str,
    event: &Interaction<S>,
    mobile: bool,
) -> ActionResult {
    let (key, command) = event
        .input_value
        .split_once('/')
        .ok_or_else(|| input_error("Choose a sample command"))?;
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, key)?;
        let target = if key == "Menu" && command.starts_with("edit:") {
            "edit"
        } else {
            command
        };
        if !matches!(event.event_name.as_str(), "tap" | "click")
            || !site.owns(document, &name(key, target), event)
        {
            return Err(input_error("Activate the named sample command"));
        }
        let update = if mobile {
            F::change_mobile(document, key, command)?
        } else {
            F::change(document, key, command)?
        };
        match update {
            Update::None => Ok(()),
            Update::Replace => site.replace::<SERVER>(ctx, document, key),
            Update::Refresh(names) => site.refresh::<SERVER>(ctx, document, key, names),
        }
    })?
}

pub(super) fn register<const SERVER: bool, F: Family>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(Server::<F>(PhantomData))
    } else {
        actions.register(Local::<F>(PhantomData))
    }
}

pub(super) fn action<const SERVER: bool, F: Family>() -> String {
    if SERVER {
        typed_action_reference::<Server<F>, String>()
    } else {
        typed_action_reference::<Local<F>, String>()
    }
}

pub(super) fn value(key: &str, command: &str) -> String {
    format!("{key}/{command}")
}

pub(super) fn name(key: &str, command: &str) -> String {
    if command == "reset" && matches!(key, "Alert" | "Tag") {
        return format!("sample-reset-{}", key.to_ascii_lowercase());
    }
    let mut id = String::new();
    for (offset, c) in key.char_indices() {
        if c.is_ascii_uppercase() && offset > 0 {
            id.push('-');
        }
        id.push(c.to_ascii_lowercase());
    }
    id.push('-');
    id.push_str(command);
    id
}

pub(super) fn button<const SERVER: bool, F: Family>(
    key: &str,
    command: &str,
    label: impl Into<foundation_ui_runtime::view::template_types::HtmlText>,
) -> Button {
    let button = Button::new(name(key, command), label, action::<SERVER, F>())
        .with_value(value(key, command));
    if SERVER {
        button.with_action_state()
    } else {
        button
    }
}
