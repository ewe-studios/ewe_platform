//! The Worker's instance registry: the D1 index that forwards to the instance
//! Durable Object (spec 83 feature 05, sections 5.5 and 5.9).
//!
//! WHY: a Worker holds no instance state (invariant I1). The index lives in D1,
//! and the session lives in its Durable Object (DO). The Worker reserves a
//! name in the index, then sends the call to the DO with the checked principal.
//!
//! WHAT: [`DurableObjectRegistry`], which implements [`InstanceRegistry`] over
//! the D1 table `agent_rpc_instances` and [`InstanceStub`].
//!
//! HOW: `create` inserts the row before it calls the DO, so two callers cannot
//! reserve one name; a failed create removes the row. `list` reads one ordered
//! page. `destroy` calls the DO (which archives, then deletes) and only then
//! removes the row, so a failed archive keeps the index entry too.

use std::sync::Arc;

use crate::core::config::RegistryConfig;
use crate::core::model::{AgentRpcFuture, Device, ModelKind};
use crate::core::registry::{
    object_key, Caller, InstanceInfo, InstanceRegistry, InstanceSpec, Page, TurnEventStream,
};
use crate::error::{AgentRpcError, AgentRpcResult};
use crate::proto::v1 as pb;
use base64::Engine;
use buffa::Message;
use foundation_context::Ctx;
use foundation_core::durable::sql::{SqlExecutor, SqlStatement};
use foundation_db::wasm::bindgen::cf::D1Database;
use foundation_db::wasm::wasm_storage::D1Executor;
use foundation_db::{D1WasmStorage, DataValue, QueryStore, SqlRow};
use foundation_errstacks::ErrorTrace;

use crate::host::worker::config::ServeLimits;
use crate::host::worker::do_client::InstanceStub;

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

