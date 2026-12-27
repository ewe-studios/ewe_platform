//! Authentication store migrations and backend bindings.

pub mod postgres;
pub mod sqlite;

pub use postgres::migrations::MIGRATIONS as AUTH_POSTGRES_MIGRATIONS;
pub use sqlite::migrations::MIGRATIONS as AUTH_SQLITE_MIGRATIONS;
