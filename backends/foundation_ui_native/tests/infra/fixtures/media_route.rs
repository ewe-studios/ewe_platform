//! Supply one shared view to the route and embedded frame tests.

use std::sync::Arc;

use foundation_context::Ctx;
use foundation_netio::shared::http::{SimpleMethod, SimpleResponse};
use foundation_ui_http::{Html, MediaHtmlRoute, ViewError};
use foundation_ui_native::{infrastructure::testing::ServerStub, NativeCore, NativePlatform};
use foundation_ui_runtime::{
    action::{ActionRegistry, ActionResult, Context, Interaction},
    html,
    view::{index_content, render_index, RenderPlatform, ViewIds},
};

pub(crate) const PRIMARY_NAME: &str = "media-primary";
pub(crate) const PRIMARY_TEXT: &str = "alternate media";
pub(crate) const SECONDARY_NAME: &str = "media-secondary";
pub(crate) const SECONDARY_TEXT: &str = "secondary content";

struct MediaView {
    remote: bool,
}

#[foundation_ui_runtime::view_defaults(name = "media_index")]
impl RenderPlatform for MediaView {
    async fn web(&self, ctx: &Context, _: Interaction<()>) -> ActionResult {
        let stream = if self.remote {
            html! { <MountStream endpoint="/updates" channel={1u64} shared="false" /> }
        } else {
            Html::new()
        };
        let view = html! {
            <Stack id="media-view">
                <Text id={PRIMARY_NAME}>{PRIMARY_TEXT}</Text>
                <Text id={SECONDARY_NAME}>{SECONDARY_TEXT}</Text>
                {stream}
            </Stack>
        };
        index_content(ctx, view).await
    }
}

pub(crate) fn context() -> Ctx {
    let ctx = Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system)
        .expect("install the fixture effects");
    ctx.store(ViewIds::range(1, u32::MAX));
    ctx
}

pub(crate) fn register_index(server: &ServerStub) {
    register_page(
        server,
        MediaHtmlRoute::new(|request: foundation_ui_http::ViewRequest| async move {
            render_index(&MediaView { remote: true }, &request.render_context())
                .await
                .map_err(|error| ViewError::Render(error.to_string()))
        })
        .with_document(|view| {
            foundation_ui_http::document(view, "Media route", "/assets/", "runtime.js", "")
        }),
    );
}

pub(crate) fn register_page<F, Fut>(server: &ServerStub, route: MediaHtmlRoute<F>)
where
    F: Fn(foundation_ui_http::ViewRequest) -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = Result<Html, ViewError>> + Send + 'static,
{
    let route = Arc::new(route);
    server
        .register_view(
            SimpleMethod::GET,
            "/",
            move |ctx, request| {
                let route = Arc::clone(&route);
                async move {
                    let (status, headers, body) = route.respond(&ctx, request).await?.into_parts();
                    let mut bytes = Vec::new();
                    if let Some(body) = body {
                        body.write_body(&mut bytes)?;
                    }
                    Ok::<_, ViewError>(SimpleResponse::new(status, headers, Arc::from(bytes)))
                }
            },
            false,
        )
        .expect("register the media index");
}

pub(crate) async fn embedded_frame(platform: NativePlatform) -> Vec<u8> {
    let mut actions = ActionRegistry::new();
    actions
        .register(MediaView { remote: false })
        .expect("register the embedded index");
    NativeCore::builder(platform, context(), actions)
        .build()
        .open_index::<MediaView>()
        .await
        .expect("open the embedded index")
}
