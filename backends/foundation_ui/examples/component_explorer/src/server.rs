//! Serve the explorer from the standard Foundation HTTP host.

use std::{
    net::{SocketAddr, TcpListener},
    sync::Arc,
};

use foundation_context::{
    env::{EntropySourceExt, Env},
    Ctx,
};
use foundation_ui_http::{
    http::{
        get, native::handlers::static_asset::StaticAssetHandler, shared::app::HttpApp, Serve,
        ShutdownSignal,
    },
    serve_view, ActionRegistryRouteHandler, Html, MediaHtmlRoute, Response, ViewError, ViewRequest,
};
use foundation_ui_runtime::{
    action::{ActionResult, Context},
    state::{install_state_signer, HmacStateSigner, SignerEntry, StateConfig},
    view::MountedView,
};
use foundation_wasm_jsruntime::BROWSER_MODULES;

use crate::{
    catalog, collection, document as explorer_document, interrupt, language, message, order,
    settings, visuals, workspace,
};

mod live;
pub use crate::document::sessions::SessionConfig;
pub use live::LiveCatalog;

const ASSETS: &str = "/assets/";
const RUNTIME: &str = "foundation-ui-bootstrap.js";
const CATALOG_BROWSER_ENTRY: &str = r"
const mount = document.getElementById('application');
await globalThis.FoundationUiBootstrap.createApp({
    mount, view: 'explorer', initialRoute: '/catalog/frame'
}).boot();
mount.dataset.ready = 'true';
";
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

