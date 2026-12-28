//! SQLite-compatible storage engine drivers.

pub mod cf_do;

#[cfg(all(
    not(target_arch = "wasm32"),
    any(feature = "turso", feature = "libsql-local")
))]
pub(crate) mod conn_gate;

#[cfg(all(not(target_family = "wasm"), feature = "d1"))]
pub mod d1_kvstore;

#[cfg(all(not(target_arch = "wasm32"), feature = "libsql-local"))]
pub mod libsql_store;

#[cfg(all(not(target_arch = "wasm32"), feature = "libsql-local"))]
pub mod rows_stream;

#[cfg(any(
    all(feature = "rusqlite", not(target_family = "wasm")),
    all(
        feature = "rusqlite-browser",
        target_arch = "wasm32",
        target_os = "unknown"
    )
))]
pub mod rusqlite_common;

#[cfg(all(feature = "rusqlite", not(target_family = "wasm")))]
pub mod rusqlite_store;

#[cfg(all(not(target_arch = "wasm32"), feature = "turso"))]
pub mod turso_backend;

pub use cf_do::*;

#[cfg(all(not(target_family = "wasm"), feature = "d1"))]
pub use d1_kvstore::D1Store;

#[cfg(all(not(target_arch = "wasm32"), feature = "libsql-local"))]
pub use libsql_store::LibsqlStore;

#[cfg(all(not(target_arch = "wasm32"), feature = "libsql-local"))]
pub use rows_stream::*;

#[cfg(any(
    all(feature = "rusqlite", not(target_family = "wasm")),
    all(
        feature = "rusqlite-browser",
        target_arch = "wasm32",
        target_os = "unknown"
    )
))]
pub use rusqlite_common::{RusqliteConfig, RusqliteLocation};

#[cfg(all(feature = "rusqlite", not(target_family = "wasm")))]
pub use rusqlite_store::RusqliteStore;

#[cfg(all(not(target_arch = "wasm32"), feature = "turso"))]
pub use turso_backend::TursoStorage;
