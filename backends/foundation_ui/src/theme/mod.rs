//! Shared native theme tokens and component Web Cascading Style Sheets (CSS).
//!
//! Any application that depends on `foundation_ui` receives the default
//! `NATIVE_THEME_JSON` manifest, the compiled `NATIVE_THEME` lookup table,
//! the reusable `COMPONENTS_CSS` rules, and the deterministic Web CSS
//! generator without importing `component_explorer`.

use alloc::string::String;

pub mod css;

/// Bundled native style manifest for shared `foundation_ui` components.
pub const NATIVE_THEME_JSON: &str = include_str!("native-theme.json");

/// Shared Web Cascading Style Sheets (CSS) rules for reusable `foundation_ui` components.
pub const COMPONENTS_CSS: &str = include_str!("components.css");

include!(concat!(env!("OUT_DIR"), "/native_theme.rs"));

/// Return the shared Web Cascading Style Sheets (CSS) rules for reusable components.
#[must_use]
pub const fn components_css() -> &'static str {
    COMPONENTS_CSS
}

/// Generate the standalone Web Cascading Style Sheets (CSS) stylesheet for `foundation_ui`.
///
/// The returned stylesheet compiles [`NATIVE_THEME_JSON`] for Light and Dark modes
/// and appends [`COMPONENTS_CSS`].
///
/// # Panics
/// Panics only if the bundled [`NATIVE_THEME_JSON`] fails validation.
#[must_use]
pub fn web_css() -> String {
    css::generate_stylesheet(NATIVE_THEME_JSON, "", COMPONENTS_CSS)
        .expect("Bundled NATIVE_THEME_JSON must parse cleanly")
}

/// Generate a Web Cascading Style Sheets (CSS) stylesheet with application `shell_css`.
///
/// The returned stylesheet compiles [`NATIVE_THEME_JSON`] for Light and Dark modes,
/// inserts `shell_css`, and appends [`COMPONENTS_CSS`].
///
/// # Panics
/// Panics only if the bundled [`NATIVE_THEME_JSON`] fails validation.
#[must_use]
pub fn web_css_with_shell(shell_css: &str) -> String {
    css::generate_stylesheet(NATIVE_THEME_JSON, shell_css, COMPONENTS_CSS)
        .expect("Bundled NATIVE_THEME_JSON must parse cleanly")
}
