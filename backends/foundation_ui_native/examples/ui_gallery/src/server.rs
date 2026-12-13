//! Serve the Gallery document and shared browser assets.

use crate::surface::GalleryIndex;
use foundation_ui_http::{http::SimpleUrl, Html, ViewError, ViewRequest};
use foundation_ui_runtime::view::render_index;

mod host;

pub use host::{app, wasm_dir, HostConfig};

/// The browser route prefix for Gallery assets.
pub const ASSETS: &str = "/app/";
/// The runtime that presents the Gallery to its users.
pub const RUNTIME: &str = "bundle.js";
/// The runtime with the shared inspection tools.
pub const INSPECTION_RUNTIME: &str = "bundle.tools.js";
/// Module used by the browser database worker.
pub const SQLITE_WORKER_MODULE: &str = crate::SQLITE_WORKER_FILE;
/// WebAssembly file loaded by the browser database worker module.
pub const SQLITE_WORKER_WASM: &str = "rusqlite_bg.wasm";

/// Render the initial view for the selected browser mode.
///
/// # Errors
/// Returns a rendering error if the shared Gallery view cannot be lowered.
pub async fn render(request: ViewRequest) -> Result<Html, ViewError> {
    if !remote_mode(&request.request.request_url) {
        return Ok(Html::new());
    }
    render_index(&GalleryIndex, &request.render_context())
        .await
        .map_err(|error| ViewError::Render(error.to_string()))
}

fn remote_mode(url: &SimpleUrl) -> bool {
    url.queries
        .as_ref()
        .and_then(|query| query.get("mode"))
        .is_some_and(|mode| mode == "remote")
}

/// Wrap the initial view with the production runtime.
#[must_use]
pub fn document(view: Html, url: &SimpleUrl) -> Html {
    wrap_document(view, url, RUNTIME)
}

/// Wrap the initial view with the inspection runtime.
#[must_use]
pub fn inspection_document(view: Html, url: &SimpleUrl) -> Html {
    wrap_document(view, url, INSPECTION_RUNTIME)
}

fn wrap_document(view: Html, url: &SimpleUrl, runtime: &str) -> Html {
    let remote = remote_mode(url);
    let mut configuration = vec![
        ("data-foundation-view", "gallery"),
        ("data-foundation-module", "/app/gallery.wasm"),
        ("data-foundation-bindings", "/app/bindings.js"),
        ("data-foundation-start", "init_gallery_host"),
        ("data-foundation-open", "host:gallery_open"),
        ("data-foundation-update", "host:gallery_draw"),
        ("data-foundation-change-event", "gallery-state"),
        ("data-gallery-mode", if remote { "remote" } else { "local" }),
    ];
    if remote {
        configuration.push(("data-foundation-initial-route", url.url.as_str()));
    }
    foundation_ui_http::module_document(view, "Gallery", ASSETS, runtime, &configuration)
}

/// Assemble the base Foundation and Gallery styles.
#[must_use]
pub fn stylesheet() -> String {
    format!(
        "{}\n{}\n{}",
        foundation_ui_wire::vocab::CORE_CSS,
        include_str!("../web/gallery.css").replace(":root[data-theme=\"dark\"]", ".gallery-dark"),
        include_str!("../web/surface.css"),
    )
}
