//! Schema migration for the Cloudflare Worker instance index.

use foundation_core::durable::sql::{SqlExecutor, SqlStatement};

use crate::error::{AgentRpcError, AgentRpcResult};

/// The D1 table of the instance index.
pub const INDEX_TABLE: &str = "agent_rpc_instances";

const INDEX_MIGRATIONS: &str = "agent_rpc_index_migrations";
const INDEX_VERSION: u8 = 1;
const MIGRATING_TABLE: &str = "agent_rpc_instances_migrating";

fn index_schema(table: &str) -> SqlStatement {
    SqlStatement::plain(format!(
        "CREATE TABLE {table} (\
         object_key TEXT NOT NULL PRIMARY KEY, \
         object_name TEXT NOT NULL, \
         scope TEXT NOT NULL, \
         name TEXT NOT NULL, \
         model TEXT NOT NULL, \
         created_ms INTEGER NOT NULL, \
         turns INTEGER NOT NULL DEFAULT 0)"
    ))
}

/// Migrate the Cloudflare database (D1) index for the Worker registry.
///
/// Preserve each row's existing object address. Apply the schema change and
/// version marker in one transaction.
///
/// # Errors
/// Returns a storage error if the column names cannot be read or decoded,
/// or if the migration fails and the expected version marker is absent.
pub async fn migrate_index(database: &dyn SqlExecutor) -> AgentRpcResult<()> {
    let columns = database
        .query(SqlStatement::plain(format!(
            "SELECT name FROM pragma_table_info('{INDEX_TABLE}')"
        )))
        .await
        .map_err(|error| AgentRpcError::Storage(error.to_string()))?;
    let names = columns
        .iter()
        .map(|row| row.text(0))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| AgentRpcError::Storage(format!("read index column name: {error}")))?;
    if names.contains(&"object_name") {
        return verify_index_version(database).await;
    }

    let mut statements = vec![
        SqlStatement::plain(format!(
            "CREATE TABLE IF NOT EXISTS {INDEX_MIGRATIONS} (version INTEGER NOT NULL PRIMARY KEY)"
        )),
        SqlStatement::plain(format!(
            "INSERT INTO {INDEX_MIGRATIONS} (version) VALUES ({INDEX_VERSION})"
        )),
    ];
    if names.is_empty() {
        statements.push(index_schema(INDEX_TABLE));
    } else {
        let (key, destination) = if names.contains(&"object_key") {
            ("object_key", "object_key")
        } else {
            // The composite-key schema addressed the object by its plain name.
            ("scope || '/' || name", "name")
        };
        statements.extend([
            index_schema(MIGRATING_TABLE),
            SqlStatement::plain(format!(
                "INSERT INTO {MIGRATING_TABLE} (object_key, object_name, scope, name, model, created_ms, turns) \
                 SELECT {key}, {destination}, scope, name, model, created_ms, turns FROM {INDEX_TABLE}"
            )),
            SqlStatement::plain(format!("DROP TABLE {INDEX_TABLE}")),
            SqlStatement::plain(format!("ALTER TABLE {MIGRATING_TABLE} RENAME TO {INDEX_TABLE}")),
        ]);
    }

    if let Err(error) = database.transaction(statements).await {
        // A second Worker can finish this migration after the column read.
        if verify_index_version(database).await.is_err() {
            return Err(AgentRpcError::Storage(error.to_string()).into());
        }
    }
    Ok(())
}

async fn verify_index_version(database: &dyn SqlExecutor) -> AgentRpcResult<()> {
    let rows = database
        .query(SqlStatement::plain(format!(
            "SELECT version FROM {INDEX_MIGRATIONS} WHERE version = {INDEX_VERSION}"
        )))
        .await
        .map_err(|error| AgentRpcError::Storage(error.to_string()))?;
    if rows.is_empty() {
        return Err(AgentRpcError::Storage("the index migration marker is absent".into()).into());
    }
    Ok(())
}
