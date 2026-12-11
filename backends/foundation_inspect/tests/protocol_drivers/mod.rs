//! Protocols for the executable inspection specifications.

pub(crate) mod inspection;

#[cfg(not(target_family = "wasm"))]
pub(crate) mod native;

#[cfg(all(feature = "browser-tests", not(target_family = "wasm")))]
pub(crate) mod browser;

#[cfg(all(feature = "browser-tests", not(target_family = "wasm")))]
pub(crate) mod browser_contract;
