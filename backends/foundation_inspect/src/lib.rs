//! Deterministic checks over recorded interface observations.

#[cfg(feature = "embedded-js")]
pub mod embedded;
pub mod images;
pub mod perf;
pub mod shared;
pub mod source;
pub mod window;

#[cfg(all(feature = "wasm", target_family = "wasm"))]
pub mod wasm;
