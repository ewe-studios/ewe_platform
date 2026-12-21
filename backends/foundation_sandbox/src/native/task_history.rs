//! Keep native task intent, history and the synchronization queue in one record.

use std::sync::Arc;

use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::{native_fs::NativeFileLock, NativeFs};
use foundation_nativeapis::shared::vfs::{AsyncVfsDirectory, AsyncVfsFileSystem, VfsError};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::project_deploy::{RegistryError, RegistryFiles};
use crate::shared::control::record::created_unix_ms;
use crate::shared::control::SandboxProvider;
use crate::shared::limits::SandboxLimits;
use crate::shared::task_history::{
    TaskDescriptor, TaskEvent, TaskEventMetadata, TaskEvidence, TaskHistorySnapshot,
    TaskHistorySyncRequest, TaskHistorySyncResponse, TaskId, TaskReason, TaskRecovery, TaskScope,
    TaskState, TaskStep, TaskTiming, TaskToolVersion, TaskWriter, TASK_HISTORY_VERSION,
};

const DIRECTORY: &str = "/sandbox-task-history";

/// A history failure that contains no task inputs or credential details.
#[derive(Clone, Copy, Debug, derive_more::Display, derive_more::Error)]
pub enum TaskStoreError {
    #[display("the task does not exist in the verified scope")]
    Missing,
    #[display("another process holds the task write lock")]
    Busy,
    #[display("the task revision changed")]
    Stale,
    #[display("the task history has a conflicting record or event")]
    Conflict,
    #[display("the task is complete")]
    Complete,
    #[display("the private task store cannot save or read the record")]
    Storage,
    #[display("the verified control plane cannot synchronize this task")]
    Remote,
    #[display("cancellation is requested for this task")]
    CancellationRequested,
}

impl From<RegistryError> for TaskStoreError {
    fn from(error: RegistryError) -> Self {
        match error {
            RegistryError::Busy => Self::Busy,
            _ => Self::Storage,
        }
    }
}

/// The current native record and both writer sequences.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskRecord {
    pub version: u8,
    pub descriptor: TaskDescriptor,
    pub revision: u64,
    pub attempt: u32,
    pub state: TaskState,
    pub cancellation_requested: bool,
    pub client_events: Vec<TaskEvent>,
    pub server_events: Vec<TaskEvent>,
    pub acknowledged_client_sequence: u64,
    #[serde(default)]
    pub remote_client_sequence: u64,
    pub remote: Option<TaskHistorySnapshot>,
    #[serde(default)]
    pub recovery: Option<RecoveryIntent>,
    /// Retries accepted by this local writer without a remote claim.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub local_retries: Vec<TaskRetryTime>,
}

/// The recorded start of one local retry.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskRetryTime {
    pub attempt: u32,
    pub timestamp_ms: u64,
}

/// The durable reference to a recovery claim and its requested action.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecoveryIntent {
    pub id: TaskId,
    pub action: TaskRecovery,
    #[serde(default)]
    pub release_ready: bool,
}

impl TaskRecord {
    fn new(descriptor: TaskDescriptor) -> Self {
        Self {
            version: TASK_HISTORY_VERSION,
            descriptor,
            revision: 0,
            attempt: 1,
            state: TaskState::Queued,
            cancellation_requested: false,
            client_events: Vec::new(),
            server_events: Vec::new(),
            acknowledged_client_sequence: 0,
            remote_client_sequence: 0,
            remote: None,
            recovery: None,
            local_retries: Vec::new(),
        }
    }

    /// Read client timing from the saved events and accepted retry records.
    #[must_use]
    pub fn client_timing(&self) -> TaskTiming {
        let mut timing =
            TaskTiming::from_events(Some(self.descriptor.created_ms), &self.client_events);
        if let Some(retry) = self.local_retries.last() {
            timing.last_retry_ms = Some(retry.timestamp_ms);
            if self
                .client_events
                .last()
                .is_none_or(|event| event.attempt < retry.attempt)
            {
                timing.updated_ms = Some(retry.timestamp_ms);
                timing.completed_ms = None;
            }
        }
        timing
    }

