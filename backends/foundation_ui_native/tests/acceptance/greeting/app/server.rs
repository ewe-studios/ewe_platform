//! Serve the greeting application to each host.

use std::sync::Arc;

use foundation_netio::shared::http::{SimpleMethod, SimpleResponse};
use foundation_ui_http::MediaHtmlRoute;
use foundation_ui_native::infrastructure::testing::{ServerStub, APP_ASSET_PREFIX};
use foundation_wasm_jsruntime::{DirectoryData, Embedded};

use super::{application, web};

pub(crate) fn register_index(server: &ServerStub, runtime: &'static str) {
    let index = Arc::new(application::GreetingView::new());
    let document: fn(foundation_ui_http::Html) -> foundation_ui_http::Html =
        if runtime == "bundle.js" {
            |view| web::document::document(view, APP_ASSET_PREFIX, "bundle.js")
        } else {
            |view| web::document::document(view, APP_ASSET_PREFIX, "bundle.tools.js")
        };
    let route = Arc::new(
        MediaHtmlRoute::new(move |request| {
            let index = Arc::clone(&index);
            async move { web::document::render(&index, request).await }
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
            false,
        )
        .expect("register the greeting index");
}

pub(crate) async fn register_assets(server: &ServerStub, runtime: &str) {
    let source = Embedded
        .read_utf8_for(runtime)
        .unwrap_or_else(|| panic!("the embedded runtime has no {runtime}"));
    server
        .register_asset(runtime, "text/javascript", source)
        .expect("register the browser runtime");
    server
        .register_asset(
            "theme.json",
            "application/json",
            super::theme::greeting_theme()
                .native_manifest()
                .into_bytes(),
        )
        .expect("register the fixture theme");
    let status = server
        .prepare_asset("theme.css", "text/css", stylesheet().into_bytes())
        .await
        .expect("prepare the fixture stylesheet");
    assert_eq!(
        status,
        foundation_ui_native::infrastructure::testing::Status::NoContent
    );
}

pub(crate) fn stylesheet() -> String {
    let theme = super::theme::greeting_theme();
    format!(
        "html,body,#application{{height:100%;margin:0;font-family:system-ui,sans-serif}}
*,*::before,*::after{{box-sizing:border-box}}
{}
{}",
        foundation_ui_wire::vocab::CORE_CSS,
        theme.to_css(),
    )
}
