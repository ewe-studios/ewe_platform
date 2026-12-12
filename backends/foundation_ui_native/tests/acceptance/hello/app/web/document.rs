//! Wrap the rendered Hello view for the browser.

#[cfg(test)]
use crate::app::application::IndexView;
#[cfg(not(test))]
use super::application::IndexView;
use foundation_ui_http::{Html, ViewError, ViewRequest};
use foundation_ui_runtime::view::render_index;

pub(crate) async fn render(view: &IndexView, request: ViewRequest) -> Result<Html, ViewError> {
    render_index(view, &request.render_context())
        .await
        .map_err(|error| ViewError::Render(error.to_string()))
}

pub(crate) fn document(view: Html, assets: &str, runtime: &str) -> Html {
    foundation_ui_http::document(view, "Hello", assets, runtime, include_str!("hello.js"))
}