    /// Send only client events that the control plane has yet to confirm.
    #[must_use]
    pub fn sync_request(&self, window: usize) -> TaskHistorySyncRequest {
        let events: Vec<_> = self
            .client_events
            .iter()
            .filter(|event| event.sequence > self.acknowledged_client_sequence)
            .take(window)
            .cloned()
            .collect();
        let after_client_sequence = events
            .last()
            .map_or_else(|| sequence(&self.client_events), |event| event.sequence);
        TaskHistorySyncRequest {
            id: self.descriptor.id.clone(),
            initial: self.remote.is_none().then(|| self.descriptor.clone()),
            events,
            after_server_sequence: sequence(&self.server_events),
            after_client_sequence,
        }
    }

    fn append(
        &mut self,
        ctx: &Ctx,
        step: TaskStep,
        state: TaskState,
        evidence: Option<TaskEvidence>,
        reason: Option<TaskReason>,
    ) -> Result<(), TaskStoreError> {
        if self.state == TaskState::Completed {
            return Err(TaskStoreError::Complete);
        }
        self.client_events.push(TaskEvent {
            task: self.descriptor.id.clone(),
            writer: TaskWriter::Client,
            sequence: sequence(&self.client_events)
                .checked_add(1)
                .ok_or(TaskStoreError::Storage)?,
            attempt: self.attempt,
            timestamp_ms: created_unix_ms(ctx),
            step,
            previous: self.state,
            state,
            evidence,
            reason,
            metadata: TaskEventMetadata {
                tool_version: TaskToolVersion::running(),
                ..TaskEventMetadata::default()
            },
        });
        self.state = state;
        Ok(())
    }

    fn save_sync(&mut self, reply: TaskHistorySyncResponse) -> Result<(), TaskStoreError> {
        let remote = reply.snapshot;
        if remote.descriptor != self.descriptor
            || self.remote.as_ref().is_some_and(|saved| {
                remote.revision < saved.revision
                    || (remote.revision == saved.revision && &remote != saved)
            })
            || reply.acknowledged_client_sequence < self.remote_client_sequence
        {
            return Err(TaskStoreError::Conflict);
        }
        merge_events(
            &self.descriptor.id,
            TaskWriter::Client,
            &mut self.client_events,
            reply.client_events,
        )?;
        merge_events(
            &self.descriptor.id,
            TaskWriter::ControlPlane,
            &mut self.server_events,
            reply.events,
        )?;
        self.remote_client_sequence = reply.acknowledged_client_sequence;
        self.acknowledged_client_sequence = reply
            .acknowledged_client_sequence
            .min(sequence(&self.client_events));
        if sequence(&self.server_events) > remote.last_server_sequence
            || self
                .client_events
                .last()
                .is_some_and(|event| event.attempt > remote.attempt)
        {
            return Err(TaskStoreError::Conflict);
        }
        self.cancellation_requested |= self
            .client_events
            .iter()
            .chain(&self.server_events)
            .any(|event| event.reason == Some(TaskReason::CancelRequested));
        self.attempt = remote.attempt;
        self.remote = Some(remote);
        if let Some(event) = self.client_events.last() {
            self.state = event.state;
        }
        Ok(())
    }
}

fn sequence(events: &[TaskEvent]) -> u64 {
    events.last().map_or(0, |event| event.sequence)
}

fn merge_events(
    id: &TaskId,
    writer: TaskWriter,
    events: &mut Vec<TaskEvent>,
    delivered: Vec<TaskEvent>,
) -> Result<(), TaskStoreError> {
    for event in delivered {
        if &event.task != id
            || event.writer != writer
            || event.sequence == 0
            || !event.has_safe_metadata()
            || event
                .evidence
                .as_ref()
                .is_some_and(|evidence| !evidence.is_safe())
        {
            return Err(TaskStoreError::Conflict);
        }
        if event.sequence <= sequence(events) {
            let index =
                usize::try_from(event.sequence - 1).map_err(|_| TaskStoreError::Conflict)?;
            if events.get(index) != Some(&event) {
                return Err(TaskStoreError::Conflict);
            }
            continue;
        }
        if sequence(events).checked_add(1) != Some(event.sequence)
            || events
                .last()
                .is_some_and(|last| last.state != event.previous || last.attempt > event.attempt)
        {
            return Err(TaskStoreError::Conflict);
        }
        events.push(event);
    }
    Ok(())
}

/// Read scoped metadata and atomically replace a task record with its appended event.
pub struct TaskStore {
    files: NativeFs,
    records: RegistryFiles<NativeFs>,
    window: usize,
}

