//! SQLite-family migrations, store implementation, and engine bindings for durable promises.

pub mod migrations;
pub mod store;

pub use store::SqlitePromiseStore;

#[cfg(feature = "do-sql")]
pub mod cf_do;

#[cfg(feature = "do-sql")]
pub use cf_do::{new_cf_do_promise_store, CfDoPromiseStore};

#[cfg(all(not(target_arch = "wasm32"), feature = "d1"))]
pub mod d1;

#[cfg(all(not(target_arch = "wasm32"), feature = "libsql-local"))]
pub mod libsql;

#[cfg(all(not(target_arch = "wasm32"), feature = "rusqlite"))]
pub mod rusqlite;

#[cfg(all(not(target_arch = "wasm32"), feature = "turso"))]
pub mod turso;