async fn migrate_index(database: Arc<D1Database>) -> AgentRpcResult<()> {
    let database = D1Executor::new(database);
    let columns = database
        .query(SqlStatement::plain(format!(
            "SELECT name FROM pragma_table_info('{INDEX_TABLE}')"
        )))
        .await
        .map_err(|error| AgentRpcError::Storage(error.to_string()))?;
    let has_column = |name: &str| {
        columns
            .iter()
            .any(|row| row.text(0).is_ok_and(|value| value == name))
    };
    if has_column("object_name") {
        return verify_index_version(&database).await;
    }

    let mut statements = vec![
        SqlStatement::plain(format!(
            "CREATE TABLE IF NOT EXISTS {INDEX_MIGRATIONS} (version INTEGER NOT NULL PRIMARY KEY)"
        )),
        SqlStatement::plain(format!(
            "INSERT INTO {INDEX_MIGRATIONS} (version) VALUES ({INDEX_VERSION})"
        )),
    ];
    if columns.is_empty() {
        statements.push(index_schema(INDEX_TABLE));
    } else {
        let (key, destination) = if has_column("object_key") {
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
        if verify_index_version(&database).await.is_err() {
            return Err(AgentRpcError::Storage(error.to_string()).into());
        }
    }
    Ok(())
}

async fn verify_index_version(database: &D1Executor) -> AgentRpcResult<()> {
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

/// The Worker's registry over the D1 index and the instance Durable Objects.
pub struct DurableObjectRegistry {
    env: worker::Env,
    index: Arc<D1WasmStorage>,
    config: RegistryConfig,
    limits: ServeLimits,
    ctx: Ctx,
}

impl std::fmt::Debug for DurableObjectRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DurableObjectRegistry")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl DurableObjectRegistry {
    /// Build the registry over the D1 `AGENT_RPC_DB` binding and create the
    /// index table.
    ///
    /// # Errors
    /// [`AgentRpcError::Storage`] when the table cannot be created.
    pub async fn new(
        env: worker::Env,
        database: D1Database,
        config: RegistryConfig,
        limits: ServeLimits,
        ctx: Ctx,
    ) -> AgentRpcResult<Self> {
        let database = Arc::new(database);
        migrate_index(database.clone()).await?;
        let index = Arc::new(D1WasmStorage::new(database, "agent_rpc"));
        Ok(Self {
            env,
            index,
            config,
            limits,
            ctx,
        })
    }

    fn stub(&self, caller: &Caller, object_name: &str) -> AgentRpcResult<InstanceStub> {
        let _ = &self.limits;
        InstanceStub::new(&self.env, object_name, caller.principal.subject.as_str())
    }

    async fn registered_stub(&self, caller: &Caller, name: &str) -> AgentRpcResult<InstanceStub> {
        let rows = self
            .rows(
                &format!("SELECT object_name FROM {INDEX_TABLE} WHERE object_key = ?"),
                &[DataValue::Text(Self::key(caller, name))],
            )
            .await?;
        let row = rows
            .first()
            .ok_or_else(|| AgentRpcError::InstanceNotFound(name.to_string()))?;
        let object_name = row
            .get_by_name::<String>("object_name")
            .map_err(|_| AgentRpcError::Storage("the index row has no object address".into()))?;
        self.stub(caller, &object_name)
    }

    /// The Durable Object name and D1 key of one instance.
    fn key(caller: &Caller, name: &str) -> String {
        object_key(&caller.scope, name)
    }

    /// Find the Durable Object for a name held by exactly one owner.
    ///
    /// # Errors
    /// [`AgentRpcError::InstanceNotFound`] if the name is absent or ambiguous.
    /// [`AgentRpcError::Storage`] if the index cannot be read.
    pub async fn object_key_for_name(&self, name: &str) -> AgentRpcResult<String> {
        self.object_key_for_reset(name, None).await
    }

    /// Find the object selected by the test reset request.
    ///
    /// An unscoped request succeeds only when exactly one owner holds the name.
    /// Production calls use the verified scope in [`Self::key`].
    ///
    /// # Errors
    /// [`AgentRpcError::InstanceNotFound`] if the selection is absent or ambiguous.
    /// [`AgentRpcError::Storage`] if the index cannot be read.
    pub async fn object_key_for_reset(
        &self,
        name: &str,
        scope: Option<&str>,
    ) -> AgentRpcResult<String> {
        let (filter, params) = match scope {
            Some(scope) => (
                "name = ? AND scope = ?",
                vec![
                    DataValue::Text(name.to_string()),
                    DataValue::Text(scope.to_string()),
                ],
            ),
            None => ("name = ?", vec![DataValue::Text(name.to_string())]),
        };
        let rows = self
            .rows(
                &format!("SELECT object_name FROM {INDEX_TABLE} WHERE {filter} LIMIT 2"),
                &params,
            )
            .await?;
        match rows.as_slice() {
            [row] => row
                .get_by_name::<String>("object_name")
                .map_err(|_| AgentRpcError::Storage("the index row has no key".to_string()).into()),
            _ => Err(AgentRpcError::InstanceNotFound(name.to_string()).into()),
        }
    }

    /// Validate an instance name with the registry rules.
    fn validate_name(&self, name: &str) -> AgentRpcResult<()> {
        let invalid = |why: &str| -> AgentRpcResult<()> {
            Err(AgentRpcError::InvalidName(format!("{name:?}: {why}")).into())
        };
        if name.is_empty() {
            return invalid("empty");
        }
        if name.len() > self.config.max_name_len {
            return invalid("too long");
        }
        if !name.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"._-".contains(&byte)
        }) {
            return invalid("allowed characters are a-z 0-9 . _ -");
        }
        if !name
            .bytes()
            .next()
            .is_some_and(|byte| byte.is_ascii_alphanumeric())
        {
            return invalid("must start with a letter or digit");
        }
        Ok(())
    }

    async fn rows(&self, sql: &str, params: &[DataValue]) -> AgentRpcResult<Vec<SqlRow>> {
        self.index
            .query(sql, params)
            .await
            .map_err(|error| ErrorTrace::new(AgentRpcError::Storage(error.to_string())))?
            .collect_all()
            .await
            .map_err(|error| ErrorTrace::new(AgentRpcError::Storage(error.to_string())))
    }

    async fn execute(&self, sql: &str, params: &[DataValue]) -> AgentRpcResult<u64> {
        self.index
            .execute(sql, params)
            .await
            .map_err(|error| ErrorTrace::new(AgentRpcError::Storage(error.to_string())))
    }

    fn page_size(&self, page_size: u32) -> usize {
        let size = if page_size == 0 {
            self.config.default_page_size
        } else {
            page_size.min(self.config.max_page_size)
        }
        .max(1);
        usize::try_from(size).unwrap_or(usize::MAX)
    }

    fn info_of(row: &SqlRow) -> AgentRpcResult<InstanceInfo> {
        let convert = |what: &str| AgentRpcError::Storage(format!("the index row has no {what}"));
        let name = row
            .get_by_name::<String>("name")
            .map_err(|_| convert("name"))?;
        let model = row
            .get_by_name::<String>("model")
            .map_err(|_| convert("model"))?;
        let created_unix_ms = u64::try_from(
            row.get_by_name::<i64>("created_ms")
                .map_err(|_| convert("created_ms"))?,
        )
        .unwrap_or(0);
        let turns = u64::try_from(
            row.get_by_name::<i64>("turns")
                .map_err(|_| convert("turns"))?,
        )
        .unwrap_or(0);
        Ok(InstanceInfo {
            name,
            model,
            kind: ModelKind::Api,
            device: Device::Remote,
            created_unix_ms,
            turns,
        })
    }
}

