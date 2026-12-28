//! PostgreSQL migration set for the key-value store.

use crate::core::schema::{embed_migrations, MigrationSet};

/// Migration group name for the PostgreSQL key-value store.
pub const GROUP_NAME: &str = "kv_postgres";

/// Embedded [`MigrationSet`] for the PostgreSQL key-value store.
pub static MIGRATIONS: MigrationSet =
    embed_migrations!("src/stores/kv/postgres/migrations/kv_postgres");
