//! Verify `ColorPickerSheet` behavior across hosts.

mod dsl;
mod protocol;
mod spec;
#[cfg(all(feature = "server", not(feature = "desktop-headless-acceptance")))]
mod web;
