//! Define the shared Hello view and its named greeting update.

use foundation_context::Ctx;
use foundation_ui_runtime::{
    action::{prepare_messages, ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, place, template_types::Html, RenderPlatform, Target, ViewIds},
};
use foundation_ui_wire::{MessageT, MountSurface, PlacementKind};

#[cfg(test)]
use super::theme;
#[cfg(not(test))]
#[path = "theme.rs"]
mod theme;
pub(crate) use theme::hello_theme;

pub(crate) const STREAM_ID: u64 = 1;
pub(crate) const LIVE_ROUTE: &str = "/live";
pub(crate) type Error = Box<dyn std::error::Error + Send + Sync>;

#[derive(Clone, Copy)]
pub(crate) enum IndexSource {
    Embedded,
    ServerBacked,
}

pub(crate) struct IndexView {
    greeting: String,
    source: IndexSource,
}

impl IndexView {
    pub(crate) fn new(greeting: impl Into<String>, source: IndexSource) -> Self {
        Self {
            greeting: greeting.into(),
            source,
        }
    }

    fn view(&self) -> Html {
        let local = greeting_card("hello", "local-hello", "hello-local-content");
        let greeting = greeting_card(&self.greeting, "shared-hello", "hello-server-content");
        let server = match self.source {
            IndexSource::Embedded => html! {
                <Stack id="hello-server" width="100%" height="50%">{greeting}</Stack>
            },
            IndexSource::ServerBacked => html! {
                <Stack id="hello-server" width="100%" height="50%">
                    {greeting}
                    <MountStream endpoint={LIVE_ROUTE} channel={STREAM_ID} shared="false"/>
                </Stack>
            },
        };
        html! {
            <Stack width="100%" height="100%" align="center">
                <Stack id="hello-local" width="100%" height="50%">{local}</Stack>
                {server}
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

#[foundation_ui_runtime::view_defaults(name = "show_hello")]
impl RenderPlatform for IndexView {
    async fn web(&self, ctx: &Context, _event: Interaction<()>) -> ActionResult {
        index_content(ctx, self.view()).await
    }
}

pub(crate) fn action_registry(greeting: &str, source: IndexSource) -> (Ctx, ActionRegistry) {
    let ctx = Ctx::host();
    ctx.store(ViewIds::range(1, u32::MAX));
    let mut actions = ActionRegistry::new();
    actions
        .register(IndexView::new(greeting, source))
        .expect("register the shared view action");
    (ctx, actions)
}