fn catalog_document(view: Html) -> Html {
    foundation_ui_http::document(
        view,
        "Component explorer",
        ASSETS,
        RUNTIME,
        CATALOG_BROWSER_ENTRY,
    )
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
    explorer_document::capture_mount(ctx, mount)
        .map_err(|error| ViewError::Render(error.to_string()))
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

/// Bound loopback listener, socket address, and configured Explorer HTTP app.
pub type LoopbackServer = (TcpListener, SocketAddr, HttpApp<Arc<dyn Serve>>);

/// Bind a loopback HTTP listener and construct the explorer server app.
///
/// # Errors
/// Return an error when `endpoint` is not loopback, fails to bind, or app setup fails.
pub fn bind_loopback(endpoint: &str) -> Result<LoopbackServer, ServerError> {
    let listener = TcpListener::bind(endpoint)?;
    let address = listener.local_addr()?;
    if !address.ip().is_loopback() {
        return Err("Use a loopback address for the component explorer".into());
    }
    let ctx = foundation_core::env::try_host()?;
    let app = app(ctx)?;
    Ok((listener, address, app))
}

/// Serve the explorer on `endpoint` until shut down.
///
/// # Errors
/// Return an error when binding or serving fails.
pub fn serve_loopback(endpoint: &str) -> Result<(), ServerError> {
    let (listener, address, app) = bind_loopback(endpoint)?;
    println!("READY http://{address}");
    app.server(&address.to_string())
        .serve_with_listener(&listener, &Arc::new(ShutdownSignal::new()));
    Ok(())
}

/// Register the explorer cases and their scoped actions.
///
/// # Errors
/// Return an error if the action or resource route cannot register.
pub fn app(ctx: Ctx) -> Result<HttpApp<Arc<dyn Serve>>, ServerError> {
    crate::install(&ctx);
    explorer_document::install_server(&ctx);
    ctx.store(explorer_document::WebReplaceChildren(Arc::new(
        |render_ctx, name, html| {
            foundation_ui_http::replace_named_children(render_ctx, name, html).map_err(|error| {
                foundation_errstacks::ErrorTrace::new(
                    foundation_ui_runtime::action::ActionError::new(
                        foundation_ui_wire::ErrorCode::ActionFailed,
                        error.to_string(),
                    ),
                )
            })
        },
    )));
    if !ctx.contains::<SignerEntry>() {
        let effects = ctx
            .get::<Env>()
            .ok_or(ViewError::MissingService("host environment"))?;
        let key = effects.entropy().fill_new()?;
        let signer = HmacStateSigner::new(key, StateConfig::default())?;
        install_state_signer(&ctx, Arc::new(signer));
    }
    let live = live::Announcements::new(&ctx)?;
    let mut app = HttpApp::with_context(ctx);
    app.router.at("/live", get(live))?;
    let catalog = MediaHtmlRoute::new(|request: ViewRequest| async move {
        catalog::initial_catalog(&request.render_context())
            .map_err(|error| ViewError::Render(error.to_string()))
    });
    app.router.at(
        "/",
        get(catalog
            .with_document(catalog_document)
            .with_mounted_view(capture_native_mount)),
    )?;
    app.router.at(
        "/catalog/frame",
        get(move |ctx, request, connection| {
            serve_view(ctx, request, connection, |request| async move {
                let ctx = request.render_context();
                catalog::initial_catalog_frame(&ctx)
                    .map_err(|error| ViewError::Render(error.to_string()))?;
                Ok(Response::frame(ctx))
            })
        }),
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
    mount_frame_cases(&mut app)?;
    for (name, content) in foundation_ui::stories::ExplorerMedia::directory().entries() {
        let path = format!("/explorer-media/{name}");
        let mime = match std::path::Path::new(name)
            .extension()
            .and_then(std::ffi::OsStr::to_str)
        {
            Some("svg") => "image/svg+xml",
            Some("jpg" | "jpeg") => "image/jpeg",
            Some("png") => "image/png",
            _ => return Err(format!("Unsupported image type for {path}").into()),
        };
        app.router
            .at(&path, get(StaticAssetHandler::new(content, mime)))?;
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

fn mount_frame_cases(app: &mut HttpApp<Arc<dyn Serve>>) -> Result<(), ServerError> {
    for case in settings::CASES {
        mount_frame_case(app, "settings", case.name, *case, settings::initial_frame)?;
    }
    for case in order::CASES {
        mount_frame_case(app, "forms", case.name, *case, order::initial_frame)?;
    }
    for case in workspace::CASES {
        mount_frame_case(app, "workspace", case.name, *case, workspace::initial_frame)?;
    }
    for case in collection::CASES {
        mount_frame_case(
            app,
            "collections",
            case.name,
            *case,
            collection::initial_frame,
        )?;
    }
    for case in visuals::CASES {
        mount_frame_case(app, "visuals", case.name, *case, visuals::initial_frame)?;
    }
    for case in interrupt::CASES {
        mount_frame_case(app, "dialogs", case.name, *case, interrupt::initial_frame)?;
    }
    for case in message::CASES {
        mount_frame_case(app, "messages", case.name, *case, message::initial_frame)?;
    }
    Ok(())
}

fn mount_frame_case<T: Copy + Send + Sync + 'static>(
    app: &mut HttpApp<Arc<dyn Serve>>,
    group: &str,
    name: &str,
    case: T,
    render: fn(&Context, T) -> ActionResult,
) -> Result<(), ServerError> {
    let path = format!("/{group}/{name}");
    let frame = format!("{path}/frame");
    app.router.at(
        &frame,
        get(move |ctx, request, connection| {
            serve_view(ctx, request, connection, move |request| async move {
                let context = request.render_context();
                render(&context, case).map_err(|error| ViewError::Render(error.to_string()))?;
                Ok(Response::frame(context))
            })
        }),
    )?;
    app.router.at(
        &path,
        get(move |ctx, request, connection| {
            let frame = frame.clone();
            serve_view(ctx, request, connection, move |_| async move {
                Ok(Response::html(frame_document(&frame)))
            })
        }),
    )?;
    Ok(())
}

fn frame_document(frame_path: &str) -> Html {
    let entry = format!(
        r"
const mount = document.getElementById('application');
await globalThis.FoundationUiBootstrap.createApp({{ mount, view: 'explorer', initialRoute: '{frame_path}' }}).boot();
mount.dataset.ready = 'true';
"
    );
    foundation_ui_http::document(Html::new(), "Component explorer", ASSETS, RUNTIME, &entry)
}
