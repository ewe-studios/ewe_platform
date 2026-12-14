//! Serve the explorer from the standard Foundation HTTP host.

use std::sync::Arc;

use foundation_context::Ctx;
use foundation_ui_http::{
    http::{get, native::handlers::static_asset::StaticAssetHandler, shared::app::HttpApp, Serve},
    ActionRegistryRouteHandler, Html, MediaHtmlRoute, ViewError, ViewRequest,
};
use foundation_ui_runtime::view::MountedView;
use foundation_wasm_jsruntime::BROWSER_MODULES;

use crate::language;

pub use crate::language::sessions::SessionConfig;

const ASSETS: &str = "/assets/";
const RUNTIME: &str = "foundation-ui-bootstrap.js";
const BROWSER_ENTRY: &str = r"
const mount = document.getElementById('application');
await globalThis.FoundationUiBootstrap.createApp({ mount, view: 'explorer' }).boot();
mount.dataset.ready = 'true';
";

type ServerError = Box<dyn std::error::Error + Send + Sync>;

/// Wrap the initial view with the standard browser assets.
#[must_use]
pub fn document(view: Html) -> Html {
    foundation_ui_http::document(view, "Component explorer", ASSETS, RUNTIME, BROWSER_ENTRY)
}

/// Render the case for the current web or native request.
///
/// # Errors
/// Return an error if the server cannot open a document for the request.
pub fn case_content(
    request: &ViewRequest,
    case: language::LanguageCase,
) -> Result<Html, ViewError> {
    language::initial_case(&request.render_context(), case)
        .map_err(|error| ViewError::Render(error.to_string()))
}

/// Attach this request's native mount to its explorer document.
/// # Errors
/// Returns an error if the request has no active language document.
pub fn capture_native_mount(ctx: &Ctx, mount: MountedView) -> Result<(), ViewError> {
    language::capture_mount(ctx, mount).map_err(|error| ViewError::Render(error.to_string()))
}

/// Return the browser styles used by the explorer.
#[must_use]
pub fn browser_theme() -> String {
    format!(
        "{}\n{}",
        foundation_ui_wire::vocab::CORE_CSS,
        include_str!("../web/explorer.css")
    )
}

/// Register the language cases and their scoped actions.
///
/// # Errors
/// Return an error if the action or resource route cannot register.
pub fn app(ctx: Ctx) -> Result<HttpApp<Arc<dyn Serve>>, ServerError> {
    crate::install(&ctx);
    language::install_server(&ctx);
    let mut app = HttpApp::with_context(ctx);
    let catalog = MediaHtmlRoute::new(|request: ViewRequest| async move {
        language::initial_catalog(&request.render_context())
            .map_err(|error| ViewError::Render(error.to_string()))
    });
    app.router.at(
        "/",
        get(catalog
            .with_document(document)
            .with_mounted_view(capture_native_mount)),
    )?;
    app.router
        .mount(ActionRegistryRouteHandler::new(crate::registry::<true>()?))?;
    for case in language::CASES {
        let route = MediaHtmlRoute::new(move |request: ViewRequest| async move {
            case_content(&request, *case)
        });
        app.router.at(
            &format!("/language/{}", case.name),
            get(route
                .with_document(document)
                .with_mounted_view(capture_native_mount)),
        )?;
    }
    for (name, contents) in BROWSER_MODULES {
        app.router.at(
            &format!("{ASSETS}{name}"),
            get(StaticAssetHandler::new(
                contents.as_bytes(),
                "text/javascript",
            )),
        )?;
    }
    app.router.at(
        &format!("{ASSETS}theme.css"),
        get(StaticAssetHandler::new(
            browser_theme().into_bytes(),
            "text/css",
        )),
    )?;
    Ok(app)
}
