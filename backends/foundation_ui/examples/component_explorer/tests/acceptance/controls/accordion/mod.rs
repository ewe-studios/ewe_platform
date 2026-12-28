//! Verify Accordion behavior across simulated desktop and live web delivery modes.

#[cfg(feature = "desktop-headless-acceptance")]
mod desktop;
#[cfg(feature = "desktop-headless-acceptance")]
#[path = "../../../infra/simulated_accordion.rs"]
mod driver;
mod dsl;
mod protocol;
mod spec;
#[cfg(all(feature = "server", not(feature = "desktop-headless-acceptance")))]
mod web;
