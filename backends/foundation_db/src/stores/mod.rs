//! Purpose-scoped database stores organized by shared logic, dialect, and engine.

pub mod auth;
pub mod cas;
pub mod documents;
pub mod durable_promises;
pub mod kv;
pub mod rate_limit;
pub mod state;

pub use auth::{AUTH_POSTGRES_MIGRATIONS, AUTH_SQLITE_MIGRATIONS};
pub use cas::{
    BlobStoreCasBackend, PostgresCasPinStore, SqliteCasPinStore, CAS_PINS_POSTGRES_MIGRATIONS,
    CAS_PINS_SQLITE_MIGRATIONS,
};
pub use documents::{DOCUMENTS_POSTGRES_MIGRATIONS, DOCUMENTS_SQLITE_MIGRATIONS};
pub use kv::{SqlKvStore, KV_POSTGRES_MIGRATIONS, KV_SQLITE_MIGRATIONS};
pub use rate_limit::{RATE_LIMIT_POSTGRES_MIGRATIONS, RATE_LIMIT_SQLITE_MIGRATIONS};
