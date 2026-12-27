//! Deployment state management traits, types, and file-backed storage.

pub mod file;
pub mod shared;

pub use file::FileStateStore;
pub use shared::{
    config_hash, hash, namespaced, resource_identifier, store_state_task, traits, types,
    ResourceState, StateStatus, StateStore,
};
