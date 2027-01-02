//! Apply authorized task changes before a store confirms them.

use serde::{Deserialize, Serialize};

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::task_history::{
    TaskDescriptor, TaskEvent, TaskEventMetadata, TaskEvidence, TaskHistoryRecoverRequest,
    TaskHistoryReleaseRequest, TaskHistorySnapshot, TaskHistorySyncRequest,
    TaskHistorySyncResponse, TaskId, TaskOperation, TaskReason, TaskRecovery, TaskScope, TaskState,
    TaskStep, TaskToolVersion, TaskWriter, TASK_HISTORY_VERSION,
};

/// Task and recovery claim metadata from one authenticated call.
#[cfg(any(
    all(target_family = "wasm", feature = "cloudflare"),
    not(target_family = "wasm"),
))]
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct HistoryCall {
    pub(crate) id: TaskId,
    pub(crate) claim: Option<TaskId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) deadline_ms: Option<u64>,
}

#[cfg(any(
    all(target_family = "wasm", feature = "cloudflare"),
    not(target_family = "wasm"),
))]
impl HistoryCall {
    pub(crate) fn from_rpc(ctx: &foundation_connectrpc::RpcCtx) -> SandboxResult<Option<Self>> {
        let mut call = Self::from_headers(&ctx.request.headers)?;
        if let Some(call) = &mut call {
            call.deadline_ms = observed_deadline_ms(ctx);
        }
        Ok(call)
    }

    pub(crate) fn metadata(&self) -> TaskEventMetadata {
        TaskEventMetadata {
            deadline_ms: self.deadline_ms,
            ..TaskEventMetadata::default()
        }
    }

    pub(crate) fn from_headers(
        headers: &foundation_netio::shared::http::SimpleHeaders,
    ) -> SandboxResult<Option<Self>> {
        use crate::shared::task_history::{TASK_CLAIM_HEADER, TASK_ID_HEADER};
        use foundation_netio::shared::http::SimpleHeader;

        let header = |name| headers.get(&SimpleHeader::custom(name)).map(Vec::as_slice);
        let parse = |values: Option<&[String]>| match values {
            None => Ok(None),
            Some([value]) => value.parse().map(Some).map_err(Into::into),
            Some(_) => Err(invalid("task metadata must have one value")),
        };
        let id = parse(header(TASK_ID_HEADER))?;
        let claim = parse(header(TASK_CLAIM_HEADER))?;
        match id {
            Some(id) => Ok(Some(Self {
                id,
                claim,
                deadline_ms: None,
            })),
            None if claim.is_none() => Ok(None),
            None => Err(invalid("a recovery claim requires a task")),
        }
    }
}

#[cfg(any(
    all(target_family = "wasm", feature = "cloudflare"),
    not(target_family = "wasm"),
))]
fn observed_deadline_ms(ctx: &foundation_connectrpc::RpcCtx) -> Option<u64> {
    let deadline = ctx.request.deadline?;
    let clock = ctx.request.ctx.clock();
    let now = clock.now();
    let wall = clock.wall_now();
    let wall_deadline = if let Some(remaining) = deadline.checked_duration_since(now) {
        wall.checked_add(remaining)?
    } else {
        wall.checked_sub(now.duration_since(deadline))?
    };
    let duration = wall_deadline
        .duration_since(foundation_compact::SystemTime::UNIX_EPOCH)
        .ok()?;
    u64::try_from(duration.as_millis()).ok()
}

/// The only ordinary sandbox calls that currently carry shared task events.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(crate) enum RemoteAction {
    List,
    Fetch,
    Stop,
    Kill,
    Create,
    Exec,
    ExecResult,
}

