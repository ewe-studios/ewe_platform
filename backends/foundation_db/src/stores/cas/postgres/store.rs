//! PostgreSQL implementation of [`CasPinStore`].
//!
//! Uses native PostgreSQL `$1, $2, ...` positional parameters and `JSONB` metadata columns.

use std::collections::BTreeMap;
use std::sync::Arc;

use foundation_storage::cas::{CasDigest, CasError, CasFuture, CasPin, CasPinStore};
use foundation_vfs::EmptyFs;

use crate::core::errors::{StorageError, StorageResult};
use crate::core::schema::{MigrationConfig, MigrationRunner, RunSummary};
use crate::core::storage_provider::{DataValue, QueryStore};
use crate::stores::cas::postgres::migrations::postgres_cas_pin_migrations;
use crate::stores::cas::shared::{
    decode_exists_row, decode_manifest_digest_row, decode_pin_row, map_storage_err,
    serialize_pin_metadata, u64_to_i64, validate_pin_id,
};

const SQL_INSERT_PIN: &str = "\
INSERT INTO cas_pins (pin_id, manifest_digest, created_at_ms, metadata) \
VALUES ($1, $2, $3, $4::jsonb) \
ON CONFLICT (pin_id) DO NOTHING";

const SQL_SELECT_PIN_DIGEST: &str = "\
SELECT manifest_digest \
FROM cas_pins \
WHERE pin_id = $1";

const SQL_DELETE_PIN: &str = "DELETE FROM cas_pins WHERE pin_id = $1";

const SQL_GET_PIN: &str = "\
SELECT pin_id, manifest_digest, created_at_ms, metadata::text \
FROM cas_pins \
WHERE pin_id = $1";

const SQL_LIST_PINS: &str = "\
SELECT pin_id, manifest_digest, created_at_ms, metadata::text \
FROM cas_pins \
ORDER BY pin_id ASC";

const SQL_IS_MANIFEST_PINNED: &str = "\
SELECT EXISTS( \
    SELECT 1 FROM cas_pins WHERE manifest_digest = $1 \
) AS is_pinned";

/// PostgreSQL [`CasPinStore`] backed by any [`QueryStore`].
#[derive(Clone, Debug)]
pub struct PostgresCasPinStore<S> {
    query_store: Arc<S>,
}

impl<S: QueryStore> PostgresCasPinStore<S> {
    /// Creates a new [`PostgresCasPinStore`] wrapping `query_store`.
    #[must_use]
    pub const fn new(query_store: Arc<S>) -> Self {
        Self { query_store }
    }

    /// Borrows the underlying [`QueryStore`].
    #[must_use]
    pub const fn query_store(&self) -> &Arc<S> {
        &self.query_store
    }

    /// Runs the embedded PostgreSQL `cas_pins` migrations.
    ///
    /// # Errors
    ///
    /// Returns [`StorageError`] if running migrations fails.
    pub async fn migrate(&self) -> StorageResult<RunSummary> {
        let runner = MigrationRunner::from_static(postgres_cas_pin_migrations())
            .with_config(MigrationConfig::default());
        runner
            .run_async(&EmptyFs::new(), self.query_store.as_ref())
            .await
            .map_err(StorageError::from)
    }
}

impl<S: QueryStore + 'static> CasPinStore for PostgresCasPinStore<S> {
    fn pin<'a>(
        &'a self,
        pin_id: &'a str,
        manifest_digest: CasDigest,
        created_at_ms: u64,
        metadata: BTreeMap<String, String>,
    ) -> CasFuture<'a, ()> {
        Box::pin(async move {
            validate_pin_id(pin_id)?;
            let created_i64 = u64_to_i64(created_at_ms)?;
            let metadata_json = serialize_pin_metadata(&metadata)?;
            let digest_text = manifest_digest.to_string();

            self.query_store
                .execute(
                    SQL_INSERT_PIN,
                    &[
                        DataValue::Text(pin_id.to_string()),
                        DataValue::Text(digest_text),
                        DataValue::Integer(created_i64),
                        DataValue::Text(metadata_json),
                    ],
                )
                .await
                .map_err(map_storage_err)?;

            let rows = self
                .query_store
                .query(
                    SQL_SELECT_PIN_DIGEST,
                    &[DataValue::Text(pin_id.to_string())],
                )
                .await
                .map_err(map_storage_err)?
                .collect_all()
                .await
                .map_err(map_storage_err)?;

            let Some(row) = rows.first() else {
                return Err(CasError::Backend {
                    message: format!("cas_pins row vanished after insert for pin_id '{pin_id}'"),
                });
            };

            let stored_digest = decode_manifest_digest_row(row)?;
            if stored_digest == manifest_digest {
                Ok(())
            } else {
                Err(CasError::PinConflict {
                    pin_id: pin_id.to_string(),
                })
            }
        })
    }

    fn unpin<'a>(&'a self, pin_id: &'a str) -> CasFuture<'a, ()> {
        Box::pin(async move {
            self.query_store
                .execute(SQL_DELETE_PIN, &[DataValue::Text(pin_id.to_string())])
                .await
                .map_err(map_storage_err)?;
            Ok(())
        })
    }

    fn get_pin<'a>(&'a self, pin_id: &'a str) -> CasFuture<'a, Option<CasPin>> {
        Box::pin(async move {
            let rows = self
                .query_store
                .query(SQL_GET_PIN, &[DataValue::Text(pin_id.to_string())])
                .await
                .map_err(map_storage_err)?
                .collect_all()
                .await
                .map_err(map_storage_err)?;
            rows.first().map(decode_pin_row).transpose()
        })
    }

    fn list_pins(&self) -> CasFuture<'_, Vec<CasPin>> {
        Box::pin(async move {
            let rows = self
                .query_store
                .query(SQL_LIST_PINS, &[])
                .await
                .map_err(map_storage_err)?
                .collect_all()
                .await
                .map_err(map_storage_err)?;
            rows.iter().map(decode_pin_row).collect()
        })
    }

    fn is_manifest_pinned(&self, manifest_digest: CasDigest) -> CasFuture<'_, bool> {
        Box::pin(async move {
            let rows = self
                .query_store
                .query(
                    SQL_IS_MANIFEST_PINNED,
                    &[DataValue::Text(manifest_digest.to_string())],
                )
                .await
                .map_err(map_storage_err)?
                .collect_all()
                .await
                .map_err(map_storage_err)?;
            let Some(row) = rows.first() else {
                return Ok(false);
            };
            decode_exists_row(row)
        })
    }
}
