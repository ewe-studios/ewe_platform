//! SQLite-family migrations and engine bindings for durable promises and tasks.

pub mod migrations;

#[cfg(feature = "do-sql")]
pub mod cf_do;

#[cfg(all(not(target_arch = "wasm32"), feature = "d1"))]
pub mod d1;

#[cfg(all(not(target_arch = "wasm32"), feature = "libsql-local"))]
pub mod libsql;

#[cfg(all(not(target_arch = "wasm32"), feature = "rusqlite"))]
pub mod rusqlite;

#[cfg(all(not(target_arch = "wasm32"), feature = "turso"))]
pub mod turso;