impl InstanceRegistry for DurableObjectRegistry {
    fn create<'a>(
        &'a self,
        caller: &'a Caller,
        spec: InstanceSpec,
    ) -> AgentRpcFuture<'a, InstanceInfo> {
        Box::pin(async move {
            self.validate_name(&spec.name)?;
            let scope = caller.scope.as_key().to_string();
            let key = Self::key(caller, &spec.name);
            let count = self
                .rows(
                    &format!("SELECT COUNT(*) AS n FROM {INDEX_TABLE} WHERE scope = ?"),
                    &[DataValue::Text(scope.clone())],
                )
                .await?
                .first()
                .and_then(|row| row.get_by_name::<i64>("n").ok())
                .unwrap_or(0);
            if u64::try_from(count).unwrap_or(u64::MAX)
                >= u64::try_from(self.config.max_instances).unwrap_or(u64::MAX)
            {
                return Err(AgentRpcError::InstanceLimit(self.config.max_instances).into());
            }

            let now = foundation_compact::time::unix_millis(self.ctx.clock().wall_now());
            let model = spec.model.name.clone().unwrap_or_default();
            let reserved = self
                .execute(
                    &format!(
                        "INSERT INTO {INDEX_TABLE} (object_key, object_name, scope, name, model, created_ms, turns) \
                         VALUES (?, ?, ?, ?, ?, ?, 0)"
                    ),
                    &[
                        DataValue::Text(key.clone()),
                        DataValue::Text(key.clone()),
                        DataValue::Text(scope.clone()),
                        DataValue::Text(spec.name.clone()),
                        DataValue::Text(model),
                        DataValue::Integer(now),
                    ],
                )
                .await;
            if reserved.is_err() {
                return Err(AgentRpcError::InstanceExists(spec.name).into());
            }

            let stub = self.stub(caller, &key)?;
            let body = match stub
                .unary(
                    crate::proto::v1::agent_service::procedure::CREATE_INSTANCE,
                    create_request(&spec).encode_to_vec(),
                )
                .await
            {
                Ok(body) => body,
                Err(error) => {
                    // The DO did not create the instance: release the name.
                    let _ = self
                        .execute(
                            &format!("DELETE FROM {INDEX_TABLE} WHERE object_key = ?"),
                            &[DataValue::Text(key)],
                        )
                        .await;
                    return Err(error);
                }
            };
            let info = pb::InstanceInfo::decode_from_slice(&body).map_err(|error| {
                ErrorTrace::new(AgentRpcError::Transport(format!(
                    "the instance info did not decode: {error}"
                )))
            })?;
            let _ = self
                .execute(
                    &format!(
                        "UPDATE {INDEX_TABLE} SET model = ?, created_ms = ?, turns = ? \
                         WHERE object_key = ?"
                    ),
                    &[
                        DataValue::Text(info.model.clone()),
                        DataValue::Integer(i64::try_from(info.created_unix_ms).unwrap_or(now)),
                        DataValue::Integer(i64::try_from(info.turns).unwrap_or(0)),
                        DataValue::Text(key),
                    ],
                )
                .await;
            Ok(InstanceInfo {
                name: info.name,
                model: info.model,
                kind: ModelKind::Api,
                device: Device::Remote,
                created_unix_ms: info.created_unix_ms,
                turns: info.turns,
            })
        })
    }

    fn get<'a>(&'a self, caller: &'a Caller, name: &'a str) -> AgentRpcFuture<'a, InstanceInfo> {
        Box::pin(async move {
            let rows = self
                .rows(
                    &format!(
                        "SELECT name, model, created_ms, turns FROM {INDEX_TABLE} \
                         WHERE object_key = ?"
                    ),
                    &[DataValue::Text(Self::key(caller, name))],
                )
                .await?;
            rows.first()
                .map(Self::info_of)
                .transpose()?
                .ok_or_else(|| AgentRpcError::InstanceNotFound(name.to_string()).into())
        })
    }

    fn list<'a>(
        &'a self,
        caller: &'a Caller,
        page_size: u32,
        page_token: Option<&'a str>,
    ) -> AgentRpcFuture<'a, Page<InstanceInfo>> {
        Box::pin(async move {
            let size = self.page_size(page_size);
            let after = page_token
                .filter(|token| !token.is_empty())
                .map(decode_token);
            let after = after.transpose()?.unwrap_or_default();
            let rows = self
                .rows(
                    &format!(
                        "SELECT name, model, created_ms, turns FROM {INDEX_TABLE} \
                         WHERE scope = ? AND name > ? ORDER BY name LIMIT ?"
                    ),
                    &[
                        DataValue::Text(caller.scope.as_key().to_string()),
                        DataValue::Text(after),
                        DataValue::Integer(i64::try_from(size + 1).unwrap_or(i64::MAX)),
                    ],
                )
                .await?;
            let has_more = rows.len() > size;
            let items: Vec<InstanceInfo> = rows
                .iter()
                .take(size)
                .map(Self::info_of)
                .collect::<AgentRpcResult<_>>()?;
            let next_token = has_more
                .then(|| items.last().map(|info| encode_token(&info.name)))
                .flatten();
            Ok(Page { items, next_token })
        })
    }

    fn destroy<'a>(&'a self, caller: &'a Caller, name: &'a str) -> AgentRpcFuture<'a, ()> {
        Box::pin(async move {
            let stub = self.registered_stub(caller, name).await?;
            stub.unary(
                crate::proto::v1::agent_service::procedure::DESTROY_INSTANCE,
                pb::DestroyInstanceRequest {
                    name: name.to_string(),
                    ..Default::default()
                }
                .encode_to_vec(),
            )
            .await?;
            self.execute(
                &format!("DELETE FROM {INDEX_TABLE} WHERE object_key = ?"),
                &[DataValue::Text(Self::key(caller, name))],
            )
            .await?;
            Ok(())
        })
    }

    fn start_turn<'a>(
        &'a self,
        caller: &'a Caller,
        name: &'a str,
        prompt: String,
    ) -> AgentRpcFuture<'a, TurnEventStream> {
        Box::pin(async move {
            let stub = self.registered_stub(caller, name).await?;
            let chat = pb::ChatRequest {
                instance: name.to_string(),
                prompt,
                ..Default::default()
            };
            let body = connect_envelope(&chat.encode_to_vec());
            let stream = stub
                .stream(
                    crate::proto::v1::agent_service::procedure::CHAT_STREAM,
                    body,
                )
                .await?;
            Ok(stream)
        })
    }

    fn count<'a>(&'a self, caller: &'a Caller) -> AgentRpcFuture<'a, u64> {
        Box::pin(async move {
            let count = self
                .rows(
                    &format!("SELECT COUNT(*) AS n FROM {INDEX_TABLE} WHERE scope = ?"),
                    &[DataValue::Text(caller.scope.as_key().to_string())],
                )
                .await?
                .first()
                .and_then(|row| row.get_by_name::<i64>("n").ok())
                .unwrap_or(0);
            Ok(u64::try_from(count).unwrap_or(0))
        })
    }
}

