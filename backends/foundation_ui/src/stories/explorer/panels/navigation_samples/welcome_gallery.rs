//! Render the Kit `Welcome` (Introduction) article gallery with selectable text and link inspection.

use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin, RegistrationError},
    view::{template_types::Html, typed_action_reference, RenderPlatform},
};

use crate::{
    components::navigation::{Welcome, WELCOME_LINKS},
    stories::explorer::{
        document::input_error,
        document::with_state,
        panels::Site,
    },
};

#[derive(Debug, Default)]
pub(in super::super) struct Gallery {
    last_link: Option<&'static str>,
}

struct LocalWelcome;
struct ServerWelcome;

#[foundation_ui_runtime::view_defaults(name = "inspect_explorer_welcome_link")]
impl RenderPlatform for LocalWelcome {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The link inspection records the destination immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<()>) -> ActionResult {
        handle::<false, _>(ctx, "", &event)
    }
}

impl RenderPlatform for ServerWelcome {
    type State = String;
    type Input = String;
    const NAME: &'static str = "inspect_explorer_welcome_link";

    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "The link inspection records the destination immediately"
    )]
    async fn web(&self, ctx: &Context, event: Interaction<String>) -> ActionResult {
        handle::<true, _>(ctx, &event.state, &event)
    }
}

pub(in super::super) fn register<const SERVER: bool>(
    actions: &mut ActionRegistry,
) -> Result<(), RegistrationError> {
    if SERVER {
        actions.register(ServerWelcome)
    } else {
        actions.register(LocalWelcome)
    }
}

fn action<const SERVER: bool>() -> String {
    if SERVER {
        typed_action_reference::<ServerWelcome, String>()
    } else {
        typed_action_reference::<LocalWelcome, String>()
    }
}

fn handle<const SERVER: bool, T>(
    ctx: &Context,
    token: &str,
    event: &Interaction<T>,
) -> ActionResult {
    with_state::<SERVER, _>(ctx, token, |document, _| {
        let site = Site::for_panel(document, "Welcome")?;
        if !matches!(event.event_name.as_str(), "tap" | "click") {
            return Err(input_error("Inspect a Welcome link"));
        }
        let Some(spec) = WELCOME_LINKS
            .iter()
            .find(|spec| spec.href == event.input_value && site.owns(document, spec.id, event))
        else {
            return Err(input_error("Choose a Welcome link"));
        };
        document.panel_state.navigation.welcome_gallery.last_link = Some(spec.href);
        site.replace::<SERVER>(ctx, document, "Welcome")
    })?
}

impl Gallery {
    pub(in super::super) fn render<const SERVER: bool>(&self) -> Html {
        Welcome::new("welcome-sample", "welcome-scroll")
            .with_utility_classes("kit-welcome-page")
            .with_scroll_classes("kit-welcome-scroll")
            .render_introduction(&action::<SERVER>(), SERVER, self.last_link)
    }
}
