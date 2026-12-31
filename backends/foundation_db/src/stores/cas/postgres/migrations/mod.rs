//! PostgreSQL migration set for Content-Addressable Storage (CAS) pins.

use crate::core::schema::{embed_migrations, MigrationSet};

/// Migration group name for PostgreSQL CAS pins.
pub const GROUP_NAME: &str = "cas_pins_postgres";

/// Embedded [`MigrationSet`] for PostgreSQL CAS pins.
pub static MIGRATIONS: MigrationSet =
    embed_migrations!("src/stores/cas/postgres/migrations/cas_pins_postgres");

/// Returns the static PostgreSQL CAS pins [`MigrationSet`].
#[must_use]
pub const fn postgres_cas_pin_migrations() -> &'static MigrationSet {
    &MIGRATIONS
}
