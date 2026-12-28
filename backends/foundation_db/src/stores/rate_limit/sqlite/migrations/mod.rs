//! SQLite migration set for the rate-limit store.

use crate::core::schema::{embed_migrations, MigrationSet};

/// Migration group name for the SQLite rate-limit store.
pub const GROUP_NAME: &str = "rate_limit_sqlite";

/// Embedded [`MigrationSet`] for the SQLite rate-limit store.
pub static MIGRATIONS: MigrationSet =
    embed_migrations!("src/stores/rate_limit/sqlite/migrations/rate_limit_sqlite");
