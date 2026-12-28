//! PostgreSQL migration set for the authentication store.

use crate::core::schema::{embed_migrations, MigrationSet};

/// Migration group name for the PostgreSQL authentication store.
pub const GROUP_NAME: &str = "auth_postgres";

/// Embedded [`MigrationSet`] for the PostgreSQL authentication store.
pub static MIGRATIONS: MigrationSet =
    embed_migrations!("src/stores/auth/postgres/migrations/auth_postgres");
