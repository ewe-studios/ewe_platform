//! Executable interface inspection scenarios.

mod em_dash_overuse;
mod skipped_heading;

#[cfg(all(feature = "browser-tests", not(target_family = "wasm")))]
#[path = "drivers/browser.rs"]
mod browser;

#[cfg(all(feature = "browser-tests", not(target_family = "wasm")))]
mod browser_heading_collection;

#[cfg(all(feature = "browser-tests", not(target_family = "wasm")))]
mod browser_live_edit;

#[cfg(all(feature = "browser-tests", not(target_family = "wasm")))]
mod delivery;

#[cfg(all(feature = "browser-tests", not(target_family = "wasm")))]
mod browser_body_copy;

#[cfg(all(feature = "browser-tests", not(target_family = "wasm")))]
mod browser_evaluator_fallback;
