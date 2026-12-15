//! WHY: `theme_css` is the single CSS generator behind the `theme!{}` macro,
//! the `ThemeTokens` derive, and the runtime `Theme` builder — its output IS
//! the styling contract (spec-39 decision 021 / feature 09 §7).
//!
//! WHAT: the generated `:root` custom properties, the dark `@media` block with
//! explicit-vs-auto-derived values, per-category utility classes, and the
//! `auto_dark` luminance math (the worked example must hold exactly).
//!
//! HOW: build tokens via the runtime `Theme` builder (same path the macro
//! lowers to) and assert on the produced string.

use foundation_theme::{auto_dark, theme_css, GeneratedTheme, Theme, ThemeToken};

#[test]
fn root_custom_properties_and_utilities() {
    let theme = Theme::new()
        .color("primary", "#3b82f6", Some("#60a5fa"))
        .color("secondary", "#10b981", None)
        .spacing("md", "16px")
        .radius("sm", "4px")
        .shadow("soft", "0 1px 2px rgba(0,0,0,0.1)")
        .build();
    let css = theme.to_css();

    // Custom properties.
    assert!(css.contains("--color-primary: #3b82f6;"), "{css}");
    assert!(css.contains("--spacing-md: 16px;"));
    assert!(css.contains("--radius-sm: 4px;"));

    // Dark block: explicit override + auto-derived (~80% luminance).
    assert!(css.contains("@media (prefers-color-scheme: dark)"));
    assert!(css.contains("--color-primary: #60a5fa;"), "explicit dark");
    assert!(
        css.contains("--color-secondary: #0d9467;"),
        "auto dark: {css}"
    );

    // Per-category utility classes.
    assert!(css.contains(".bg-primary { background-color: var(--color-primary); }"));
    assert!(css.contains(".text-primary { color: var(--color-primary); }"));
    assert!(css.contains(".p-md { padding: var(--spacing-md); }"));
    assert!(css.contains(".m-md { margin: var(--spacing-md); }"));
    assert!(css.contains(".rounded-sm { border-radius: var(--radius-sm); }"));
    assert!(css.contains(".shadow-soft { box-shadow: var(--shadow-soft); }"));

    // Built-in utilities.
    assert!(css.contains(".flex { display: flex; }"));
    assert!(css.contains(".hidden { display: none; }"));

    // Generated calculable scales (token-scale design guide).
    // Ratio (opacity), step 5: endpoints + fine variants.
    assert!(css.contains(".opacity-0 { opacity: 0; }"));
    assert!(css.contains(".opacity-5 { opacity: 0.05; }"));
    assert!(css.contains(".opacity-50 { opacity: 0.50; }"));
    assert!(css.contains(".opacity-100 { opacity: 1; }"));
    assert!(!css.contains(".opacity-105"), "ratio scale stops at 100");
    // Percent (width/height), step 5.
    assert!(css.contains(".w-50 { width: 50%; }"));
    assert!(css.contains(".h-100 { height: 100%; }"));
    // Pixel grid (spacing/border/font-size) — bare class uses the primary unit.
    assert!(css.contains(".p-16 { padding: 16px; }"));
    assert!(css.contains(".border-2 { border-width: 2px; }"));
    assert!(css.contains(".text-16 { font-size: 16px; }"));
    // Enumerated (font-weight).
    assert!(css.contains(".font-700 { font-weight: 700; }"));

    // Unit-tagged variants: users pick the measured property.
    assert!(css.contains(".text-56-px { font-size: 56px; }"));
    assert!(css.contains(".text-56-rem { font-size: 56rem; }"));
    assert!(css.contains(".text-56-em { font-size: 56em; }"));
    assert!(css.contains(".text-56-vh { font-size: 56vh; }"));
    assert!(css.contains(".p-16-rem { padding: 16rem; }"));
    assert!(css.contains(".h-50-vh { height: 50vh; }"));
    assert!(css.contains(".w-50-vw { width: 50vw; }"));
    // Bare (Ratio/Pct) units get NO unit-tagged twin.
    assert!(!css.contains(".w-50-pct"), "percent is the bare default");
    assert!(!css.contains(".opacity-50-"), "ratio has no unit suffix");
}

