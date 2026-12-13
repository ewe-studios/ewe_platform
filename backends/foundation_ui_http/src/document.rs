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
    let module = format!("import '{assets}{runtime}';\n{app_module}");
    shell(
        view,
        title,
        assets,
        &[("id", "application")],
        None,
        element("script", &[("type", "module")], vec![Html::text(module)]),
    )
}

/// Wrap a view in a document that loads an external browser runtime module.
///
/// The mount has the application identifier and the supplied configuration attributes.
#[must_use]
pub fn module_document(
    view: Html,
    title: &'static str,
    assets: &str,
    runtime: &str,
    configuration: &[(&'static str, &str)],
) -> Html {
    let runtime = format!("{assets}{runtime}");
    let mut mount = Vec::with_capacity(configuration.len() + 2);
    mount.extend([("id", "application"), ("inert", "")]);
    mount.extend_from_slice(configuration);
    shell(
        view,
        title,
        assets,
        &mount,
        Some(startup_status(title)),
        element(
            "script",
            &[("type", "module"), ("src", &runtime)],
            Vec::new(),
        ),
    )
}

fn startup_status(title: &str) -> Html {
    let loading = element(
        "p",
        &[("data-foundation-loading", ""), ("role", "status")],
        vec![Html::text(format!("Loading {title}…"))],
    );
    let failure = element(
        "section",
        &[
            ("data-foundation-failure", ""),
            ("hidden", ""),
            ("role", "alert"),
        ],
        vec![
            element(
                "p",
                &[],
                vec![Html::text(format!("{title} could not start."))],
            ),
            element("p", &[("data-foundation-error-detail", "")], Vec::new()),
            element(
                "p",
                &[],
                vec![Html::text(format!(
                    "Close other {title} tabs, then try again."
                ))],
            ),
            element("a", &[("href", "")], vec![Html::text("Retry")]),
        ],
    );
    element(
        "aside",
        &[("data-foundation-startup", "")],
        vec![loading, failure],
    )
}

fn shell(
    view: Html,
    title: &'static str,
    assets: &str,
    mount: &[(&'static str, &str)],
    startup: Option<Html>,
    script: Html,
) -> Html {
    let css = format!("{assets}theme.css");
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
    let mut body = Vec::with_capacity(3);
    body.extend(startup);
    body.extend([element("main", mount, vec![view]), script]);
    let body = element("body", &[], body);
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
