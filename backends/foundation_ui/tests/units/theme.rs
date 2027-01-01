//! Verify standalone `foundation_ui` theme tokens and Web Cascading Style Sheets (CSS).

use foundation_ui::{
    components_css,
    theme::{self, css},
    web_css, COMPONENTS_CSS, NATIVE_THEME, NATIVE_THEME_JSON,
};

#[test]
fn standalone_foundation_ui_exposes_native_theme_tokens() {
    assert_ne!(NATIVE_THEME_JSON, "");
    assert!(NATIVE_THEME_JSON.trim_start().starts_with('{'));
    assert_eq!(NATIVE_THEME_JSON, theme::NATIVE_THEME_JSON);

    let manifest = css::parse_theme_manifest(NATIVE_THEME_JSON)
        .expect("Parse bundled NATIVE_THEME_JSON with foundation_ui::theme::css");
    assert!(
        manifest.keys().any(|name| name.starts_with("kit-")),
        "Bundled NATIVE_THEME_JSON must define kit-* component classes"
    );

    // Compiled static lookup table resolves component classes without Explorer.
    assert!(!NATIVE_THEME.is_empty());
    assert_eq!(NATIVE_THEME.len(), manifest.len());
    assert!(
        manifest
            .keys()
            .find(|name| name.starts_with("kit-"))
            .is_some_and(|name| NATIVE_THEME.class(name).is_some()),
        "Compiled NATIVE_THEME must resolve bundled kit-* classes"
    );
}

#[test]
fn standalone_foundation_ui_exposes_component_web_css_and_carousel_fix() {
    let shared = components_css();
    assert_eq!(shared, COMPONENTS_CSS);
    assert_ne!(shared, "");

    // Preserve the Carousel tooltip zero-specificity selector fix.
    assert!(
        shared.contains(":where(.gallery-shell .ewe-stack:has(> .desktop-overlay-trigger))"),
        "Shared components.css must preserve the Carousel tooltip specificity fix"
    );

    // Verify representative reusable component selectors live in foundation_ui.
    for selector in [
        ".progress-ring:not(canvas)",
        ".desktop-overlay-trigger",
        ".separator-horizontal",
        ".separator-vertical",
        ".separator-dashed",
        ".msg-retry-btn",
    ] {
        assert!(
            shared.contains(selector),
            "Shared components.css is missing selector '{selector}'"
        );
    }

    // Explorer-only shell rules must stay out of foundation_ui's shared component CSS.
    assert!(
        !shared.contains(".explorer-shell"),
        "Shared components.css must not include Explorer-only .explorer-shell rules"
    );
}

#[test]
fn standalone_web_css_includes_theme_modes_and_components_without_explorer() {
    let generated = web_css();

    assert!(
        generated.contains("@media (prefers-color-scheme: dark)"),
        "Standalone web_css() must emit dark-mode media queries"
    );
    assert!(
        generated.contains(":where(:root[data-theme=\"dark\"])"),
        "Standalone web_css() must emit explicit data-theme dark rules"
    );
    assert!(
        generated.contains(".kit-"),
        "Standalone web_css() must emit compiled kit-* theme classes"
    );
    assert!(
        generated.contains(".separator-horizontal"),
        "Standalone web_css() must include shared component CSS rules"
    );
    assert!(
        generated.contains(":where(.gallery-shell .ewe-stack:has(> .desktop-overlay-trigger))"),
        "Standalone web_css() must preserve the Carousel tooltip specificity fix"
    );
    assert!(
        !generated.contains("body:has(.explorer-shell)") && !generated.contains("#catalog-title"),
        "Standalone web_css() must not include Explorer-only shell.css rules"
    );

    let custom = theme::web_css_with_shell(".my-app-shell { padding: 12px; }");
    assert!(custom.contains(".my-app-shell { padding: 12px; }"));
    assert!(custom.contains(".separator-horizontal"));
}

#[cfg(feature = "web")]
#[test]
fn web_module_stylesheet_includes_core_theme_and_component_css() {
    let full = foundation_ui::web::stylesheet();
    assert!(
        full.contains(foundation_ui_wire::vocab::CORE_CSS),
        "foundation_ui::web::stylesheet() must include CORE_CSS"
    );
    assert!(
        full.contains(".kit-"),
        "foundation_ui::web::stylesheet() must include generated theme rules"
    );
    assert!(
        full.contains(".separator-horizontal"),
        "foundation_ui::web::stylesheet() must include shared component CSS"
    );
}
