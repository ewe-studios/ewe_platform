//! Pair the existing agent records with files in the same personal Durable Object.
//!
//! The host authenticates the principal and checks the object address first.
//! The object owns one database. Separate tables keep file chunks out of agent memory.

use std::sync::Arc;

use crate::core::registry::ScopePolicy;
use foundation_context::Ctx;
use foundation_db::{DataValue, DoSql, DoSqlStore, QueryStore, StorageError};
use foundation_nativeapis::shared::vfs::{blob_delta::BlobDelta, MemoryFs, OverlayFileSystem};
use foundation_sandbox::shared::personal_host::PersonalHostKey;
pub use foundation_storage::{DeploymentStore, DeploymentStoreProvider};

/// The existing table for instances and their saved session identifiers.
pub const INSTANCE_TABLE: &str = "agent_instances";

pub(super) async fn create_instances(sql: &DoSqlStore) -> Result<(), StorageError> {
    sql.execute(
        &format!(
            "CREATE TABLE IF NOT EXISTS {INSTANCE_TABLE} (\
             scope TEXT NOT NULL, \
             name TEXT NOT NULL, \
             model TEXT NOT NULL, \
             session_id TEXT NOT NULL, \
             system_prompt TEXT, \
             max_tokens INTEGER, \
             temperature REAL, \
             created_ms INTEGER NOT NULL, \
             turns INTEGER NOT NULL, \
             text_delivery TEXT NOT NULL DEFAULT 'delta', \
             PRIMARY KEY (scope, name))"
        ),
        &[],
    )
    .await
    .map(|_| ())
}

/// The database belongs to one verified personal agent object.
pub struct AgentStoreProvider {
    ctx: Ctx,
    key: PersonalHostKey,
    database: Arc<dyn DoSql>,
}

/// The two stores share a Durable Object lifetime.
pub struct AgentStore {
    key: PersonalHostKey,
    records: DoSqlStore,
    files: OverlayFileSystem<MemoryFs, BlobDelta<DoSqlStore>>,
}

impl DeploymentStore for AgentStore {
    type Key = PersonalHostKey;
    type Repository = DoSqlStore;
    type Files = OverlayFileSystem<MemoryFs, BlobDelta<DoSqlStore>>;

    fn key(&self) -> &Self::Key {
        &self.key
    }

    fn repository(&self) -> &Self::Repository {
        &self.records
    }

    fn files(&self) -> &Self::Files {
        &self.files
    }
}

/// A failed check never returns either handle.
#[derive(Debug, derive_more::Display, derive_more::Error)]
pub enum AgentStoreError {
    /// The object address or requested plane differs from the verified plane.
    #[display("the agent object does not belong to this plane")]
    WrongPlane,
    /// The two tables do not carry the expected bindings.
    #[display("the agent storage pair is incomplete or belongs to another plane")]
    InvalidPair,
    /// The database rejected an operation.
    #[display("agent storage failed: {_0}")]
    Database(StorageError),
}

impl From<StorageError> for AgentStoreError {
    fn from(value: StorageError) -> Self {
        Self::Database(value)
    }
}

// Match the Worker name that personal provisioning assigns to the agent.
pub(super) fn verify_principal(
    key: &PersonalHostKey,
    principal: &str,
) -> Result<(), AgentStoreError> {
    if principal != worker_name(key) {
        return Err(AgentStoreError::WrongPlane);
    }
    Ok(())
}

fn worker_name(key: &PersonalHostKey) -> String {
    format!("ewe-ph-{}", &key.digest()[..56])
}

impl AgentStoreProvider {
    /// Use the principal assigned by personal Worker provisioning.
    ///
    /// # Errors
    /// Reject a principal that does not match the verified plane.
    pub fn new(
        ctx: Ctx,
        key: PersonalHostKey,
        principal: &str,
        database: Arc<dyn DoSql>,
    ) -> Result<Self, AgentStoreError> {
        verify_principal(&key, principal)?;
        Ok(Self { ctx, key, database })
    }

    // Compare the complete key. The Worker name contains only part of the digest.
    fn binding(&self, half: &str) -> Result<String, AgentStoreError> {
        serde_json::to_string(&(half, &self.key)).map_err(|_| AgentStoreError::InvalidPair)
    }

