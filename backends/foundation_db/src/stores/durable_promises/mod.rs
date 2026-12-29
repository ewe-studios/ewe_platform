//! Database backends for durable promises and tasks.

pub mod postgres;
pub mod shared;
pub mod sqlite;

pub use postgres::PostgresPromiseStore;
pub use sqlite::SqlitePromiseStore;

#[cfg(all(not(target_arch = "wasm32"), feature = "postgres"))]
pub use postgres::new_postgres_promise_store;

#[cfg(feature = "do-sql")]
pub use sqlite::cf_do::{new_cf_do_promise_store, CfDoPromiseStore};

#[cfg(all(not(target_arch = "wasm32"), feature = "d1"))]
pub use sqlite::d1::{new_d1_promise_store, D1PromiseStore};

#[cfg(all(not(target_arch = "wasm32"), feature = "libsql-local"))]
pub use sqlite::libsql::{new_libsql_promise_store, LibsqlPromiseStore};

#[cfg(all(not(target_arch = "wasm32"), feature = "rusqlite"))]
pub use sqlite::rusqlite::{new_rusqlite_promise_store, RusqlitePromiseStore};

#[cfg(all(not(target_arch = "wasm32"), feature = "turso"))]
pub use sqlite::turso::{new_turso_promise_store, TursoPromiseStore};
