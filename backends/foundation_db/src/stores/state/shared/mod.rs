//! Shared deployment state store traits, types, and helpers.

pub mod hash;
pub mod namespaced;
pub mod resource_identifier;
pub mod store_state_task;
pub mod traits;
pub mod types;

pub use hash::config_hash;
pub use traits::StateStore;
pub use types::{ResourceState, StateStatus};
