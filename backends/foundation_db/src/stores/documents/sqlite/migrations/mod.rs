//! SQLite migration set for the document store.

use crate::core::schema::{embed_migrations, MigrationSet};

/// Migration group name for the SQLite document store.
pub const GROUP_NAME: &str = "documents_sqlite";

/// Embedded [`MigrationSet`] for the SQLite document store.
pub static MIGRATIONS: MigrationSet =
    embed_migrations!("src/stores/documents/sqlite/migrations/documents_sqlite");