impl TaskStore {
    /// Use the client's private settings directory and message size budget.
    #[must_use]
    pub fn new(ctx: &Ctx, files: NativeFs, limits: &SandboxLimits) -> Self {
        let mut records = RegistryFiles::new(ctx, files.clone());
        records.max_record_bytes = limits.max_message_bytes as u64;
        Self {
            files,
            records,
            window: limits.max_task_history_window,
        }
    }

    /// Save the descriptor and first intent before a command takes an action.
    ///
    /// # Errors
    /// Reports a conflicting identifier or an unavailable private store.
    pub async fn begin(
        &self,
        ctx: &Ctx,
        descriptor: TaskDescriptor,
    ) -> Result<(TaskRecord, NativeFileLock), TaskStoreError> {
        let lease = self.lease(&descriptor.scope, &descriptor.id).await?;
        let guard = self.record_lock(&descriptor.scope, &descriptor.id).await?;
        if self
            .read(&descriptor.scope, &descriptor.id)
            .await?
            .is_some()
        {
            return Err(TaskStoreError::Conflict);
        }
        let mut record = TaskRecord::new(descriptor);
        record.append(ctx, TaskStep::RecordIntent, TaskState::Running, None, None)?;
        self.write(&mut record).await?;
        drop(guard);
        Ok((record, lease))
    }

    /// Install a verified remote descriptor before importing its event streams.
    ///
    /// # Errors
    /// Rejects a conflicting local descriptor.
    pub async fn import(&self, descriptor: TaskDescriptor) -> Result<TaskRecord, TaskStoreError> {
        let _guard = self.record_lock(&descriptor.scope, &descriptor.id).await?;
        if let Some(existing) = self.read(&descriptor.scope, &descriptor.id).await? {
            return if existing.descriptor == descriptor {
                Ok(existing)
            } else {
                Err(TaskStoreError::Conflict)
            };
        }
        let mut record = TaskRecord::new(descriptor);
        self.write(&mut record).await?;
        Ok(record)
    }

    /// Open an operation lock that releases after interruption or normal exit.
    ///
    /// # Errors
    /// Reports a concurrent writer or a private storage failure.
    pub async fn lease(
        &self,
        scope: &TaskScope,
        id: &TaskId,
    ) -> Result<NativeFileLock, TaskStoreError> {
        self.lock(scope, &format!("{id}.operation.lock")).await
    }

    async fn record_lock(
        &self,
        scope: &TaskScope,
        id: &TaskId,
    ) -> Result<NativeFileLock, TaskStoreError> {
        self.lock(scope, &format!("{id}.lock")).await
    }

    async fn lock(&self, scope: &TaskScope, name: &str) -> Result<NativeFileLock, TaskStoreError> {
        let directory = scope_directory(scope)?;
        match self.files.mkdir_async(DIRECTORY.into()).await {
            Ok(()) => {}
            Err(error)
                if matches!(error.current_context(), VfsError::AlreadyExists { .. })
                    || matches!(error.current_context(),
                        VfsError::Io { source } if source.kind() == std::io::ErrorKind::AlreadyExists
                    ) => {}
            Err(_) => return Err(TaskStoreError::Storage),
        }
        self.records
            .lock(&directory, name)
            .await
            .map_err(Into::into)
    }

    /// Read only within the scope provided by the authenticated caller.
    ///
    /// # Errors
    /// Rejects corrupt or mismatched records.
    pub async fn read(
        &self,
        scope: &TaskScope,
        id: &TaskId,
    ) -> Result<Option<TaskRecord>, TaskStoreError> {
        let path = format!("{}/{id}.json", scope_directory(scope)?);
        let Some(data) = self.records.read_record_bytes(path, true).await? else {
            return Ok(None);
        };
        let record: TaskRecord =
            serde_json::from_slice(&data).map_err(|_| TaskStoreError::Storage)?;
        if &record.descriptor.scope != scope
            || &record.descriptor.id != id
            || record.version != TASK_HISTORY_VERSION
            || record.revision == 0
        {
            return Err(TaskStoreError::Conflict);
        }
        Ok(Some(record))
    }

