//! Share the greeting application and its fixture server.

pub(crate) mod application;
#[cfg(not(feature = "greeting-desktop-only"))]
pub(crate) mod server;
#[cfg(not(feature = "greeting-desktop-only"))]
pub(crate) mod theme;
#[cfg(not(feature = "greeting-desktop-only"))]
pub(crate) mod web;
