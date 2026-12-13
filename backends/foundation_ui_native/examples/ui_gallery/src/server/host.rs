//! Register the standalone browser routes and the optional Server gallery.

mod upstream;

use std::{
    io,
    num::NonZeroU32,
    path::{Path, PathBuf},
    sync::Arc,
};

use foundation_netio::shared::http::SimpleResponse;
use foundation_ui_http::{
    http::{
        native::{
            handlers::{
                buffered::BufferedResponse,
                static_asset::StaticAssetHandler,
                static_file::{StaticFileConfig, StaticFileHandler},
            },
            writer::{send_not_found, send_server_error},
        },
        shared::app::HttpApp,
        Ctx, Serve, SimpleHeader, SimpleHeaders, SimpleIncomingRequest, Status,
    },
    DocumentIsolation, MediaHtmlRoute,
};
use foundation_wasm_jsruntime::{DirectoryData, Embedded};
use url::Url;

use super::{
    document, render, stylesheet, ASSETS, RUNTIME, SQLITE_WORKER_MODULE, SQLITE_WORKER_WASM,
};
use upstream::Upstream;

type Error = Box<dyn std::error::Error + Send + Sync>;

/// Sources and settings for the standalone Gallery host.
#[derive(Debug)]
pub struct HostConfig {
    /// Directory with the built browser application and database worker.
    pub wasm_dir: PathBuf,
    /// Snapshot source. Without a source, the Server group is empty.
    pub snapshot_endpoint: Option<Url>,
    /// Deepest folder the browser scans below the selected folder.
    pub folder_depth: Option<u32>,
    /// Maximum time for a request to the Server gallery, in milliseconds.
    pub request_timeout_ms: Option<NonZeroU32>,
}

/// Find the browser artifacts from the environment or the build script's default path.
#[must_use]
pub fn wasm_dir() -> PathBuf {
    std::env::var_os("EWE_GALLERY_WASM_DIR").map_or_else(
        || {
            option_env!("EWE_STAGED_RESOURCES").map_or_else(
                || Path::new(env!("OUT_DIR")).join("resources/web"),
                PathBuf::from,
            )
        },
        PathBuf::from,
    )
}