    /// Read the saved history for one verified scope.
    ///
    /// # Errors
    /// Reports corrupt records or a storage failure.
    pub async fn list(&self, scope: &TaskScope) -> Result<Vec<TaskRecord>, TaskStoreError> {
        let directory = match self
            .files
            .open_directory_async(scope_directory(scope)?)
            .await
        {
            Ok(directory) => directory,
            Err(error)
                if matches!(error.current_context(), VfsError::NotFound { .. })
                    || matches!(error.current_context(), VfsError::Io { source } if source.kind() == std::io::ErrorKind::NotFound) =>
            {
                return Ok(Vec::new())
            }
            Err(_) => return Err(TaskStoreError::Storage),
        };
        let mut output = Vec::new();
        for entry in directory
            .list_async()
            .await
            .map_err(|_| TaskStoreError::Storage)?
        {
            let Some(id) = entry.name.strip_suffix(".json") else {
                continue;
            };
            let id = id.parse().map_err(|_| TaskStoreError::Conflict)?;
            if let Some(record) = self.read(scope, &id).await? {
                output.push(record);
            }
        }
        output.sort_by_key(|record| record.descriptor.created_ms);
        Ok(output)
    }

    /// Compare the saved revision and commit one record with its new events.
    ///
    /// # Errors
    /// Rejects stale writers, foreign scopes and unsafe event evidence.
    pub async fn change(
        &self,
        scope: &TaskScope,
        id: &TaskId,
        expected: u64,
        transition: impl FnOnce(&mut TaskRecord) -> Result<(), TaskStoreError>,
    ) -> Result<TaskRecord, TaskStoreError> {
        let _guard = self.record_lock(scope, id).await?;
        let mut record = self.read(scope, id).await?.ok_or(TaskStoreError::Missing)?;
        if record.revision != expected {
            return Err(TaskStoreError::Stale);
        }
        let descriptor = record.descriptor.clone();
        let old_client = record.client_events.clone();
        let old_server = record.server_events.clone();
        transition(&mut record)?;
        if record.descriptor != descriptor
            || record.revision != expected
            || record.version != TASK_HISTORY_VERSION
            || !record.client_events.starts_with(&old_client)
            || !record.server_events.starts_with(&old_server)
        {
            return Err(TaskStoreError::Conflict);
        }
        self.write(&mut record).await?;
        Ok(record)
    }

    /// Record a cancellation request while a command still holds the operation lock.
    ///
    /// # Errors
    /// Rejects an unknown, stale, or completed task.
    pub async fn request_cancel(
        &self,
        ctx: &Ctx,
        scope: &TaskScope,
        id: &TaskId,
    ) -> Result<(), TaskStoreError> {
        let current = self.read(scope, id).await?.ok_or(TaskStoreError::Missing)?;
        if current.cancellation_requested {
            return Ok(());
        }
        self.change(scope, id, current.revision, |record| {
            record.cancellation_requested = true;
            record.append(
                ctx,
                TaskStep::Reconcile,
                record.state,
                None,
                Some(TaskReason::CancelRequested),
            )
        })
        .await?;
        Ok(())
    }

    /// Save a verified synchronization response at the current local revision.
    ///
    /// # Errors
    /// Rejects stale revisions, sequence gaps, and conflicting deliveries.
    pub async fn apply_sync(
        &self,
        scope: &TaskScope,
        id: &TaskId,
        expected: u64,
        response: TaskHistorySyncResponse,
    ) -> Result<TaskRecord, TaskStoreError> {
        self.change(scope, id, expected, |record| record.save_sync(response))
            .await
    }

    async fn write(&self, record: &mut TaskRecord) -> Result<(), TaskStoreError> {
        if record
            .client_events
            .iter()
            .chain(&record.server_events)
            .any(|event| {
                event
                    .evidence
                    .as_ref()
                    .is_some_and(|value| !value.is_safe())
            })
        {
            return Err(TaskStoreError::Conflict);
        }
        record.revision = record
            .revision
            .checked_add(1)
            .ok_or(TaskStoreError::Storage)?;
        let bytes = serde_json::to_vec(record).map_err(|_| TaskStoreError::Storage)?;
        self.records
            .write_record_bytes(
                &scope_directory(&record.descriptor.scope)?,
                &format!("{}.json", record.descriptor.id),
                &bytes,
                0o600,
            )
            .await
            .map_err(Into::into)
    }
}

fn scope_directory(scope: &TaskScope) -> Result<String, TaskStoreError> {
    let bytes = serde_json::to_vec(scope).map_err(|_| TaskStoreError::Storage)?;
    let mut digest = Sha256::new();
    digest.update(b"ewe-sandbox-task-scope-v1");
    digest.update(bytes);
    Ok(format!("{DIRECTORY}/{:x}", digest.finalize()))
}

