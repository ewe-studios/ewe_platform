//! Produce the application frames used by the Hello acceptance cases.

use std::sync::Arc;

use foundation_context::Ctx;
use foundation_netio::shared::http::{SimpleMethod, SimpleResponse};
use foundation_ui_http::MediaHtmlRoute;
use foundation_ui_native::{NativeCore, NativePlatform};
use foundation_ui_runtime::action::ActionRegistry;

use foundation_ui_native::test_infrastructure::{ServerStub, APP_ASSET_PREFIX};

#[path = "app/application.rs"]
pub(crate) mod application;
#[path = "app/web/document.rs"]
mod web;
pub(crate) use application::hello_theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HelloSurface {
    Browser,
    Native(NativePlatform),
}

pub(super) async fn define(platform: NativePlatform) -> Vec<u8> {
    render(
        platform,
        application::action_registry("hello", application::IndexSource::Embedded),
    )
    .await
}

async fn render(platform: NativePlatform, (ctx, actions): (Ctx, ActionRegistry)) -> Vec<u8> {
    NativeCore::builder(platform, ctx, actions)
        .build()
        .open_index::<application::IndexView>()
        .await
        .expect("run the native shared index action")
}

pub(super) fn register_index(server: &ServerStub, index: application::IndexView, hold: bool) {
    register_index_with_runtime(server, index, hold, "bundle.tools.js");
}

pub(super) fn register_index_with_runtime(
    server: &ServerStub,
    index: application::IndexView,
    hold: bool,
    runtime: &'static str,
) {
    let document: fn(foundation_ui_http::Html) -> foundation_ui_http::Html =
        if runtime == "bundle.js" {
            |view| web::document(view, APP_ASSET_PREFIX, "bundle.js")
        } else {
            |view| web::document(view, APP_ASSET_PREFIX, "bundle.tools.js")
        };
    let index = Arc::new(index);
    let route = Arc::new(
        MediaHtmlRoute::new(move |request| {
            let index = Arc::clone(&index);
            async move { web::render(&index, request).await }
        })
        .with_document(document),
    );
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
                    Ok::<_, foundation_ui_http::ViewError>(SimpleResponse::new(
                        status,
                        headers,
                        Arc::from(bytes),
                    ))
                }
            },
            hold,
        )
        .expect("register the Hello index");
}
