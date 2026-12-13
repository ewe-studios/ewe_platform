//! Core module — shared between native and wasm targets.

pub mod auth_store;
pub mod cleanup;
pub mod do_sql;
pub mod errors;
pub(crate) mod rate_limit;
#[cfg(any(
    all(feature = "rusqlite", not(target_family = "wasm")),
    all(
        feature = "rusqlite-browser",
        target_arch = "wasm32",
        target_os = "unknown"
    )
))]
pub(crate) mod rusqlite;
pub mod storage_provider;

pub mod backends;
pub mod crypto;
pub mod schema;
pub mod state;

pub use auth_store::*;
pub use backends::*;
pub use cleanup::*;
pub use crypto::*;
pub use do_sql::*;
pub use errors::*;
pub use schema::*;
pub use storage_provider::*;