/// A command's task context, with one live writer lease.
#[derive(Clone)]
pub struct TaskRun {
    store: Arc<TaskStore>,
    descriptor: TaskDescriptor,
    remote: Option<Arc<dyn SandboxProvider>>,
    _lease: Arc<NativeFileLock>,
}

impl TaskRun {
    /// Save and synchronize the operation intent before returning a live writer.
    ///
    /// # Errors
    /// Reports local recording or remote synchronization failure.
    pub async fn start(
        ctx: &Ctx,
        store: Arc<TaskStore>,
        descriptor: TaskDescriptor,
        remote: Option<Arc<dyn SandboxProvider>>,
    ) -> Result<Self, TaskStoreError> {
        let (_, lease) = store.begin(ctx, descriptor.clone()).await?;
        let run = Self {
            store,
            descriptor,
            remote,
            _lease: Arc::new(lease),
        };
        if run.remote.is_some() {
            run.sync().await?;
        }
        Ok(run)
    }

    /// Take the existing operation lock before a recovery attempt.
    ///
    /// # Errors
    /// Reports a concurrent operation or an unavailable task store.
    pub async fn recover(
        store: Arc<TaskStore>,
        descriptor: TaskDescriptor,
        remote: Option<Arc<dyn SandboxProvider>>,
    ) -> Result<Self, TaskStoreError> {
        let lease = store.lease(&descriptor.scope, &descriptor.id).await?;
        Ok(Self {
            store,
            descriptor,
            remote,
            _lease: Arc::new(lease),
        })
    }

    /// Get the stable task identifier for remote request metadata.
    #[must_use]
    pub fn id(&self) -> &TaskId {
        &self.descriptor.id
    }

    /// Read the latest record while this process owns the operation.
    ///
    /// # Errors
    /// Reports an unavailable record or a corrupt entry.
    pub async fn current(&self) -> Result<TaskRecord, TaskStoreError> {
        self.store
            .read(&self.descriptor.scope, self.id())
            .await?
            .ok_or(TaskStoreError::Missing)
    }

    /// Save one client event before the associated step starts or reports its result.
    ///
    /// # Errors
    /// Reports a stale revision, closed task, or recording failure.
    pub async fn event(
        &self,
        ctx: &Ctx,
        step: TaskStep,
        state: TaskState,
        evidence: Option<TaskEvidence>,
        reason: Option<TaskReason>,
    ) -> Result<TaskRecord, TaskStoreError> {
        let record = self.current().await?;
        self.store
            .change(
                &self.descriptor.scope,
                self.id(),
                record.revision,
                move |entry| entry.append(ctx, step, state, evidence, reason),
            )
            .await
    }

    /// Stop before the next side effect when the operator requests cancellation.
    ///
    /// # Errors
    /// Reports a cancellation request or an unreadable task.
    pub async fn check_cancel(&self) -> Result<(), TaskStoreError> {
        if self.current().await?.cancellation_requested {
            return Err(TaskStoreError::CancellationRequested);
        }
        Ok(())
    }

    /// Send the durable queue and save a contiguous response before acknowledging it.
    ///
    /// # Errors
    /// Rejects conflicting or incomplete synchronization.
    pub async fn sync(&self) -> Result<TaskRecord, TaskStoreError> {
        let Some(remote) = &self.remote else {
            return self.current().await;
        };
        loop {
            let current = self.current().await?;
            let request = current.sync_request(self.store.window);
            let response = remote
                .task_history_sync(request)
                .await
                .map_err(|_| TaskStoreError::Remote)?;
            let next = self
                .store
                .apply_sync(
                    &self.descriptor.scope,
                    self.id(),
                    current.revision,
                    response,
                )
                .await?;
            let remote_sequence = next
                .remote
                .as_ref()
                .ok_or(TaskStoreError::Remote)?
                .last_server_sequence;
            if next.acknowledged_client_sequence == sequence(&next.client_events)
                && next.acknowledged_client_sequence == next.remote_client_sequence
                && sequence(&next.server_events) == remote_sequence
            {
                return Ok(next);
            }
            if current.acknowledged_client_sequence == next.acknowledged_client_sequence
                && sequence(&current.server_events) == sequence(&next.server_events)
            {
                return Err(TaskStoreError::Conflict);
            }
        }
    }