#[test]
fn auto_dark_handles_both_hex_widths_and_rejects_non_hex() {
    // 6-digit: the canonical worked example.
    assert_eq!(auto_dark("#10b981").as_deref(), Some("#0d9467"));
    // 3-digit expands then darkens (#fff -> ff,ff,ff -> cc,cc,cc).
    assert_eq!(auto_dark("#fff").as_deref(), Some("#cccccc"));
    // Non-hex: no derivation.
    assert_eq!(auto_dark("rgba(0,0,0,0.1)"), None);
    assert_eq!(auto_dark("16px"), None);
}

#[test]
fn non_color_categories_get_no_dark_entry() {
    // Only spacing — the dark @media block must be absent entirely.
    let css = theme_css(&[ThemeToken::owned("md", "spacing", "16px", None)]);
    assert!(!css.contains("prefers-color-scheme"), "{css}");
}

#[test]
fn const_from_static_is_inspectable() {
    // What the `theme!{}` macro emits: a const-capable GeneratedTheme.
    static TOKENS: &[ThemeToken] = &[ThemeToken::from_static(
        "primary",
        "color",
        "#3b82f6",
        Some("#60a5fa"),
    )];
    const THEME: GeneratedTheme =
        GeneratedTheme::from_static(":root {\n  --color-primary: #3b82f6;\n}\n", TOKENS);
    assert_eq!(THEME.value("color", "primary"), Some("#3b82f6"));
    assert!(THEME.to_css().contains("--color-primary"));
    assert_eq!(THEME.tokens().len(), 1);
}

#[cfg(feature = "native-manifest")]
#[test]
fn native_manifest_uses_the_same_tokens_in_both_appearances() {
    let theme = foundation_theme::Theme::new()
        .color("primary", "#123456", Some("#abcdef"))
        .spacing("md", "16px")
        .radius("soft", "48px")
        .token("line-height", "display", "52px", None)
        .build();
    let manifest: serde_json::Value = serde_json::from_str(&theme.native_manifest()).unwrap();
    assert_eq!(manifest["text-primary"]["color"][1], "#abcdef");
    assert_eq!(manifest["p-md"]["padding"][0], "16px");
    assert_eq!(manifest["rounded-soft"]["border-radius"][0], "48px");
    assert_eq!(manifest["leading-display"]["line-height"][1], "52px");
    assert_eq!(manifest["max-w-full"]["max-width"][0], "100%");
    assert_eq!(manifest["max-h-full"]["max-height"][0], "100%");
    assert_eq!(manifest["justify-center"]["justify-content"][0], "center");
    assert!(theme.to_css().contains(".text-primary"));
    assert!(theme
        .to_css()
        .contains(".leading-display { line-height: var(--line-height-display); }"));
    assert!(theme.to_css().contains(".max-w-full { max-width: 100%; }"));
    assert!(theme.to_css().contains(".max-h-full { max-height: 100%; }"));
    assert!(theme
        .to_css()
        .contains(".justify-center { justify-content: center; }"));
}

// Why: An application can share native class styles without changing its browser theme.
// What: The added appearance values override only their matching native properties.
#[cfg(feature = "native-manifest")]
#[test]
fn native_class_styles_preserve_generated_utilities_and_browser_css() {
    let theme = foundation_theme::Theme::new()
        .color("primary", "#123456", Some("#abcdef"))
        .build();
    let browser_css = theme.to_css().to_owned();
    let theme = theme
        .with_native_manifest(
            r##"{
                "text-primary":{"color":["#222222","#eeeeee"]},
                "card":{"grid-columns":["3","3"],"background":["#ffffff","#212939"]}
            }"##,
        )
        .unwrap();
    let generated: std::collections::BTreeMap<
        String,
        std::collections::BTreeMap<&'static str, [String; 2]>,
    > = theme.native_utilities();
    assert_eq!(generated["text-primary"]["color"], ["#123456", "#abcdef"]);
    assert!(!generated.contains_key("card"));
    let native = theme.native_style_values();
    assert_eq!(native["text-primary"]["color"], ["#222222", "#eeeeee"]);
    assert_eq!(native["bg-primary"]["background"], ["#123456", "#abcdef"]);
    assert_eq!(native["card"]["grid-columns"], ["3", "3"]);
    assert_eq!(native["card"]["background"], ["#ffffff", "#212939"]);
    let manifest: foundation_theme::NativeStyleValues =
        serde_json::from_str(&theme.native_manifest()).unwrap();
    assert_eq!(manifest, native);
    assert_eq!(theme.to_css(), browser_css);
}
