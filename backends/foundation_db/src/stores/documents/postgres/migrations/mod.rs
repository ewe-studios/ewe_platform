//! PostgreSQL migration set for the document store.

use crate::core::schema::{embed_migrations, MigrationSet};

/// Migration group name for the PostgreSQL document store.
pub const GROUP_NAME: &str = "documents_postgres";

/// Embedded [`MigrationSet`] for the PostgreSQL document store.
pub static MIGRATIONS: MigrationSet =
    embed_migrations!("src/stores/documents/postgres/migrations/documents_postgres");
