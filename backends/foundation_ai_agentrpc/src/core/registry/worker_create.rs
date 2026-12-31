//! Reserve a Worker index entry and record a confirmed instance.

use std::future::Future;

use foundation_core::durable::streams::sql::{SqlExecutor, SqlRow, SqlStatement, SqlValue};
use foundation_errstacks::ErrorTrace;

use crate::error::{AgentRpcError, AgentRpcResult};
use crate::proto::v1::InstanceInfo;

use super::worker_index::INDEX_TABLE;

/// An instance creation error from the host.
pub enum CreateFailure {
    /// The host did not create the instance.
    Rejected(ErrorTrace<AgentRpcError>),
    /// The host may have created the instance.
    Unconfirmed(ErrorTrace<AgentRpcError>),
}

/// The index fields that identify one creation request.
pub struct IndexClaim<'a> {
    /// The scoped index key and the address for a new object.
    pub key: &'a str,
    /// The owner's scope.
    pub scope: &'a str,
    /// The requested instance name.
    pub name: &'a str,
    /// The requested model name, if any.
    pub model: &'a str,
    /// The time at which this Worker starts the request.
    pub created_ms: i64,
    /// The unique identifier for this attempt.
    pub token: &'a str,
    /// The maximum number of instances for this scope.
    pub max_instances: usize,
}

impl IndexClaim<'_> {
    /// Prepare the client, reserve the name, and submit the create request.
    ///
    /// A confirmed rejection releases the reservation. An uncertain reply
    /// keeps it. Confirmed creation updates the index with the host's reply.
    ///
    /// # Errors
    /// Returns the client, index, or instance error.
    pub async fn create<C, F>(
        &self,
        index: &dyn SqlExecutor,
        prepare: impl FnOnce() -> AgentRpcResult<C>,
        submit: impl FnOnce(C) -> F,
    ) -> AgentRpcResult<InstanceInfo>
    where
        F: Future<Output = Result<InstanceInfo, CreateFailure>>,
    {
        let client = prepare()?;
        self.reserve(index).await?;
        match submit(client).await {
            Ok(info) => {
                if info.name != self.name {
                    return Err(AgentRpcError::Transport(
                        "the instance reply has a different name".into(),
                    )
                    .into());
                }
                self.record(index, &info).await?;
                Ok(info)
            }
            Err(CreateFailure::Rejected(rejected)) => {
                if let Err(error) = self.release(index).await {
                    let context = AgentRpcError::Storage(format!(
                        "the instance rejected creation ({rejected}); cleanup failed ({error})"
                    ));
                    return Err(error.change_context(context).attach_opaque(rejected));
                }
                Err(rejected)
            }
            Err(CreateFailure::Unconfirmed(error)) => Err(error),
        }
    }

    async fn reserve(&self, index: &dyn SqlExecutor) -> AgentRpcResult<()> {
        let rows = index
            .query(SqlStatement::new(
                format!(
                    "INSERT INTO {INDEX_TABLE} \
                     (object_key, object_name, scope, name, model, created_ms, turns, claim_token) \
                     SELECT ?, ?, ?, ?, ?, ?, 0, ? \
                     WHERE (SELECT COUNT(*) FROM {INDEX_TABLE} WHERE scope = ?) < ? \
                     ON CONFLICT (object_key) DO NOTHING RETURNING object_key"
                ),
                vec![
                    self.key(),
                    self.key(),
                    SqlValue::Text(self.scope.into()),
                    SqlValue::Text(self.name.into()),
                    SqlValue::Text(self.model.into()),
                    SqlValue::Integer(self.created_ms),
                    self.token(),
                    SqlValue::Text(self.scope.into()),
                    SqlValue::Integer(i64::try_from(self.max_instances).unwrap_or(i64::MAX)),
                ],
            ))
            .await
            .map_err(|error| AgentRpcError::Storage(format!("reserve the instance: {error}")))?;
        if self.returned_key(&rows)? {
            return Ok(());
        }

        let existing = index
            .query(SqlStatement::new(
                format!("SELECT object_key FROM {INDEX_TABLE} WHERE object_key = ?"),
                vec![self.key()],
            ))
            .await
            .map_err(|error| AgentRpcError::Storage(format!("check the instance name: {error}")))?;
        if !self.returned_key(&existing)? {
            return Err(AgentRpcError::InstanceLimit(self.max_instances).into());
        }
        Err(AgentRpcError::InstanceExists(self.name.into()).into())
    }

    async fn release(&self, index: &dyn SqlExecutor) -> AgentRpcResult<()> {
        let rows = index
            .query(SqlStatement::new(
                format!(
                    "DELETE FROM {INDEX_TABLE} WHERE object_key = ? AND claim_token = ? RETURNING object_key"
                ),
                vec![self.key(), self.token()],
            ))
            .await
            .map_err(|error| AgentRpcError::Storage(format!("release the instance name: {error}")))?;
        if !self.returned_key(&rows)? {
            return Err(AgentRpcError::Storage(
                "the rejected instance reservation is absent".into(),
            )
            .into());
        }
        Ok(())
    }

    async fn record(&self, index: &dyn SqlExecutor, info: &InstanceInfo) -> AgentRpcResult<()> {
        let created_ms = i64::try_from(info.created_unix_ms).map_err(|_| {
            AgentRpcError::Storage(
                "the accepted instance creation time exceeds the index range".into(),
            )
        })?;
        let turns = i64::try_from(info.turns).map_err(|_| {
            AgentRpcError::Storage(
                "the accepted instance turn count exceeds the index range".into(),
            )
        })?;
        let rows = index
            .query(SqlStatement::new(
                format!(
                    "UPDATE {INDEX_TABLE} SET model = ?, created_ms = ?, turns = ?, claim_token = NULL \
                     WHERE object_key = ? AND claim_token = ? RETURNING object_key"
                ),
                vec![
                    SqlValue::Text(info.model.clone()),
                    SqlValue::Integer(created_ms),
                    SqlValue::Integer(turns),
                    self.key(),
                    self.token(),
                ],
            ))
            .await
            .map_err(|error| AgentRpcError::Storage(format!("update the accepted instance: {error}")))?;
        if !self.returned_key(&rows)? {
            return Err(AgentRpcError::Storage(
                "the accepted instance reservation is absent".into(),
            )
            .into());
        }
        Ok(())
    }

    fn returned_key(&self, rows: &[SqlRow]) -> AgentRpcResult<bool> {
        match rows {
            [] => Ok(false),
            [row] if row.text(0).is_ok_and(|key| key == self.key) => Ok(true),
            _ => Err(
                AgentRpcError::Storage("the instance index returned an invalid key".into()).into(),
            ),
        }
    }

    fn token(&self) -> SqlValue {
        SqlValue::Text(self.token.into())
    }

    fn key(&self) -> SqlValue {
        SqlValue::Text(self.key.into())
    }
}