    // Check the current shape without reading or altering a single record.
    async fn check_record_tables(&self) -> Result<(), AgentStoreError> {
        self.database
            .query(
                "SELECT scope, name, model, session_id, system_prompt, max_tokens, temperature,
                    created_ms, turns, text_delivery FROM agent_instances LIMIT 0",
                &[],
            )
            .await?;
        self.database
            .query("SELECT collection_key FROM documents LIMIT 0", &[])
            .await?;
        Ok(())
    }

    // Before pairing, the current Worker already binds its instances to the
    // principal. Only sessions reachable from that exact scope can remain.
    async fn check_current_sessions(&self) -> Result<(), AgentStoreError> {
        self.check_record_tables().await?;
        let scope = ScopePolicy::PerOwner.scope_for_subject(&worker_name(&self.key));
        let invalid = self
            .database
            .query(
                "SELECT 1 WHERE EXISTS (SELECT 1 FROM agent_instances WHERE scope IS NOT ?)
             OR EXISTS (SELECT 1 FROM agent_rpc_kv AS memory WHERE NOT EXISTS (
                 SELECT 1 FROM agent_instances WHERE memory.key = 'memory:' || session_id))
             OR EXISTS (SELECT 1 FROM documents AS history WHERE NOT EXISTS (
                 SELECT 1 FROM agent_instances WHERE history.collection_key = session_id))",
                &[DataValue::Text(scope.as_key().to_owned())],
            )
            .await?;
        if !invalid.is_empty() {
            return Err(AgentStoreError::InvalidPair);
        }
        Ok(())
    }

    /// Prepare the files once for an authenticated object. Keep its existing session data.
    ///
    /// # Errors
    /// Reject incomplete pairs and never replace a saved binding.
    pub async fn initialize(&self) -> Result<AgentStore, AgentStoreError> {
        let tables = self
            .database
            .query(
                "SELECT name FROM sqlite_master WHERE type = 'table'
             AND name IN ('agent_files_kv', 'agent_rpc_kv', 'agent_instances', 'documents')",
                &[],
            )
            .await?;
        let names = tables
            .iter()
            .map(|row| row.get_by_name::<String>("name"))
            .collect::<Result<Vec<_>, _>>()?;
        if names.iter().any(|name| name == "agent_files_kv") {
            return self.open(self.key.clone()).await;
        }
        match names.len() {
            0 => {}
            3 => self.check_current_sessions().await?,
            _ => return Err(AgentStoreError::InvalidPair),
        }
        // The file table marks the start of initialization. After interruption,
        // the next open rejects the incomplete pair without rewriting it.
        let files = DoSqlStore::new(self.database.clone(), "agent_files");
        files.init_schema().await?;
        let records = DoSqlStore::new(self.database.clone(), "agent_rpc");
        if names.is_empty() {
            records.init_schema().await?;
            create_instances(&records).await?;
        }
        for store in [&records, &files] {
            let table = store.kv_table();
            let binding = self.binding(&table)?;
            let inserted = self
                .database
                .execute(
                    &format!("INSERT INTO {table} (key, value) VALUES ('deployment-binding', ?)"),
                    &[DataValue::Text(binding)],
                )
                .await?;
            // Cloudflare counts index writes too. The read below checks the exact row.
            if inserted == 0 {
                return Err(AgentStoreError::InvalidPair);
            }
        }
        self.open(self.key.clone()).await
    }
}

impl DeploymentStoreProvider for AgentStoreProvider {
    type Key = PersonalHostKey;
    type Store = AgentStore;
    type Error = AgentStoreError;

    async fn open(&self, key: Self::Key) -> Result<AgentStore, AgentStoreError> {
        if key != self.key {
            return Err(AgentStoreError::WrongPlane);
        }
        let records = DoSqlStore::new(self.database.clone(), "agent_rpc");
        let files = DoSqlStore::new(self.database.clone(), "agent_files");
        for store in [&records, &files] {
            let table = store.kv_table();
            let rows = self
                .database
                .query(
                    &format!("SELECT value FROM {table} WHERE key = 'deployment-binding'"),
                    &[],
                )
                .await?;
            if rows.len() != 1 || rows[0].get_by_name::<String>("value")? != self.binding(&table)? {
                return Err(AgentStoreError::InvalidPair);
            }
        }
        self.check_record_tables().await?;
        Ok(AgentStore {
            key,
            records,
            // The overlay checks paths. Its empty base supplies the root directory.
            // Every write goes to the persistent file table.
            files: OverlayFileSystem::new(
                MemoryFs::new(self.ctx.clone()),
                BlobDelta::from_store(files, self.ctx.clone()),
            ),
        })
    }
}
