//! Verify Calendar behavior across simulated desktop and live web delivery modes.

#[cfg(feature = "desktop-headless-acceptance")]
mod desktop;
#[cfg(feature = "desktop-headless-acceptance")]
mod driver;
mod dsl;
mod protocol;
mod spec;
#[cfg(all(feature = "server", not(feature = "desktop-headless-acceptance")))]
mod web;
