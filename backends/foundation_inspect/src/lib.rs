//! Deterministic checks over recorded interface observations.

pub mod shared;

#[cfg(all(feature = "wasm", target_family = "wasm"))]
pub mod wasm;
