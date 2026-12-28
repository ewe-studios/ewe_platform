//! Exercise the shared Radio and Radio Group examples across desktop and web hosts.

#[cfg(feature = "desktop-headless-acceptance")]
mod desktop;
mod dsl;
#[cfg(feature = "desktop-headless-acceptance")]
mod infra;
mod protocol;
mod spec;
#[cfg(all(feature = "server", not(feature = "desktop-headless-acceptance")))]
mod web;
