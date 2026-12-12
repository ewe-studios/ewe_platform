//! An HTML document shell that hosts a rendered view.

use crate::Html;

/// Wrap a rendered view in a complete HTML document.
///
/// The shell imports the runtime module first and the application module
/// second, so both share one module graph. `assets` is the asset prefix with a
/// trailing slash. `app_module` is the application's module source.
#[must_use]
pub fn document(
    view: Html,
    title: &'static str,
    assets: &str,
    runtime: &str,
    app_module: &str,
) -> Html {
    let css = format!("{assets}theme.css");
    let module = format!("import '{assets}{runtime}';\n{app_module}");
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
            element("title", &[], vec![Html::text(title)]),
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
