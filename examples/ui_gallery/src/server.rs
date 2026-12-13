//! Serve the Gallery document and shared browser assets.

use crate::surface::GalleryIndex;
use foundation_ui_http::{Html, ViewError, ViewRequest};
use foundation_ui_runtime::view::render_index;

/// The browser route prefix for Gallery assets.
pub const ASSETS: &str = "/app/";
/// The runtime that presents the Gallery to its users.
pub const RUNTIME: &str = "bundle.js";
/// The runtime with the shared inspection tools.
pub const INSPECTION_RUNTIME: &str = "bundle.tools.js";
/// The module that runs SQLite in a dedicated browser worker.
pub const SQLITE_WORKER: &[u8] = include_bytes!("../web/sqlite-worker.js");
/// The browser file and storage effects used by the Gallery host.
pub const PLATFORM: &[u8] = include_bytes!("../web/platform.js");

/// Render the initial view for the selected browser mode.
///
/// # Errors
/// Returns a rendering error if the shared Gallery view cannot be lowered.
pub async fn render(request: ViewRequest) -> Result<Html, ViewError> {
    let remote = request
        .request
        .request_url
        .queries
        .as_ref()
        .and_then(|query| query.get("mode"))
        .is_some_and(|mode| mode == "remote");
    if !remote {
        return Ok(Html::new());
    }
    render_index(&GalleryIndex, &request.render_context())
        .await
        .map_err(|error| ViewError::Render(error.to_string()))
}

/// Wrap the initial view with the production runtime.
#[must_use]
pub fn document(view: Html) -> Html {
    wrap_document(view, RUNTIME)
}

/// Wrap the initial view with the inspection runtime.
#[must_use]
pub fn inspection_document(view: Html) -> Html {
    wrap_document(view, INSPECTION_RUNTIME)
}

fn wrap_document(view: Html, runtime: &str) -> Html {
    foundation_ui_http::document(
        view,
        "Gallery",
        ASSETS,
        runtime,
        include_str!("../web/bootstrap.js"),
    )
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
