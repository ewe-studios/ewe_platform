//! Crash-resumable Key Encryption Key (KEK) rotation for one isolated vault.
//!
//! [`VaultMigration`] re-wraps sealed entries in one named vault's dedicated
//! table in bounded batches from an old [`KeySealer`] to a new [`KeySealer`].
//! Each batch persists its [`MigrationState`] checkpoint before and after work.
//! Rows already sealed under `target_kek_id` are skipped so resuming after a
//! crash never double-encrypts or corrupts any secret.

use foundation_compact::time::unix_millis;
use foundation_context::Ctx;
use serde::{Deserialize, Serialize};
use tracing::instrument;

use crate::error::SecretsError;
use crate::sealing::KeySealer;
use crate::vault::{
    record_cursor_key, secret_aad, SealedSecretRecord, SecretVaultStore, VaultName,
};

/// Configuration controlling bounded batch execution for [`VaultMigration`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VaultMigrationConfig {
    /// Maximum number of vault rows re-wrapped per checkpointed batch.
    ///
    /// Defaults to 100 rows to bound per-step memory and database transaction
    /// latency on both native hosts and Cloudflare Workers.
    pub batch_size: usize,
}

impl Default for VaultMigrationConfig {
    fn default() -> Self {
        Self { batch_size: 100 }
    }
}

impl VaultMigrationConfig {
    /// Override the number of rows processed per migration step.
    #[must_use]
    pub fn with_batch_size(mut self, batch_size: usize) -> Self {
        self.batch_size = batch_size;
        self
    }
}

/// Lifecycle state of a resumable vault KEK migration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MigrationStatus {
    /// Migration is active and has remaining rows to inspect or re-wrap.
    InProgress,
    /// Migration inspected every row and finished cleanly.
    Completed,
}

/// Persisted checkpoint for one crash-resumable KEK rotation run inside a vault.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationState {
    /// Named vault whose isolated table is being migrated.
    pub vault: VaultName,
    /// Stable identifier of this migration run within `vault`.
    pub migration_id: String,
    /// Source KEK identifier being rotated away from.
    pub from_kek_id: String,
    /// Destination KEK identifier being migrated toward.
    pub to_kek_id: String,
    /// Last processed composite cursor `"{scope}/{name}"`, if any.
    pub cursor_after: Option<String>,
    /// Total count of secrets re-wrapped under `to_kek_id`.
    pub migrated_count: u64,
    /// Current lifecycle status.
    pub status: MigrationStatus,
    /// Last checkpoint update timestamp in Unix milliseconds.
    pub updated_at: i64,
}

/// Crash-resumable runner that rotates one named vault from one KEK to another.
pub struct VaultMigration;

