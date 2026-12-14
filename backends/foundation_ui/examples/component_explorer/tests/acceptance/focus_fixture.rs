use std::sync::Arc;

use foundation_ui_http::{
    http::{get, post, shared::app::HttpApp, Serve},
    ActionRegistryRouteHandler, MediaHtmlRoute, ViewError, ViewRequest,
};
use foundation_ui_runtime::{
    action,
    action::{ActionRegistry, ActionResult, Context, Interaction, Origin},
    view::{index_content, place, render_index, RenderPlatform, Target},
};
use foundation_ui_wire::PlacementKind;

const START: &str = r"
const mount = document.getElementById('application');
await globalThis.FoundationUiBootstrap.createApp({
  mount, view: 'focus-contract', transport: { http: '/focus-action' }
}).boot();
mount.dataset.ready = 'true';
";

struct FocusFixture;

#[foundation_ui_runtime::view_defaults(name = "focus_fixture")]
impl RenderPlatform for FocusFixture {
    fn origin() -> Option<Origin> {
        Some(Origin::Server)
    }

    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        index_content(
            ctx,
            foundation_ui_runtime::html! {
                <Stack>
                    <Button id="test-command">{"Test command"}</Button>
                    <Button id="disable-command" on:tap={disable_command}>{"Disable command"}</Button>
                </Stack>
            },
        )
        .await
    }
}

#[action(server)]
async fn disable_command(ctx: &Context, _event: Interaction<()>) -> ActionResult {
    place(
        ctx,
        ctx.receiver(),
        PlacementKind::Swap,
        Target::Named("#test-command".into()),
        None,
        Some(
            foundation_ui_runtime::html! { <Button id="test-command" enabled={false}>{"Disabled command"}</Button> },
        ),
        None::<&()>,
    )
}

pub(super) fn mount(app: &mut HttpApp<Arc<dyn Serve>>) {
    let route = MediaHtmlRoute::new(|request: ViewRequest| async move {
        render_index(&FocusFixture, &request.render_context())
            .await
            .map_err(|error| ViewError::Render(error.to_string()))
    });
    app.router
        .at(
            "/focus-contract",
            get(route.with_document(|view| {
                foundation_ui_http::document(
                    view,
                    "Focus contract",
                    "/assets/",
                    "foundation-ui-bootstrap.js",
                    START,
                )
            })),
        )
        .unwrap();
    let mut registry = ActionRegistry::new();
    registry.register(disable_command).unwrap();
    app.router
        .at(
            "/focus-action",
            post(ActionRegistryRouteHandler::new(registry)),
        )
        .unwrap();
}
