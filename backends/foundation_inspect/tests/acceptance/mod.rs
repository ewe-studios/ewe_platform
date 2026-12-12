//! Executable interface inspection scenarios.

mod em_dash_overuse;
mod skipped_heading;

#[path = "../protocol_drivers/mod.rs"]
mod protocol_drivers;

#[cfg(all(feature = "browser-tests", not(target_family = "wasm")))]
mod browser_heading_collection;

#[cfg(all(feature = "browser-tests", not(target_family = "wasm")))]
mod browser_live_edit;

#[cfg(all(feature = "browser-tests", not(target_family = "wasm")))]
mod delivery;

#[cfg(all(feature = "browser-tests", not(target_family = "wasm")))]
mod package_delivery;

#[cfg(all(feature = "browser-tests", not(target_family = "wasm")))]
mod browser_body_copy;

#[cfg(all(feature = "browser-tests", not(target_family = "wasm")))]
mod browser_evaluator_fallback;
