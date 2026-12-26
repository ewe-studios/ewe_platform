//! Runtime-neutral durable promises and tasks core.
//!
//! This module contains no Valtron, Tokio, Hyper, or HTTP dependencies.
//! It compiles under `--no-default-features --features std`.

pub mod error;
pub mod memory;
pub mod store;
pub mod types;

pub use error::PromiseStoreError;
pub use memory::MemoryPromiseStore;
pub use store::{PromiseFuture, PromiseStore};
pub use types::{
    CancelPromiseRequest, CanonicalSigningPayload, CreatePromiseRequest, CreateTaskRequest,
    LockTaskRequest, Promise, PromiseConfig, PromiseId, PromiseStatus, ReleaseLockRequest,
    RenewLeaseRequest, SettlePromiseRequest, SettleTaskRequest, SignedRequest, Task, TaskId,
    TaskStatus,
};
