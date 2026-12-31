//! SQLite migration set for Content-Addressable Storage (CAS) pins.

use crate::core::schema::{embed_migrations, MigrationSet};

/// Migration group name for SQLite CAS pins.
pub const GROUP_NAME: &str = "cas_pins_sqlite";

/// Embedded [`MigrationSet`] for SQLite CAS pins.
pub static MIGRATIONS: MigrationSet =
    embed_migrations!("src/stores/cas/sqlite/migrations/cas_pins_sqlite");

/// Returns the static SQLite CAS pins [`MigrationSet`].
#[must_use]
pub const fn sqlite_cas_pin_migrations() -> &'static MigrationSet {
    &MIGRATIONS
}
