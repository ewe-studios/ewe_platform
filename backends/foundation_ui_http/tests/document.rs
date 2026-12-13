use foundation_ui_http::{document, module_document, Html};

#[test]
fn document_builds_the_shell() {
    let page = document(
        Html::text("view"),
        "Greeting",
        "/assets/",
        "bundle.js",
        "const greet = () => 'hi';",
    );
    let markup = page.to_markup();
    assert!(markup.contains("<html lang=\"en\">"), "{markup}");
    assert!(markup.contains("<title>Greeting</title>"), "{markup}");
    assert!(markup.contains("href=\"/assets/theme.css\""), "{markup}");
    assert!(
        markup.contains("<main id=\"application\">view</main>"),
        "{markup}"
    );
    assert!(
        markup.contains("import '/assets/bundle.js';\nconst greet = () => 'hi';"),
        "{markup}"
    );
    assert!(!markup.contains("data-foundation-module"), "{markup}");
    assert!(!markup.contains("data-foundation-startup"), "{markup}");
}

#[test]
fn module_document_places_configuration_on_the_mount() {
    let page = module_document(
        Html::text("view"),
        "Example",
        "/assets/",
        "bundle.js",
        &[("data-foundation-module", "/assets/example.wasm?a=1&b=2")],
    );
    let markup = page.to_markup();
    assert!(markup.contains("<main id=\"application\" inert=\"\" data-foundation-module=\"/assets/example.wasm?a=1&amp;b=2\">view</main>"), "{markup}");
    assert!(
        markup.contains("role=\"status\">Loading Example…"),
        "{markup}"
    );
    assert!(markup.contains("hidden=\"\" role=\"alert\""), "{markup}");
    assert!(markup.contains("href=\"\">Retry</a>"), "{markup}");
    assert!(
        markup.contains("<script type=\"module\" src=\"/assets/bundle.js\"></script>"),
        "{markup}"
    );
    assert!(!markup.contains("import "), "{markup}");
}