/// The wire request of one `CreateInstance`.
fn create_request(spec: &InstanceSpec) -> pb::CreateInstanceRequest {
    let device: buffa::MessageField<pb::Device, buffa::Inline<pb::Device>> = spec
        .model
        .device
        .map_or_else(buffa::MessageField::default, |device| {
            Some(device.to_wire()).into()
        });
    pb::CreateInstanceRequest {
        name: spec.name.clone(),
        model: spec.model.name.clone().unwrap_or_default(),
        system_prompt: spec.system_prompt.clone(),
        max_tokens: spec
            .max_tokens
            .and_then(|tokens| u32::try_from(tokens).ok()),
        temperature: spec.temperature,
        kind: buffa::EnumValue::Known(spec.model.kind.map_or_default(ModelKind::to_wire)),
        device,
        ..Default::default()
    }
}

/// One Connect envelope: flag zero, a big-endian length and the message.
fn connect_envelope(message: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(5 + message.len());
    out.push(0);
    out.extend_from_slice(&u32::try_from(message.len()).unwrap_or(0).to_be_bytes());
    out.extend_from_slice(message);
    out
}

fn encode_token(name: &str) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(name.as_bytes())
}

fn decode_token(token: &str) -> AgentRpcResult<String> {
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(token)
        .map_err(|_| {
            ErrorTrace::new(AgentRpcError::InvalidArgument(
                "the page token is not base64url".to_string(),
            ))
        })?;
    String::from_utf8(bytes).map_err(|_| {
        AgentRpcError::InvalidArgument("the page token is not UTF-8".to_string()).into()
    })
}
