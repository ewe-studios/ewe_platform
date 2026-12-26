//! Thin platform host wrapper around [`foundation_ui::stories::explorer`].

pub use foundation_ui::stories::explorer::{
    CalendarToday, EXPLORER_NATIVE_THEME, NATIVE_THEME_JSON, REFERENCE_PANELS, catalog, collection,
    document, install, interrupt, language, media, message, order, panels, registry, settings,
    visuals, workspace,
};

#[cfg(feature = "desktop")]
pub mod desktop_assets;
#[cfg(feature = "desktop")]
pub mod desktop_runner;
#[cfg(all(feature = "server", not(target_family = "wasm")))]
pub mod server;
pub mod table_export;
