//! PostgreSQL migration set for the rate-limit store.

use crate::core::schema::{embed_migrations, MigrationSet};

/// Migration group name for the PostgreSQL rate-limit store.
pub const GROUP_NAME: &str = "rate_limit_postgres";

/// Embedded [`MigrationSet`] for the PostgreSQL rate-limit store.
pub static MIGRATIONS: MigrationSet =
    embed_migrations!("src/stores/rate_limit/postgres/migrations/rate_limit_postgres");
