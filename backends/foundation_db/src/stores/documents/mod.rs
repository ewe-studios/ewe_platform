//! Document store migrations and backend bindings.

pub mod postgres;
pub mod sqlite;

pub use postgres::migrations::MIGRATIONS as DOCUMENTS_POSTGRES_MIGRATIONS;
pub use sqlite::migrations::MIGRATIONS as DOCUMENTS_SQLITE_MIGRATIONS;
