//! Store deployment records through the existing SQLite execution seam.

use std::sync::Arc;

use async_trait::async_trait;
use foundation_db::core::do_sql::DoSql;
use foundation_db::core::storage_provider::{DataValue, SqlRow};

use super::{
    validate_name, DeploymentDefinition, DeploymentKey, DeploymentRecord, DeploymentRegistry,
    DeploymentUpdate, LocalWriteGuard, LocalWriteLocks, RegistryEntry, RegistryError,
};

/// A deployment registry for the SQL store owned by the calling application.
///
/// Share this registry between requests to one Durable Object. SQLite enforces
/// revision checks even when several callers read the same revision.
#[derive(Clone)]
pub struct DatabaseRegistry {
    sql: Arc<dyn DoSql>,
    writes: LocalWriteLocks,
}

impl DatabaseRegistry {
    /// Open the registry on the current Durable Object's SQLite database.
    ///
    /// # Errors
    /// Returns a storage error if the registry table cannot be created.
    #[cfg(all(target_family = "wasm", feature = "deployment-registry-do-sql"))]
    pub async fn from_durable_object(sql: worker::SqlStorage) -> Result<Self, RegistryError> {
        Self::open(Arc::new(foundation_db::core::do_sql::WorkerDoSql::new(sql))).await
    }

    /// Open a registry through a database supplied by its owner.
    ///
    /// # Errors
    /// Returns a storage error if the registry table cannot be created.
    pub async fn open(sql: Arc<dyn DoSql>) -> Result<Self, RegistryError> {
        sql.execute(
            "CREATE TABLE IF NOT EXISTS sandbox_project_deployments (
                project TEXT NOT NULL,
                name TEXT NOT NULL,
                revision INTEGER NOT NULL,
                document TEXT NOT NULL,
                PRIMARY KEY (project, name)
            )",
            &[],
        )
        .await
        .map_err(|_| RegistryError::Storage)?;
        Ok(Self {
            sql,
            writes: LocalWriteLocks::default(),
        })
    }
}

#[async_trait]
impl DeploymentRegistry for DatabaseRegistry {
    async fn create(
        &self,
        definition: DeploymentDefinition,
    ) -> Result<DeploymentRecord, RegistryError> {
        let record = DeploymentRecord::registered(definition)?;
        let mut values = key_values(&record.definition.key).to_vec();
        values.extend([DataValue::Integer(1), DataValue::Text(serialize(&record)?)]);
        let written = self
            .sql
            .execute(
                "INSERT INTO sandbox_project_deployments (project, name, revision, document)
                 VALUES (?, ?, ?, ?) ON CONFLICT (project, name) DO NOTHING",
                &values,
            )
            .await
            .map_err(|_| RegistryError::Storage)?;
        if written == 0 {
            return Err(RegistryError::Duplicate);
        }
        Ok(record)
    }

    async fn read(&self, key: &DeploymentKey) -> Result<DeploymentRecord, RegistryError> {
        key.validate()?;
        let mut rows = self
            .sql
            .query(
                "SELECT document FROM sandbox_project_deployments
                 WHERE project = ? AND name = ?",
                &key_values(key),
            )
            .await
            .map_err(|_| RegistryError::Storage)?
            .into_iter();
        let row = rows.next().ok_or(RegistryError::Missing)?;
        let record = deserialize(&row)?;
        if record.definition.key != *key {
            return Err(RegistryError::Storage);
        }
        Ok(record)
    }

    async fn list(&self, project: &str) -> Result<Vec<DeploymentRecord>, RegistryError> {
        validate_name(project, "project")?;
        self.sql
            .query(
                "SELECT document FROM sandbox_project_deployments
                 WHERE project = ? ORDER BY name",
                &[DataValue::Text(project.to_string())],
            )
            .await
            .map_err(|_| RegistryError::Storage)?
            .iter()
            .map(|row| {
                let record = deserialize(row)?;
                if record.definition.key.project() != project {
                    return Err(RegistryError::Storage);
                }
                Ok(record)
            })
            .collect()
    }

    async fn acquire(
        &self,
        key: &DeploymentKey,
    ) -> Result<Box<dyn RegistryEntry + '_>, RegistryError> {
        key.validate()?;
        let guard = self.writes.acquire(key)?;
        Ok(Box::new(DatabaseEntry {
            registry: self,
            key: key.clone(),
            _guard: guard,
        }))
    }
}

struct DatabaseEntry<'a> {
    registry: &'a DatabaseRegistry,
    key: DeploymentKey,
    _guard: LocalWriteGuard,
}

#[async_trait]
impl RegistryEntry for DatabaseEntry<'_> {
    async fn read(&self) -> Result<DeploymentRecord, RegistryError> {
        self.registry.read(&self.key).await
    }

    async fn update(
        &mut self,
        expected: u64,
        update: DeploymentUpdate,
    ) -> Result<DeploymentRecord, RegistryError> {
        let record = self.read().await?.apply(expected, update)?;
        let revision = i64::try_from(record.revision).map_err(|_| RegistryError::Storage)?;
        let previous_revision = i64::try_from(expected).map_err(|_| RegistryError::Storage)?;
        let [project, name] = key_values(&self.key);
        let written = self
            .registry
            .sql
            .execute(
                "UPDATE sandbox_project_deployments SET revision = ?, document = ?
                 WHERE project = ? AND name = ? AND revision = ?",
                &[
                    DataValue::Integer(revision),
                    DataValue::Text(serialize(&record)?),
                    project,
                    name,
                    DataValue::Integer(previous_revision),
                ],
            )
            .await
            .map_err(|_| RegistryError::Storage)?;
        if written == 0 {
            let actual = self.read().await?.revision;
            return Err(RegistryError::Conflict { expected, actual });
        }
        Ok(record)
    }
}

fn serialize(record: &DeploymentRecord) -> Result<String, RegistryError> {
    serde_json::to_string(record).map_err(|_| RegistryError::Storage)
}

fn deserialize(row: &SqlRow) -> Result<DeploymentRecord, RegistryError> {
    let document = row
        .get_by_name::<String>("document")
        .map_err(|_| RegistryError::Storage)?;
    let record: DeploymentRecord =
        serde_json::from_str(&document).map_err(|_| RegistryError::Storage)?;
    record.validate_loaded()?;
    Ok(record)
}

fn key_values(key: &DeploymentKey) -> [DataValue; 2] {
    [
        DataValue::Text(key.project().to_string()),
        DataValue::Text(key.name().to_string()),
    ]
}