impl VaultMigration {
    /// Execute one bounded migration batch inside `vault` and persist the checkpoint.
    ///
    /// Rows already sealed under `target_kek_id` are skipped so restarting
    /// after a mid-batch crash never double-encrypts or corrupts any secret.
    ///
    /// # Errors
    /// Returns [`SecretsError::Migration`] for invalid configuration or sealer
    /// mismatch, or sealing and storage errors.
    #[instrument(
        skip(store, old_sealer, new_sealer, ctx),
        fields(vault = %vault, migration_id, target_kek_id, batch_size = config.batch_size)
    )]
    #[allow(clippy::too_many_arguments)]
    pub async fn run_step<S: SecretVaultStore + ?Sized>(
        vault: &VaultName,
        migration_id: &str,
        store: &S,
        old_sealer: &dyn KeySealer,
        new_sealer: &dyn KeySealer,
        target_kek_id: &str,
        config: &VaultMigrationConfig,
        ctx: &Ctx,
    ) -> Result<MigrationState, SecretsError> {
        if config.batch_size == 0 {
            return Err(SecretsError::Migration(
                "batch_size must be at least 1".to_string(),
            ));
        }
        if !new_sealer.accepts_kek_id(target_kek_id) {
            return Err(SecretsError::Migration(format!(
                "new sealer {} does not match target KEK {target_kek_id}",
                new_sealer.kek_id()
            )));
        }

        let now_ms = unix_millis(ctx.clock().wall_now());
        let mut state = match store.get_migration_state(vault, migration_id).await? {
            Some(existing) => existing,
            None => MigrationState {
                vault: vault.clone(),
                migration_id: migration_id.to_string(),
                from_kek_id: old_sealer.kek_id().to_string(),
                to_kek_id: target_kek_id.to_string(),
                cursor_after: None,
                migrated_count: 0,
                status: MigrationStatus::InProgress,
                updated_at: now_ms,
            },
        };

        if state.status == MigrationStatus::Completed {
            return Ok(state);
        }

        // Persist the in-progress checkpoint before re-wrapping this batch.
        state.updated_at = now_ms;
        store.save_migration_state(&state).await?;

        let batch = store
            .list_sealed_batch(vault, state.cursor_after.as_deref(), config.batch_size)
            .await?;
        if batch.is_empty() {
            state.status = MigrationStatus::Completed;
            state.updated_at = unix_millis(ctx.clock().wall_now());
            store.save_migration_state(&state).await?;
            store.update_vault_active_kek(vault, target_kek_id).await?;
            return Ok(state);
        }

        let batch_len = batch.len();
        for record in batch {
            let cursor_key = record_cursor_key(&record.meta.scope, &record.meta.name);
            let already_migrated =
                record.meta.kek_id == target_kek_id && record.blob.kek_id == target_kek_id;
            if !already_migrated {
                let aad = secret_aad(
                    vault,
                    &record.meta.scope,
                    &record.meta.name,
                    record.meta.version,
                );
                let plaintext = old_sealer
                    .open(&aad, &record.blob)
                    .await
                    .map_err(|e| SecretsError::Seal(e.to_string()))?;
                let resealed = new_sealer
                    .seal(&aad, plaintext.as_slice())
                    .await
                    .map_err(|e| SecretsError::Seal(e.to_string()))?;
                let mut updated_meta = record.meta.clone();
                updated_meta.kek_id.clone_from(&resealed.kek_id);
                updated_meta.updated_at = unix_millis(ctx.clock().wall_now());
                let updated = SealedSecretRecord {
                    meta: updated_meta,
                    blob: resealed,
                };
                store.put_record(vault, &updated).await?;
                state.migrated_count = state.migrated_count.saturating_add(1);
            }
            state.cursor_after = Some(cursor_key);
        }

        if batch_len < config.batch_size {
            state.status = MigrationStatus::Completed;
            store.update_vault_active_kek(vault, target_kek_id).await?;
        }
        state.updated_at = unix_millis(ctx.clock().wall_now());
        store.save_migration_state(&state).await?;
        Ok(state)
    }

    /// Execute [`VaultMigration::run_step`] repeatedly until `Completed`.
    ///
    /// # Errors
    /// Returns the first migration, sealing, or storage error encountered.
    #[instrument(
        skip(store, old_sealer, new_sealer, ctx),
        fields(vault = %vault, migration_id, target_kek_id)
    )]
    #[allow(clippy::too_many_arguments)]
    pub async fn run_to_completion<S: SecretVaultStore + ?Sized>(
        vault: &VaultName,
        migration_id: &str,
        store: &S,
        old_sealer: &dyn KeySealer,
        new_sealer: &dyn KeySealer,
        target_kek_id: &str,
        config: &VaultMigrationConfig,
        ctx: &Ctx,
    ) -> Result<MigrationState, SecretsError> {
        loop {
            let state = Self::run_step(
                vault,
                migration_id,
                store,
                old_sealer,
                new_sealer,
                target_kek_id,
                config,
                ctx,
            )
            .await?;
            if state.status == MigrationStatus::Completed {
                return Ok(state);
            }
        }
    }
}
