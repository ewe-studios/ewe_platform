//! Select the host driver for each approved rendering platform.

#[cfg(not(feature = "greeting-desktop-only"))]
pub(crate) mod android;
pub(crate) mod desktop;
#[cfg(all(not(feature = "greeting-desktop-only"), target_os = "macos"))]
pub(crate) mod ios;
#[cfg(not(feature = "greeting-desktop-only"))]
pub(crate) mod web;
