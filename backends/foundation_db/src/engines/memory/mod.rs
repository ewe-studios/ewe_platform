//! In-memory storage engine drivers.

#[allow(
    clippy::module_inception,
    reason = "preserves the memory module path for compatibility re-exports"
)]
pub mod memory;
pub mod memory_json;

pub use memory::*;
pub use memory_json::*;
