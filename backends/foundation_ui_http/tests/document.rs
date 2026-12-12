use foundation_ui_http::{document, Html};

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
}
