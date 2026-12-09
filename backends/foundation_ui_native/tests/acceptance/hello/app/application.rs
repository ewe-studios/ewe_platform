//! Define the shared Hello view and its named greeting update.

use foundation_context::Ctx;
use foundation_ui_runtime::{
    action::{prepare_messages, ActionRegistry, ActionResult, Context, Interaction, Origin, Scope},
    html,
    view::{full_view, place, template_types::Html, RenderPlatform, Target, ViewIds},
};
use foundation_ui_wire::{MessageT, MountSurface, PlacementKind};

#[path = "theme.rs"]
mod theme;
pub(crate) use theme::hello_theme;

pub(crate) const STREAM_ID: u64 = 1;
pub(crate) const LIVE_ROUTE: &str = "/live";
pub(crate) const SERVER_CARD: &str = "hello-server-content";
pub(crate) type Error = Box<dyn std::error::Error + Send + Sync>;

pub(crate) struct OpenHello<'a> {
    pub(crate) server: Option<(&'a str, &'a str)>,
}

impl OpenHello<'_> {
    pub(crate) fn view(&self) -> Html {
        let Some((greeting, card_name)) = self.server else {
            return greeting_card("hello", "shared-hello", "standalone-hello");
        };
        let local = greeting_card("hello", "local-hello", "hello-local-content");
        let remote = greeting_card(greeting, "shared-hello", card_name);
        html! {
            <Stack width="100%" height="100%" align="center">
                <Stack id="hello-local" width="100%" height="50%">{local}</Stack>
                <Stack id="hello-server" width="100%" height="50%">
                    {remote}
                    <MountStream endpoint={LIVE_ROUTE} channel={STREAM_ID} shared="false"/>
                </Stack>
            </Stack>
        }
    }
}

fn greeting_card(text: &str, label: &str, name: &str) -> Html {
    let label = greeting_label(text, label);
    html! {
        <Stack id={name} class="bg-hello-surface p-hello-gutter justify-center"
               width="100%" height="100%" align="center">
            <Stack class="bg-hello-shape rounded-hello-shape max-w-full max-h-full justify-center"
                   width="300" height="180" align="center">
                {label}
            </Stack>
        </Stack>
    }
}

fn greeting_label(text: &str, label: &str) -> Html {
    html! {
        <Text id={label} class="text-hello-ink text-hello-display leading-hello-display">{text}</Text>
    }
}

pub(crate) fn document(view: Html, asset_prefix: &str) -> Html {
    html! {
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <title>Hello</title>
                <link rel="stylesheet" href={format!("{asset_prefix}theme.css")}/>
            </head>
            <body>
                <main id="application">{view}</main>
                <script type="module" src={format!("{asset_prefix}hello.js")}></script>
            </body>
        </html>
    }
}

pub(crate) fn greeting_update(ctx: &Ctx, greeting: &str) -> Result<Vec<MessageT>, Error> {
    let render = Context::for_render_on(ctx.clone(), MountSurface::Native);
    place(
        &render,
        render.receiver(),
        PlacementKind::Swap,
        Target::Named("#shared-hello".into()),
        None,
        Some(greeting_label(greeting, "shared-hello")),
        None::<&()>,
    )?;
    Ok(prepare_messages(ctx, render.into_receiver().drain())?)
}

impl RenderPlatform for OpenHello<'static> {
    type State = ();
    type Input = String;
    const NAME: &'static str = "show_hello";

    fn origin() -> Option<Origin> {
        Some(Origin::Host)
    }

    fn scope() -> Scope {
        Scope::All
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "Use the normal action signature"
    )]
    async fn web(&self, ctx: &Context, _event: Interaction<()>) -> ActionResult {
        full_view(ctx, ctx.receiver(), &self.view(), None::<&()>)
    }
}

pub(crate) fn embedded_action() -> (Ctx, ActionRegistry) {
    let ctx = Ctx::host();
    ctx.store(ViewIds::range(1, u32::MAX));
    let mut actions = ActionRegistry::new();
    actions
        .register(OpenHello { server: None })
        .expect("register the shared view action");
    (ctx, actions)
}
