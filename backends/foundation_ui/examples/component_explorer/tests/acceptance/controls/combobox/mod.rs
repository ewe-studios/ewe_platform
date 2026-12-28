//! Verify Combobox behavior through the shared executable specification.

#[cfg(all(feature = "server", not(feature = "desktop-headless-acceptance")))]
mod android;
mod dsl;
#[cfg(all(feature = "ios-acceptance", target_os = "macos"))]
mod ios;
mod protocol;
mod spec;
#[cfg(all(feature = "server", not(feature = "desktop-headless-acceptance")))]
mod web;
