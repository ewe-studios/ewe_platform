//! The shared Hello application and web document.

pub mod application;
#[cfg(not(feature = "hello-desktop-only"))]
pub mod theme;
pub mod web;
