//! The Durable Streams protocol core.
//!
//! Runtime-neutral stream types, traits, and in-memory storage live in [`shared`].
//! Optional Valtron runtime wrappers live in [`valtron`] when the `valtron` feature is active.

pub mod shared;
#[cfg(feature = "valtron")]
pub mod valtron;

pub use shared::*;