impl RemoteAction {
    fn operations(self) -> &'static [TaskOperation] {
        match self {
            Self::List => &[TaskOperation::List],
            Self::Fetch | Self::ExecResult => &[TaskOperation::Fetch],
            Self::Stop => &[TaskOperation::Stop, TaskOperation::Run],
            Self::Kill => &[TaskOperation::Kill, TaskOperation::Run],
            Self::Create => &[TaskOperation::Create, TaskOperation::Run],
            Self::Exec => &[TaskOperation::Exec, TaskOperation::Run],
        }
    }

    fn read_only(self) -> bool {
        matches!(self, Self::List | Self::Fetch | Self::ExecResult)
    }

    fn step(self) -> TaskStep {
        match self {
            Self::List | Self::Fetch => TaskStep::Read,
            Self::ExecResult => TaskStep::ReadInvocation,
            Self::Stop | Self::Kill => TaskStep::Stop,
            Self::Create => TaskStep::Create,
            Self::Exec => TaskStep::Execute,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct RemoteTarget {
    pub(crate) action: RemoteAction,
    pub(crate) workload: Option<crate::shared::ids::SlaveName>,
    pub(crate) resource: Option<crate::shared::ids::SandboxId>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[expect(
    clippy::large_enum_variant,
    reason = "TaskEvidence carries verified provider metadata inline"
)]
pub(crate) enum RemoteOutcome {
    Begin,
    Verified(Option<TaskEvidence>),
    Unconfirmed,
}

impl HistoryRecord {
    pub(crate) fn apply_remote_action(
        &mut self,
        call: &HistoryCall,
        target: &RemoteTarget,
        outcome: RemoteOutcome,
        now: u64,
    ) -> SandboxResult<()> {
        let descriptor = &self.snapshot.descriptor;
        let current_claim = self.claim.as_ref();
        let beginning = matches!(outcome, RemoteOutcome::Begin);
        let confirms_original = !beginning
            && call.claim.is_none()
            && current_claim.is_some_and(|claim| claim.previous == TaskState::Running);
        if call.id != descriptor.id
            || !target.action.operations().contains(&descriptor.operation)
            || descriptor
                .target
                .workload
                .as_ref()
                .is_some_and(|name| Some(name) != target.workload.as_ref())
            || (!confirms_original && current_claim.map(|claim| &claim.id) != call.claim.as_ref())
            || (beginning
                && current_claim.is_some_and(|claim| claim.action == TaskRecovery::Cancel))
        {
            return Err(SandboxError::Unauthorized.into());
        }
        let step = target.action.step();
        let retained = target
            .resource
            .clone()
            .map(|id| TaskEvidence::SandboxTarget { id });
        if beginning {
            return self.begin_remote_action(now, target, retained, call.metadata());
        }
        let active = self.server.iter().rev().find(|event| {
            event.attempt == self.snapshot.attempt && event.state == TaskState::Running
        });
        if active.is_none_or(|event| event.step != step || event.evidence != retained) {
            return Err(invalid("the operation has no matching saved intent"));
        }
        if !matches!(
            self.snapshot.state,
            TaskState::Running | TaskState::Recovering
        ) {
            let recorded = self.server.last().is_some_and(|event| {
                event.step == step
                    && match &outcome {
                        RemoteOutcome::Verified(evidence) => {
                            event.reason.is_none() && &event.evidence == evidence
                        }
                        RemoteOutcome::Unconfirmed => {
                            event.reason == Some(TaskReason::ProviderOutcomeUnknown)
                        }
                        RemoteOutcome::Begin => false,
                    }
            });
            if recorded {
                return Ok(());
            }
            return Err(invalid("the operation step already has another outcome"));
        }
        match outcome {
            RemoteOutcome::Begin => unreachable!("beginning handled before confirmation"),
            RemoteOutcome::Verified(evidence) => {
                let state = if descriptor.operation == TaskOperation::Run && step != TaskStep::Stop
                {
                    TaskState::Waiting
                } else if matches!(
                    evidence,
                    Some(TaskEvidence::ExecExit { code, signal, timed_out })
                        if code != Some(0) || signal.is_some() || timed_out
                ) {
                    TaskState::Failed
                } else {
                    TaskState::Completed
                };
                self.record(now, step, state, evidence, None)
            }
            RemoteOutcome::Unconfirmed => self.record(
                now,
                step,
                TaskState::Blocked,
                retained,
                Some(TaskReason::ProviderOutcomeUnknown),
            ),
        }
    }

    fn begin_remote_action(
        &mut self,
        now: u64,
        target: &RemoteTarget,
        retained: Option<TaskEvidence>,
        metadata: TaskEventMetadata,
    ) -> SandboxResult<()> {
        let step = target.action.step();
        if !target.action.read_only()
            && self
                .server
                .iter()
                .any(|event| event.step == step && event.state == TaskState::Running)
        {
            return Err(invalid("the operation has already started this write"));
        }
        if matches!(
            self.snapshot.state,
            TaskState::Running | TaskState::Completed | TaskState::Canceled
        ) || (!target.action.read_only()
            && self
                .claim
                .as_ref()
                .is_some_and(|claim| claim.previous == TaskState::Running))
        {
            return Err(invalid(
                "the operation already has a running or closed step",
            ));
        }
        if let Some(resource) = &target.resource {
            let prior = self
                .client
                .iter()
                .filter_map(|event| match event.evidence.as_ref() {
                    Some(
                        TaskEvidence::SandboxTarget { id }
                        | TaskEvidence::Previous { id }
                        | TaskEvidence::WorkloadRoot { selected: id },
                    ) if event.step == step => Some(id),
                    _ => None,
                })
                .next_back();
            let created =
                self.server
                    .iter()
                    .rev()
                    .find_map(|event| match event.evidence.as_ref() {
                        Some(TaskEvidence::Selected { id, .. })
                            if event.step == TaskStep::Create =>
                        {
                            Some(id)
                        }
                        _ => None,
                    });
            if target.action != RemoteAction::Create && prior.or(created) != Some(resource) {
                return Err(SandboxError::Unauthorized.into());
            }
        }
        self.record_with_metadata(now, step, TaskState::Running, retained, None, metadata)
    }
}

#[cfg(all(unix, feature = "workload-delivery", feature = "images"))]
#[derive(Clone, Copy)]
pub(super) enum ImageBuildAction<'a> {
    Submit(&'a str),
    Read,
    Cancel,
}

#[cfg(all(unix, feature = "workload-delivery", feature = "images"))]
impl HistoryRecord {
    pub(super) fn begin_image_build(
        &mut self,
        call: &HistoryCall,
        receipt: &str,
        action: ImageBuildAction<'_>,
        now: u64,
    ) -> SandboxResult<Option<String>> {
        let operation = self.snapshot.descriptor.operation;
        let allowed = match action {
            ImageBuildAction::Submit(_) => {
                operation == TaskOperation::Build && self.snapshot.state == TaskState::Queued
            }
            ImageBuildAction::Read => {
                matches!(
                    operation,
                    TaskOperation::Build | TaskOperation::Fetch | TaskOperation::Cleanup
                )
            }
            ImageBuildAction::Cancel => {
                operation == TaskOperation::Cleanup
                    || (operation == TaskOperation::Build
                        && self
                            .claim
                            .as_ref()
                            .is_some_and(|claim| claim.action == TaskRecovery::Cancel))
            }
        };
        if !allowed
            || call.id != self.snapshot.descriptor.id
            || self.snapshot.descriptor.target.workload.is_some()
            || self.claim.as_ref().map(|claim| &claim.id) != call.claim.as_ref()
            || matches!(
                self.snapshot.state,
                TaskState::Completed | TaskState::Canceled
            )
        {
            return Err(SandboxError::Unauthorized.into());
        }
        let saved = self.server.iter().chain(&self.client).find_map(|event| {
            match event.evidence.as_ref() {
                Some(TaskEvidence::ImageBuild { receipt, .. }) => Some(receipt.as_str()),
                _ => None,
            }
        });
        if saved != Some(receipt) {
            return Err(SandboxError::Unauthorized.into());
        }
        let input = match action {
            ImageBuildAction::Submit(fingerprint) => Some(fingerprint.to_owned()),
            _ if operation == TaskOperation::Build => Some(
                self.server
                    .iter()
                    .find_map(|event| match &event.evidence {
                        Some(TaskEvidence::ImageBuild {
                            receipt: saved,
                            input,
                            ..
                        }) if saved == receipt => input.clone(),
                        _ => None,
                    })
                    .ok_or_else(|| invalid("the image build has no verified submission input"))?,
            ),
            _ => None,
        };
        self.record_with_metadata(
            now,
            TaskStep::Build,
            TaskState::Running,
            Some(TaskEvidence::ImageBuild {
                receipt: receipt.to_owned(),
                status: None,
                input: input.clone(),
            }),
            None,
            call.metadata(),
        )?;
        Ok(input)
    }

    pub(super) fn observe_image_build(
        &mut self,
        call: &HistoryCall,
        receipt: &str,
        input: Option<&str>,
        status: Option<crate::shared::task_history::ImageBuildStatus>,
        now: u64,
    ) -> SandboxResult<()> {
        use crate::shared::task_history::ImageBuildStatus;

        let original = call.claim.is_none()
            && self
                .claim
                .as_ref()
                .is_some_and(|claim| claim.previous == TaskState::Running);
        if call.id != self.snapshot.descriptor.id
            || (!original && self.claim.as_ref().map(|claim| &claim.id) != call.claim.as_ref())
            || !self.server.iter().any(|event| {
                event.step == TaskStep::Build && event.state == TaskState::Running
                    && matches!(&event.evidence, Some(TaskEvidence::ImageBuild { receipt: saved, .. }) if saved == receipt)
            })
        {
            return Err(SandboxError::Unauthorized.into());
        }
        let (state, reason) = match status {
            Some(ImageBuildStatus::Running) => (TaskState::Waiting, None),
            Some(ImageBuildStatus::Ready) => (TaskState::Completed, None),
            Some(ImageBuildStatus::Canceled) => (TaskState::Canceled, Some(TaskReason::Canceled)),
            Some(
                ImageBuildStatus::Failed | ImageBuildStatus::TimedOut | ImageBuildStatus::Expired,
            ) => (TaskState::Failed, Some(TaskReason::RequestFailed)),
            None => (TaskState::Blocked, Some(TaskReason::ProviderOutcomeUnknown)),
        };
        self.record(
            now,
            TaskStep::Build,
            state,
            Some(TaskEvidence::ImageBuild {
                receipt: receipt.to_owned(),
                status,
                input: input.map(str::to_owned),
            }),
            reason,
        )
    }
}

/// One immutable authenticated subject within the verified task scope.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct HistoryAuthority {
    /// The independently verified transport and principal.
    pub scope: TaskScope,
    /// Stable internal subject reference used for authorization.
    pub subject: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct RecoveryClaim {
    id: TaskId,
    action: TaskRecovery,
    previous: TaskState,
}

/// A task row with its ordered event streams and active recovery claim.
///
/// A store saves this entire value atomically before it returns an acknowledgment.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistoryRecord {
    version: u8,
    authority: HistoryAuthority,
    snapshot: TaskHistorySnapshot,
    client: Vec<TaskEvent>,
    server: Vec<TaskEvent>,
    claim: Option<RecoveryClaim>,
    last_released_claim: Option<TaskId>,
    #[serde(default)]
    cleanup_claimed: Vec<crate::shared::ids::SandboxId>,
}

impl HistoryRecord {
    /// Create a task for the verified caller.
    ///
    /// # Errors
    /// Rejects foreign authority and a task that names itself as parent.
    pub fn new(descriptor: TaskDescriptor, authority: HistoryAuthority) -> SandboxResult<Self> {
        if descriptor.scope != authority.scope {
            return Err(SandboxError::Unauthorized.into());
        }
        if descriptor.parent.as_ref() == Some(&descriptor.id) {
            return Err(invalid("a task cannot be its own parent"));
        }
        Ok(Self {
            version: TASK_HISTORY_VERSION,
            authority,
            snapshot: TaskHistorySnapshot {
                descriptor,
                revision: 1,
                state: TaskState::Queued,
                attempt: 1,
                last_server_sequence: 0,
            },
            client: Vec::new(),
            server: Vec::new(),
            claim: None,
            last_released_claim: None,
            cleanup_claimed: Vec::new(),
        })
    }

    /// Verify the original authenticated scope and subject before use.
    ///
    /// # Errors
    /// Rejects another caller and an unsupported stored version.
    pub fn authorize(&self, authority: &HistoryAuthority) -> SandboxResult<()> {
        if &self.authority != authority {
            return Err(SandboxError::Unauthorized.into());
        }
        if self.version != TASK_HISTORY_VERSION {
            return Err(invalid("unsupported task record version"));
        }
        Ok(())
    }

    /// Get the last confirmed state after authority validation.
    #[must_use]
    pub fn snapshot(&self) -> &TaskHistorySnapshot {
        &self.snapshot
    }

    /// Receive contiguous client events and replay each ordered stream.
    ///
    /// # Errors
    /// Rejects conflicting evidence, a sequence gap, or a spoofed server event.
    pub fn synchronize(
        &mut self,
        input: &TaskHistorySyncRequest,
        window: usize,
    ) -> SandboxResult<TaskHistorySyncResponse> {
        if input.id != self.snapshot.descriptor.id
            || input
                .initial
                .as_ref()
                .is_some_and(|initial| initial != &self.snapshot.descriptor)
        {
            return Err(invalid(
                "task descriptor conflicts with the saved descriptor",
            ));
        }
        let server_cursor = cursor(input.after_server_sequence, self.server.len())?;
        if input.events.len() > window {
            return Err(invalid("task event batch exceeds the configured window"));
        }

        let mut pending = Vec::new();
        for event in &input.events {
            if event.task != input.id
                || event.writer != TaskWriter::Client
                || event.sequence == 0
                || !event.has_safe_metadata()
                || event
                    .evidence
                    .as_ref()
                    .is_some_and(|evidence| !evidence.is_safe())
            {
                return Err(invalid("invalid client task event"));
            }
            let index = usize::try_from(event.sequence - 1)
                .map_err(|_| invalid("task sequence exceeds the supported range"))?;
            let previous = self.client.iter().chain(pending.iter().copied()).nth(index);
            if let Some(previous) = previous {
                if previous != event {
                    return Err(invalid("conflicting event at the saved sequence"));
                }
                continue;
            }
            if index != self.client.len() + pending.len() {
                return Err(invalid("client task sequence has a gap"));
            }
            let previous = pending.last().copied().or_else(|| self.client.last());
            if event.attempt == 0
                || event.attempt > self.snapshot.attempt
                || previous.is_some_and(|previous| {
                    previous.attempt > event.attempt || previous.state != event.previous
                })
            {
                return Err(invalid(
                    "client task event does not continue the saved state",
                ));
            }
            pending.push(event);
        }
        let client_cursor = cursor(
            input.after_client_sequence,
            self.client.len() + pending.len(),
        )?;
        if !pending.is_empty() {
            self.snapshot.revision += 1;
            self.client.extend(pending.into_iter().cloned());
        }
        Ok(TaskHistorySyncResponse {
            snapshot: self.snapshot.clone(),
            acknowledged_client_sequence: self.client.len() as u64,
            client_events: self.client[client_cursor..]
                .iter()
                .take(window)
                .cloned()
                .collect(),
            events: self.server[server_cursor..]
                .iter()
                .take(window)
                .cloned()
                .collect(),
        })
    }

    /// Validate the exact operation and target before a task starts a write.
    ///
    /// # Errors
    /// Rejects a different target, operation, recovery claim or closed task.
    pub fn authorize_operation(
        &self,
        id: &TaskId,
        claim: Option<&TaskId>,
        operations: &[TaskOperation],
        workload: &crate::shared::ids::SlaveName,
    ) -> SandboxResult<()> {
        self.authorize_target(id, claim, operations, workload, false)?;
        if matches!(
            self.snapshot.state,
            TaskState::Completed | TaskState::Canceled
        ) {
            return Err(invalid("task is closed"));
        }
        if self
            .claim
            .as_ref()
            .is_some_and(|claim| claim.previous == TaskState::Running)
        {
            return Err(invalid("a control plane write is still unconfirmed"));
        }
        Ok(())
    }

    fn authorize_target(
        &self,
        id: &TaskId,
        claim: Option<&TaskId>,
        operations: &[TaskOperation],
        workload: &crate::shared::ids::SlaveName,
        is_confirmation: bool,
    ) -> SandboxResult<()> {
        let current_claim = self.claim.as_ref();
        let confirms_original = is_confirmation
            && claim.is_none()
            && current_claim.is_some_and(|claim| claim.previous == TaskState::Running);
        if &self.snapshot.descriptor.id != id
            || !operations.contains(&self.snapshot.descriptor.operation)
            || self.snapshot.descriptor.target.workload.as_ref() != Some(workload)
            || (!confirms_original && current_claim.map(|current| &current.id) != claim)
            || (!is_confirmation
                && current_claim.is_some_and(|claim| claim.action == TaskRecovery::Cancel))
        {
            return Err(SandboxError::Unauthorized.into());
        }
        Ok(())
    }

    #[cfg(any(
        all(target_family = "wasm", feature = "cloudflare"),
        all(not(target_family = "wasm"), feature = "workload-delivery"),
    ))]
    pub(crate) fn confirm_call(
        &self,
        call: &HistoryCall,
        operations: &[TaskOperation],
        workload: &crate::shared::ids::SlaveName,
    ) -> SandboxResult<()> {
        self.authorize_operation(&call.id, call.claim.as_ref(), operations, workload)
    }

    #[cfg(any(
        all(target_family = "wasm", feature = "cloudflare"),
        all(not(target_family = "wasm"), feature = "workload-delivery"),
    ))]
    pub(crate) fn confirm_selection(
        &mut self,
        call: &HistoryCall,
        receipt: &str,
        timestamp_ms: u64,
        id: crate::shared::ids::SandboxId,
        address: Option<String>,
    ) -> SandboxResult<()> {
        let workload = self
            .snapshot
            .descriptor
            .target
            .workload
            .as_ref()
            .ok_or(SandboxError::Unauthorized)?;
        self.authorize_target(
            &call.id,
            call.claim.as_ref(),
            &[TaskOperation::Deploy, TaskOperation::Replace],
            workload,
            true,
        )?;
        self.confirm_receipt(receipt)?;
        self.record(
            timestamp_ms,
            TaskStep::Select,
            TaskState::Completed,
            Some(TaskEvidence::Selected { id, address }),
            None,
        )
    }

    #[cfg(all(not(target_family = "wasm"), feature = "workload-delivery"))]
    pub(crate) fn authorize_activation(
        &self,
        call: &HistoryCall,
        receipt: &str,
    ) -> SandboxResult<()> {
        let workload = self
            .snapshot
            .descriptor
            .target
            .workload
            .as_ref()
            .ok_or(SandboxError::Unauthorized)?;
        self.confirm_call(
            call,
            &[TaskOperation::Deploy, TaskOperation::Replace],
            workload,
        )?;
        self.confirm_receipt(receipt)
    }

    #[cfg(any(
        all(target_family = "wasm", feature = "cloudflare"),
        all(not(target_family = "wasm"), feature = "workload-delivery"),
    ))]
    pub(crate) fn confirm_receipt(&self, receipt: &str) -> SandboxResult<()> {
        if self.server.iter().any(|event| match &event.evidence {
            Some(
                TaskEvidence::Receipt { receipt: saved }
                | TaskEvidence::Provider { receipt: saved, .. },
            ) => saved.as_str() == receipt,
            Some(TaskEvidence::NativeReceipt { receipt: saved }) => saved == receipt,
            _ => false,
        }) {
            return Ok(());
        }
        Err(SandboxError::Unauthorized.into())
    }

    #[cfg(any(
        all(target_family = "wasm", feature = "cloudflare"),
        all(not(target_family = "wasm"), feature = "workload-delivery"),
    ))]
    pub(crate) fn reserve_receipt(
        &mut self,
        timestamp_ms: u64,
        evidence: TaskEvidence,
        metadata: TaskEventMetadata,
    ) -> SandboxResult<()> {
        if self
            .server
            .iter()
            .any(|event| event.step == TaskStep::RecordIntent)
        {
            return Err(invalid("task already has a workload receipt"));
        }
        self.record_with_metadata(
            timestamp_ms,
            TaskStep::RecordIntent,
            TaskState::Running,
            Some(evidence),
            None,
            metadata,
        )
    }

    /// Check that a cancellation only requests its original inactive receipt.
    ///
    /// # Errors
    /// Rejects the wrong task, claim, operation, target, or receipt.
    pub fn authorize_cancel_cleanup(
        &self,
        id: &TaskId,
        claim: Option<&TaskId>,
        workload: &crate::shared::ids::SlaveName,
        receipt: Option<&crate::shared::ids::SandboxId>,
    ) -> SandboxResult<bool> {
        self.authorize_target(
            id,
            claim,
            &[TaskOperation::Deploy, TaskOperation::Replace],
            workload,
            true,
        )?;
        if self
            .claim
            .as_ref()
            .is_none_or(|claim| claim.action != TaskRecovery::Cancel)
        {
            return Ok(false);
        }
        if self
            .claim
            .as_ref()
            .is_some_and(|claim| claim.previous == TaskState::Running)
            || self.snapshot.state == TaskState::Completed
        {
            return Err(invalid(
                "cancellation cannot remove a candidate with an unconfirmed selection",
            ));
        }
        let receipt =
            receipt.ok_or_else(|| invalid("cancellation requires the exact inactive receipt"))?;
        if !self.server.iter().any(|event| match &event.evidence {
            Some(
                TaskEvidence::Receipt { receipt: saved }
                | TaskEvidence::Provider { receipt: saved, .. },
            ) => saved == receipt,
            _ => false,
        }) {
            return Err(SandboxError::Unauthorized.into());
        }
        Ok(true)
    }

    #[cfg(all(target_family = "wasm", feature = "cloudflare"))]
    pub(crate) fn authorize_cleanup(
        &self,
        call: &HistoryCall,
        name: &crate::shared::ids::SlaveName,
        receipt: Option<&crate::shared::ids::SandboxId>,
        acknowledging: bool,
    ) -> SandboxResult<bool> {
        let operation = self.snapshot.descriptor.operation;
        if matches!(operation, TaskOperation::Deploy | TaskOperation::Replace) {
            let canceled =
                self.authorize_cancel_cleanup(&call.id, call.claim.as_ref(), name, receipt)?;
            if let Some(receipt) = receipt.filter(|_| !canceled && !acknowledging) {
                self.confirm_receipt(receipt.as_str())?;
            }
            return Ok(canceled);
        }
        self.authorize_target(
            &call.id,
            call.claim.as_ref(),
            &[
                TaskOperation::Cleanup,
                TaskOperation::Stop,
                TaskOperation::Kill,
            ],
            name,
            true,
        )?;
        if self
            .claim
            .as_ref()
            .is_some_and(|claim| claim.action == TaskRecovery::Cancel)
            || (operation != TaskOperation::Cleanup
                && ((!acknowledging && receipt.is_some())
                    || self.snapshot.state != TaskState::Completed))
        {
            return Err(SandboxError::Unauthorized.into());
        }
        Ok(false)
    }

    #[cfg(all(target_family = "wasm", feature = "cloudflare"))]
    pub(crate) fn record_cleanup_batch(
        &mut self,
        now: u64,
        candidates: &[crate::shared::worker_workload::WorkerCleanupCandidate],
    ) -> SandboxResult<()> {
        let standalone = self.snapshot.descriptor.operation == TaskOperation::Cleanup;
        if candidates.is_empty() && standalone && self.cleanup_claimed.is_empty() {
            return self.record(now, TaskStep::Cleanup, TaskState::Completed, None, None);
        }
        for candidate in candidates {
            if self.cleanup_claimed.contains(&candidate.receipt) {
                continue;
            }
            self.cleanup_claimed.push(candidate.receipt.clone());
            let state = if standalone {
                TaskState::Waiting
            } else {
                self.snapshot.state
            };
            self.append_event(
                now,
                TaskStep::Cleanup,
                state,
                Some(TaskEvidence::Provider {
                    receipt: candidate.receipt.clone(),
                    destination: candidate.destination.clone(),
                    publication: None,
                }),
                None,
                TaskEventMetadata::default(),
            );
        }
        Ok(())
    }

    #[cfg(all(target_family = "wasm", feature = "cloudflare"))]
    pub(crate) fn has_cleanup_receipt(&self, id: &crate::shared::ids::SandboxId) -> bool {
        self.cleanup_claimed.iter().any(|receipt| receipt == id) || self.server.iter().any(|event| {
            event.step == TaskStep::Cleanup
                && matches!(&event.evidence, Some(TaskEvidence::Removed { id: candidate }) if candidate == id)
        })
    }

    #[cfg(all(target_family = "wasm", feature = "cloudflare"))]
    pub(crate) fn record_cleaned_resource(&mut self, now: u64, id: crate::shared::ids::SandboxId) {
        let Some(index) = self
            .cleanup_claimed
            .iter()
            .position(|receipt| receipt == &id)
        else {
            return;
        };
        self.cleanup_claimed.remove(index);
        let state = if self.snapshot.descriptor.operation == TaskOperation::Cleanup
            && self.cleanup_claimed.is_empty()
        {
            TaskState::Completed
        } else {
            self.snapshot.state
        };
        self.append_event(
            now,
            TaskStep::Cleanup,
            state,
            Some(TaskEvidence::Removed { id }),
            None,
            TaskEventMetadata::default(),
        );
    }

    #[cfg(all(target_family = "wasm", feature = "cloudflare"))]
    pub(crate) fn confirm_cancel_intent(
        &self,
        receipt: &crate::shared::ids::SandboxId,
    ) -> SandboxResult<()> {
        if self.server.iter().any(|event| {
            event.step == TaskStep::Cleanup
                && event.reason == Some(TaskReason::CancelRequested)
                && event.evidence.as_ref()
                    == Some(&TaskEvidence::Receipt {
                        receipt: receipt.clone(),
                    })
        }) {
            return Ok(());
        }
        Err(invalid(
            "missing cancellation intent for the inactive receipt",
        ))
    }

    /// Append a step observed by the control plane.
    ///
    /// # Errors
    /// Rejects invalid evidence or an attempt to reopen a terminal task.
    pub fn record(
        &mut self,
        timestamp_ms: u64,
        step: TaskStep,
        state: TaskState,
        evidence: Option<TaskEvidence>,
        reason: Option<TaskReason>,
    ) -> SandboxResult<()> {
        self.record_with_metadata(
            timestamp_ms,
            step,
            state,
            evidence,
            reason,
            TaskEventMetadata::default(),
        )
    }

    pub(crate) fn record_with_metadata(
        &mut self,
        timestamp_ms: u64,
        step: TaskStep,
        state: TaskState,
        evidence: Option<TaskEvidence>,
        reason: Option<TaskReason>,
        metadata: TaskEventMetadata,
    ) -> SandboxResult<()> {
        if evidence
            .as_ref()
            .is_some_and(|evidence| !evidence.is_safe())
        {
            return Err(invalid("invalid control plane task evidence"));
        }
        if self.server.last().is_some_and(|last| {
            last.attempt == self.snapshot.attempt
                && last.step == step
                && last.state == state
                && last.evidence == evidence
                && last.reason == reason
        }) {
            return Ok(());
        }
        if matches!(
            self.snapshot.state,
            TaskState::Completed | TaskState::Canceled
        ) {
            return Err(invalid("task is closed"));
        }
        self.append_event(timestamp_ms, step, state, evidence, reason, metadata);
        Ok(())
    }

    fn append_event(
        &mut self,
        timestamp_ms: u64,
        step: TaskStep,
        state: TaskState,
        evidence: Option<TaskEvidence>,
        reason: Option<TaskReason>,
        mut metadata: TaskEventMetadata,
    ) {
        metadata.tool_version = TaskToolVersion::running();
        self.snapshot.revision += 1;
        self.snapshot.last_server_sequence += 1;
        self.server.push(TaskEvent {
            task: self.snapshot.descriptor.id.clone(),
            writer: TaskWriter::ControlPlane,
            sequence: self.snapshot.last_server_sequence,
            attempt: self.snapshot.attempt,
            timestamp_ms,
            step,
            previous: self.snapshot.state,
            state,
            evidence,
            reason,
            metadata,
        });
        self.snapshot.state = state;
    }

    /// Claim reconciliation at the expected revision.
    ///
    /// # Errors
    /// Rejects a stale revision, closed task or another active claim.
    pub fn recover(
        &mut self,
        input: &TaskHistoryRecoverRequest,
        timestamp_ms: u64,
    ) -> SandboxResult<&TaskHistorySnapshot> {
        if input.id != self.snapshot.descriptor.id {
            return Err(invalid("recovery task identifier differs"));
        }
        if let Some(claim) = &self.claim {
            if claim.id == input.claim && claim.action == input.action {
                return Ok(&self.snapshot);
            }
            return Err(invalid("another caller holds the recovery claim"));
        }
        if input.expected_revision != self.snapshot.revision {
            return Err(invalid("task revision changed"));
        }
        let previous = self.snapshot.state;
        if matches!(previous, TaskState::Completed | TaskState::Canceled) {
            return Err(invalid("task is closed"));
        }
        if input.action == TaskRecovery::Retry {
            if previous == TaskState::Running {
                return Err(invalid("resume reconciliation for the unconfirmed write"));
            }
            self.snapshot.attempt = self
                .snapshot
                .attempt
                .checked_add(1)
                .ok_or_else(|| invalid("task attempt limit reached"))?;
        }
        // A claim begins reconciliation. It does not attest that a provider write failed.
        self.record_with_metadata(
            timestamp_ms,
            TaskStep::Reconcile,
            TaskState::Recovering,
            None,
            (input.action == TaskRecovery::Cancel).then_some(TaskReason::CancelRequested),
            TaskEventMetadata {
                retry_started: input.action == TaskRecovery::Retry,
                ..TaskEventMetadata::default()
            },
        )?;
        self.claim = Some(RecoveryClaim {
            id: input.claim.clone(),
            action: input.action,
            previous,
        });
        Ok(&self.snapshot)
    }

    /// Release a claim after the caller reconciles its work.
    ///
    /// # Errors
    /// Rejects stale or foreign claims.
    pub fn release(
        &mut self,
        input: &TaskHistoryReleaseRequest,
        timestamp_ms: u64,
    ) -> SandboxResult<&TaskHistorySnapshot> {
        if input.id != self.snapshot.descriptor.id {
            return Err(invalid("recovery task identifier differs"));
        }
        if self.last_released_claim.as_ref() == Some(&input.claim) {
            return Ok(&self.snapshot);
        }
        if input.expected_revision != self.snapshot.revision {
            return Err(invalid("task revision changed"));
        }
        let claim = self
            .claim
            .as_ref()
            .filter(|claim| claim.id == input.claim)
            .ok_or_else(|| invalid("recovery claim does not match"))?;
        if self.snapshot.state == TaskState::Running {
            return Err(invalid("a control plane write is still unconfirmed"));
        }
        if self.snapshot.state == TaskState::Recovering {
            self.record(
                timestamp_ms,
                TaskStep::Reconcile,
                claim.previous,
                None,
                None,
            )?;
        } else {
            self.snapshot.revision += 1;
        }
        self.claim = None;
        self.last_released_claim = Some(input.claim.clone());
        Ok(&self.snapshot)
    }
}

pub(crate) fn timestamp_ms(ctx: &foundation_context::Ctx) -> u64 {
    ctx.clock()
        .wall_now()
        .duration_since(foundation_compact::SystemTime::UNIX_EPOCH)
        .ok()
        .and_then(|duration| u64::try_from(duration.as_millis()).ok())
        .unwrap_or_default()
}

fn cursor(sequence: u64, len: usize) -> SandboxResult<usize> {
    usize::try_from(sequence)
        .ok()
        .filter(|sequence| *sequence <= len)
        .ok_or_else(|| invalid("cursor is ahead of the saved task history"))
}

fn invalid(reason: &str) -> foundation_errstacks::ErrorTrace<SandboxError> {
    SandboxError::InvalidSpec {
        field: "task_history".into(),
        reason: reason.into(),
    }
    .into()
}
