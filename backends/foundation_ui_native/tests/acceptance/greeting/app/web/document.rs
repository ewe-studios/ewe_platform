//! Wrap the rendered greeting view for the browser.

use crate::app::application::GreetingView;
use foundation_ui_http::{Html, ViewError, ViewRequest};
use foundation_ui_runtime::view::render_index;

pub(crate) async fn render(view: &GreetingView, request: ViewRequest) -> Result<Html, ViewError> {
    render_index(view, &request.render_context())
        .await
        .map_err(|error| ViewError::Render(error.to_string()))
}

pub(crate) fn document(view: Html, assets: &str, runtime: &str) -> Html {
    foundation_ui_http::document(
        view,
        "Greeting",
        assets,
        runtime,
        include_str!("bootstrap.js"),
    )
}
