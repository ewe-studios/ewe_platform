//! Protocols for the executable inspection specifications.

pub(crate) mod inspection;

#[cfg(not(target_family = "wasm"))]
pub(crate) mod native;
