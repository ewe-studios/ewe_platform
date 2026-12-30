//! SQLite migration set for the authentication store.

use crate::core::schema::{embed_migrations, MigrationSet};

/// Migration group name for the SQLite authentication store.
pub const GROUP_NAME: &str = "auth_sqlite";

/// Embedded [`MigrationSet`] for the SQLite authentication store.
pub static MIGRATIONS: MigrationSet =
    embed_migrations!("src/stores/auth/sqlite/migrations/auth_sqlite");