    /// Retain the same claim if the remote acknowledgment is lost.
    ///
    /// # Errors
    /// Rejects a second action while a different claim remains active.
    pub async fn recovery_intent(
        &self,
        ctx: &Ctx,
        action: TaskRecovery,
    ) -> Result<TaskId, TaskStoreError> {
        let current = self.current().await?;
        if let Some(intent) = current.recovery {
            return if intent.action == action {
                Ok(intent.id)
            } else {
                Err(TaskStoreError::Busy)
            };
        }
        let id = TaskId::generate(ctx);
        self.store
            .change(
                &self.descriptor.scope,
                self.id(),
                current.revision,
                |record| {
                    record.recovery = Some(RecoveryIntent {
                        id: id.clone(),
                        action,
                        release_ready: false,
                    });
                    if self.remote.is_none() && action == TaskRecovery::Retry {
                        record.attempt = record
                            .attempt
                            .checked_add(1)
                            .ok_or(TaskStoreError::Storage)?;
                        record.local_retries.push(TaskRetryTime {
                            attempt: record.attempt,
                            timestamp_ms: created_unix_ms(ctx),
                        });
                    }
                    Ok(())
                },
            )
            .await?;
        Ok(id)
    }

    /// Save the end of reconciliation before requesting claim release.
    ///
    /// # Errors
    /// Rejects a different claim or a stale revision.
    pub async fn mark_release_ready(&self, claim: &TaskId) -> Result<(), TaskStoreError> {
        let current = self.current().await?;
        self.store
            .change(
                &self.descriptor.scope,
                self.id(),
                current.revision,
                |record| {
                    let intent = record
                        .recovery
                        .as_mut()
                        .filter(|intent| &intent.id == claim)
                        .ok_or(TaskStoreError::Conflict)?;
                    intent.release_ready = true;
                    Ok(())
                },
            )
            .await?;
        Ok(())
    }

    /// Clear a recovery intent only after reconciliation and claim release.
    ///
    /// # Errors
    /// Rejects a different claim or a stale revision.
    pub async fn release_intent(&self, claim: &TaskId) -> Result<(), TaskStoreError> {
        let current = self.current().await?;
        self.store
            .change(
                &self.descriptor.scope,
                self.id(),
                current.revision,
                |record| {
                    if record.recovery.as_ref().map(|intent| &intent.id) != Some(claim) {
                        return Err(TaskStoreError::Conflict);
                    }
                    record.recovery = None;
                    Ok(())
                },
            )
            .await?;
        Ok(())
    }
}

#[cfg(feature = "deploy-cloudflare-cli")]
pub(crate) async fn record_step(
    ctx: &Ctx,
    step: TaskStep,
    evidence: Option<TaskEvidence>,
) -> Result<(), crate::host_client::NamedHostError> {
    let Some(run) = ctx.get::<TaskRun>() else {
        return Ok(());
    };
    let record = async {
        run.check_cancel().await?;
        run.event(ctx, step, TaskState::Running, evidence, None)
            .await?;
        run.sync().await
    }
    .await;
    record.map(|_| ()).map_err(history_error)
}

#[cfg(feature = "deploy-cloudflare-cli")]
pub(crate) async fn record_cleanup(
    ctx: &Ctx,
    evidence: Option<TaskEvidence>,
) -> Result<(), crate::host_client::NamedHostError> {
    let Some(run) = ctx.get::<TaskRun>() else {
        return Ok(());
    };
    run.event(ctx, TaskStep::Cleanup, TaskState::Running, evidence, None)
        .await
        .map_err(history_error)?;
    run.sync().await.map(|_| ()).map_err(history_error)
}

#[cfg(feature = "deploy-cloudflare-cli")]
pub(crate) async fn record_outcome(
    ctx: &Ctx,
    step: TaskStep,
    state: TaskState,
    evidence: Option<TaskEvidence>,
    reason: Option<TaskReason>,
) -> Result<(), crate::host_client::NamedHostError> {
    let Some(run) = ctx.get::<TaskRun>() else {
        return Ok(());
    };
    run.event(ctx, step, state, evidence, reason)
        .await
        .map(|_| ())
        .map_err(history_error)
}

#[cfg(feature = "deploy-cloudflare-cli")]
pub(crate) fn history_error(error: TaskStoreError) -> crate::host_client::NamedHostError {
    crate::host_client::NamedHostError::Sandbox(crate::shared::error::SandboxError::Io {
        op: "save sandbox task history".into(),
        message: error.to_string(),
    })
}
