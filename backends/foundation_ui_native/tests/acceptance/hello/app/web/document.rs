//! Wrap the rendered Hello view for the browser.

use super::application::IndexView;
use foundation_ui_http::{Html, ViewError, ViewRequest};
use foundation_ui_runtime::view::render_index;

pub(crate) async fn render(view: &IndexView, request: ViewRequest) -> Result<Html, ViewError> {
    render_index(view, &request.render_context())
        .await
        .map_err(|error| ViewError::Render(error.to_string()))
}

pub(crate) fn document(view: Html, assets: &str, runtime: &str) -> Html {
    let css = format!("{assets}theme.css");
    // Evaluate the runtime and app boot in the same module graph. The runtime
    // installs custom elements on a microtask.
    let module = format!("import '{assets}{runtime}';\n{}", include_str!("hello.js"));
    let head = element(
        "head",
        &[],
        vec![
            element("meta", &[("charset", "utf-8")], Vec::new()),
            element(
                "meta",
                &[
                    ("name", "viewport"),
                    ("content", "width=device-width, initial-scale=1"),
                ],
                Vec::new(),
            ),
            element("title", &[], vec![Html::text("Hello")]),
            element("link", &[("rel", "stylesheet"), ("href", &css)], Vec::new()),
        ],
    );
    let body = element(
        "body",
        &[],
        vec![
            element("main", &[("id", "application")], vec![view]),
            element("script", &[("type", "module")], vec![Html::text(module)]),
        ],
    );
    element("html", &[("lang", "en")], vec![head, body])
}

// The document shell does not allocate node identifiers.
fn element(tag: &'static str, attributes: &[(&'static str, &str)], children: Vec<Html>) -> Html {
    Html {
        tag: Some(tag.into()),
        attributes: attributes
            .iter()
            .map(|&(key, value)| (key.into(), value.to_owned().into()))
            .collect(),
        children,
        ..Html::new()
    }
}
