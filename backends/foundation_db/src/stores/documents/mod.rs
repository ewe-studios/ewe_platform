//! Document store migrations and backend bindings.

pub mod postgres;
pub mod shared;
pub mod sqlite;

pub use postgres::migrations::MIGRATIONS as DOCUMENTS_POSTGRES_MIGRATIONS;
pub use shared::{D1R2DocumentStore, MemoryDocumentStore, SqlDocumentStore};
pub use sqlite::migrations::MIGRATIONS as DOCUMENTS_SQLITE_MIGRATIONS;
