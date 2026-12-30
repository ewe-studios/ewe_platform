//! Verify Combobox behavior through the shared executable specification.

#[cfg(feature = "android-acceptance")]
mod android;
mod dsl;
#[cfg(all(feature = "ios-acceptance", target_os = "macos"))]
mod ios;
mod protocol;
mod spec;
#[cfg(feature = "server")]
mod web;
