//! Deterministic checks over recorded interface observations.

pub mod shared;
pub mod window;

#[cfg(all(feature = "wasm", target_family = "wasm"))]
pub mod wasm;
