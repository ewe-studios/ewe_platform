//! SQLite migration set for the key-value store.

use crate::core::schema::{embed_migrations, MigrationSet};

/// Migration group name for the SQLite key-value store.
pub const GROUP_NAME: &str = "kv_sqlite";

/// Embedded [`MigrationSet`] for the SQLite key-value store.
pub static MIGRATIONS: MigrationSet =
    embed_migrations!("src/stores/kv/sqlite/migrations/kv_sqlite");
