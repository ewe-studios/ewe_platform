#[cfg(not(target_family = "wasm"))]
pub mod file_store;
pub mod shared;
pub mod traits;

#[cfg(feature = "db")]
pub mod kv_store;
#[cfg(feature = "db")]
pub mod sql_store;

#[cfg(not(target_family = "wasm"))]
pub use file_store::FilePolicyStore;
pub use shared::load_from_store;
pub use traits::{InMemoryPolicyStore, PolicyBundle, PolicyStore};

#[cfg(feature = "db")]
pub use sql_store::{SqlPolicyStore, CREATE_TABLE_SQL};
