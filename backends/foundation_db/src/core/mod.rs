//! Core module — shared between native and wasm targets.

pub mod backends;
pub mod crypto;
pub mod errors;
pub mod schema;
pub mod storage_provider;

pub use crate::engines::sqlite::cf_do as do_sql;
#[cfg(any(
    all(feature = "rusqlite", not(target_family = "wasm")),
    all(
        feature = "rusqlite-browser",
        target_arch = "wasm32",
        target_os = "unknown"
    )
))]
pub(crate) use crate::engines::sqlite::rusqlite_common as rusqlite;
pub use crate::stores::auth::shared::{auth_store, cleanup};
pub(crate) use crate::stores::rate_limit::rate_limit;
pub use crate::stores::state;

pub use auth_store::*;
pub use backends::*;
pub use cleanup::*;
pub use crypto::*;
pub use do_sql::*;
pub use errors::*;
pub use schema::*;
pub use storage_provider::*;