/// Build the Foundation application with its browser and Server routes.
///
/// # Errors
/// Returns an error for missing effects or artifacts, invalid settings, or an invalid route.
pub fn app(ctx: Ctx, config: &HostConfig) -> Result<HttpApp<Arc<dyn Serve>>, Error> {
    if ctx.get::<foundation_core::env::Env>().is_none() {
        return Err(foundation_context::env::EnvError::Missing.into());
    }
    let mut app = HttpApp::with_context(ctx);
    let router = &mut app.router;
    let route = MediaHtmlRoute::new(render)
        .with_request_document(document)
        .with_document_isolation(DocumentIsolation::RequireCorp);
    let depth = config.folder_depth;
    let index = move |ctx: Ctx, request: SimpleIncomingRequest, conn| {
        if let Some(location) = depth.and_then(|depth| folder_depth_url(&request, depth)) {
            let response = SimpleResponse::new(
                Status::TemporaryRedirect,
                SimpleHeaders::from([(SimpleHeader::LOCATION, vec![location])]),
                [],
            );
            return match BufferedResponse::new(response) {
                Ok(response) => response.send(ctx, conn),
                Err(error) => {
                    tracing::error!(%error, "Could not write the Gallery folder depth redirect");
                    send_server_error(conn, None, &ctx)
                }
            };
        }
        route.serve(ctx, request, conn)
    };
    router.at("/", foundation_ui_http::http::get(index))?;

    let runtime = Embedded
        .read_utf8_for(RUNTIME)
        .ok_or("Missing the Foundation browser runtime")?;
    let embedded: [(&str, &str, Arc<[u8]>); 2] = [
        (RUNTIME, "text/javascript", runtime.into()),
        ("theme.css", "text/css", stylesheet().into_bytes().into()),
    ];
    for (file, kind, body) in embedded {
        router.at(
            &format!("{ASSETS}{file}"),
            foundation_ui_http::http::get(StaticAssetHandler::new(body, kind)),
        )?;
    }
    for file in ["bindings.js", "gallery.wasm", SQLITE_WORKER_WASM] {
        let path = config.wasm_dir.join(file);
        require_file(&path)?;
        router.at(
            &format!("{ASSETS}{file}"),
            foundation_ui_http::http::get(StaticFileHandler::file(
                path,
                StaticFileConfig::default(),
            )),
        )?;
    }
    let worker = config.wasm_dir.join(SQLITE_WORKER_MODULE);
    require_file(&worker)?;
    router.at(
        &format!("{ASSETS}{SQLITE_WORKER_MODULE}"),
        foundation_ui_http::http::get(
            StaticFileHandler::file(worker, StaticFileConfig::default()).with_worker_isolation(),
        ),
    )?;

    let upstream = config
        .snapshot_endpoint
        .clone()
        .map(|endpoint| Upstream::new(endpoint, config.request_timeout_ms.map(NonZeroU32::get)))
        .transpose()?;
    let (empty, unchanged) = empty_snapshot()?;
    let snapshot_upstream = upstream.clone();
    let snapshot = move |ctx: Ctx, request: SimpleIncomingRequest, conn| {
        let path = request.request_url.path();
        let is_snapshot = path
            .strip_prefix("/api/gallery/")
            .and_then(|path| path.strip_suffix("/snapshot"))
            .is_some_and(|gallery| !gallery.is_empty() && !gallery.contains('/'));
        if !is_snapshot {
            return send_not_found(conn, &ctx);
        }
        if let Some(upstream) = &snapshot_upstream {
            return upstream.snapshot(ctx, request, conn);
        }
        if request
            .headers
            .get(&SimpleHeader::IF_NONE_MATCH)
            .is_some_and(|tags| tags.iter().any(|value| value == EMPTY_VALIDATOR))
        {
            unchanged.send(ctx, conn)
        } else {
            empty.send(ctx, conn)
        }
    };
    router.at("/api/gallery/*", foundation_ui_http::http::get(snapshot))?;
    if let Some(upstream) = upstream {
        let image = move |ctx, request, conn| upstream.image(ctx, request, conn);
        router.at("/images/*", foundation_ui_http::http::get(image))?;
    }
    Ok(app)
}

fn folder_depth_url(request: &SimpleIncomingRequest, depth: u32) -> Option<String> {
    let query = request
        .request_url
        .url
        .split_once('?')
        .map_or("", |(_, query)| query);
    let pairs = url::form_urlencoded::parse(query.as_bytes());
    if pairs.clone().any(|(name, _)| name == "folder-depth") {
        return None;
    }
    let mut query = url::form_urlencoded::Serializer::new(String::new());
    query.extend_pairs(pairs);
    query.append_pair("folder-depth", &depth.to_string());
    Some(format!("/?{}", query.finish()))
}

const EMPTY_VALIDATOR: &str = "\"gallery-empty\"";
type Snapshot = BufferedResponse<&'static [u8]>;

fn empty_snapshot() -> Result<(Snapshot, Snapshot), String> {
    let mut headers = SimpleHeaders::from([
        (SimpleHeader::ETAG, vec![EMPTY_VALIDATOR.into()]),
        (SimpleHeader::CACHE_CONTROL, vec!["no-store".into()]),
    ]);
    let unchanged = BufferedResponse::new(SimpleResponse::new(
        Status::NotModified,
        headers.clone(),
        &[][..],
    ))?;
    headers.insert(SimpleHeader::CONTENT_TYPE, vec!["application/json".into()]);
    let empty = BufferedResponse::new(SimpleResponse::new(
        Status::OK,
        headers,
        br#"{"images":[]}"#.as_slice(),
    ))?;
    Ok((empty, unchanged))
}

fn require_file(path: &Path) -> io::Result<()> {
    if path.is_file() {
        return Ok(());
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        format!(
            "Missing Gallery artifact {}. Run ewe_ui browser-prepare for ui_gallery",
            path.display()
        ),
    ))
}
