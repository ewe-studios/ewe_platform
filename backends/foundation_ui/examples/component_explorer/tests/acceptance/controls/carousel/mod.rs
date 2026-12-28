//! Run the same Carousel examples across simulated desktop and live web modes.
#[cfg(feature = "desktop-headless-acceptance")]
mod desktop;
mod dsl;
#[cfg(feature = "desktop-headless-acceptance")]
mod infra;
mod protocol;
mod spec;
#[cfg(all(feature = "server", not(feature = "desktop-headless-acceptance")))]
mod web;
