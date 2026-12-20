//! Describe and validate operation history on the client and control plane.

use serde::{Deserialize, Serialize};

use crate::host_client::{HostIdentity, HostName};
use crate::shared::ids::{SandboxId, SlaveName};
use crate::shared::personal_host::PersonalHostKey;
use crate::shared::sandboxfile::WorkerBase;
use crate::shared::worker_workload::{
    WorkerPublication, WorkerPublicationDestination, WorkerWorkload, WorkerWorkloadModule,
};

pub use crate::shared::ids::TaskId;

/// The record format supported by both task stores.
pub const TASK_HISTORY_VERSION: u8 = 1;
/// The remote procedure call metadata that binds a request to its task.
pub const TASK_ID_HEADER: &str = "x-ewe-sandbox-task-id";
/// The metadata that binds a mutation to a granted recovery claim.
pub const TASK_CLAIM_HEADER: &str = "x-ewe-sandbox-task-claim";

/// The granted recovery claim carried in the operation context.
#[derive(Clone, Debug)]
pub struct TaskClaim(pub TaskId);

/// One verified principal within a task's full control-plane identity.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskCaller {
    /// The native client shares the local settings store.
    Local,
    /// The caller presents the credential of a token-mode personal plane.
    TokenOwner,
    /// The plane authenticates this Cloudflare Access principal.
    Access { email: String },
    /// The remote native host authenticates a client certificate.
    Certificate,
    /// The remote native host authenticates a registered bearer principal.
    Bearer,
}

/// The authority that both sides verify before they disclose or change a task.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskScope {
    /// The stable fingerprint from the authenticated transport.
    pub plane: HostIdentity,
    /// The full account, owner and plane key of a personal host.
    pub personal: Option<PersonalHostKey>,
    /// The authenticated caller, independent of the plane owner.
    pub caller: TaskCaller,
}

/// The selected operation target.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskTarget {
    /// The client alias used for display and connection.
    pub host: HostName,
    /// The workload selected by the command.
    pub workload: Option<SlaveName>,
}

/// An operation that can create its own task.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskOperation {
    Register,
    Provision,
    Build,
    Upload,
    Deploy,
    Replace,
    Fetch,
    List,
    Create,
    Stop,
    Kill,
    Remove,
    Cleanup,
    Run,
    Exec,
    Install,
}

/// The immutable descriptor for a new task.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskDescriptor {
    /// The task identifier shared between both stores.
    pub id: TaskId,
    /// The task that owns this independent step, when applicable.
    pub parent: Option<TaskId>,
    /// The requested operation.
    pub operation: TaskOperation,
    /// The verified authority.
    pub scope: TaskScope,
    /// The target that the operation can change.
    pub target: TaskTarget,
    /// The creation time in Unix milliseconds.
    pub created_ms: u64,
}

/// The component responsible for one ordered event sequence.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskWriter {
    Client,
    ControlPlane,
}

/// A task state for one writer.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskState {
    Queued,
    Running,
    Waiting,
    Blocked,
    Recovering,
    Failed,
    Canceled,
    Completed,
}

/// A named operation step.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStep {
    Resolve,
    RecordIntent,
    Build,
    Stage,
    Publish,
    Select,
    Cleanup,
    Read,
    ReadInvocation,
    Execute,
    Create,
    Stop,
    Reconcile,
    Complete,
}

/// A safe explanation with no command arguments or provider response text.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskReason {
    CancelRequested,
    Canceled,
    CleanupPending,
    Conflict,
    InvalidEvidence,
    MissingArtifact,
    ProviderOutcomeUnknown,
    RemoteUnavailable,
    RequestFailed,
    UnsupportedRecovery,
}

/// A reference or checked value that can be retained in history.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum TaskEvidence {
    ImageBuild {
        receipt: String,
        status: Option<ImageBuildStatus>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        input: Option<String>,
    },
    Listed {
        count: u64,
    },
    ExecExit {
        code: Option<i32>,
        signal: Option<i32>,
        timed_out: bool,
    },
    Stopped {
        id: SandboxId,
        code: Option<i32>,
        killed: bool,
    },
    SandboxTarget {
        id: SandboxId,
    },
    HttpStatus {
        code: u16,
    },
    SandboxList,
    WorkloadRoot {
        selected: SandboxId,
    },
    ProjectRevision {
        project: String,
        deployment: String,
        account: String,
        revision: u64,
    },
    Receipt {
        receipt: SandboxId,
    },
    NativeReceipt {
        receipt: String,
    },
    Selected {
        id: SandboxId,
        address: Option<String>,
    },
    Provider {
        receipt: SandboxId,
        destination: WorkerPublicationDestination,
        publication: Option<WorkerPublication>,
    },
    Artifact {
        source_sha256: String,
        modules: Vec<WorkerWorkloadModule>,
    },
    Build {
        manifest: WorkerWorkload,
    },
    Previous {
        id: SandboxId,
    },
    Archive {
        length: u64,
        sha256: String,
    },
    Removed {
        id: SandboxId,
    },
}

/// The safe status of a retained image build.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageBuildStatus {
    Running,
    Ready,
    Failed,
    Canceled,
    TimedOut,
    Expired,
}

/// The version of the sandbox build that writes an event.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskToolVersion {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl TaskToolVersion {
    #[cfg(feature = "control")]
    pub(crate) fn running() -> Option<Self> {
        Some(Self {
            major: env!("CARGO_PKG_VERSION_MAJOR").parse().ok()?,
            minor: env!("CARGO_PKG_VERSION_MINOR").parse().ok()?,
            patch: env!("CARGO_PKG_VERSION_PATCH").parse().ok()?,
        })
    }
}

/// Optional metadata from the writer that observes the step.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskEventMetadata {
    /// The observed request deadline in Unix milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deadline_ms: Option<u64>,
    /// True for the event that starts an accepted retry.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub retry_started: bool,
    /// The running version of this event writer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_version: Option<TaskToolVersion>,
}

impl TaskEventMetadata {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// Times derived from one writer's durable event sequence, in Unix milliseconds.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
pub struct TaskTiming {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_deadline_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_retry_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_ms: Option<u64>,
}

impl TaskTiming {
    /// Read the available times from the saved order of events.
    #[must_use]
    pub fn from_events(created_ms: Option<u64>, events: &[TaskEvent]) -> Self {
        let last = events.last();
        Self {
            created_ms,
            started_ms: events
                .iter()
                .find(|event| {
                    (event.step != TaskStep::RecordIntent || event.evidence.is_some())
                        && matches!(event.state, TaskState::Running | TaskState::Recovering)
                })
                .map(|event| event.timestamp_ms),
            updated_ms: last.map(|event| event.timestamp_ms),
            last_deadline_ms: events
                .iter()
                .rev()
                .find_map(|event| event.metadata.deadline_ms),
            last_retry_ms: events
                .iter()
                .rev()
                .find(|event| event.metadata.retry_started)
                .map(|event| event.timestamp_ms),
            completed_ms: last
                .filter(|event| {
                    matches!(
                        event.state,
                        TaskState::Completed | TaskState::Canceled | TaskState::Failed
                    )
                })
                .map(|event| event.timestamp_ms),
        }
    }
}

/// One ordered event from a writer.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskEvent {
    pub task: TaskId,
    pub writer: TaskWriter,
    pub sequence: u64,
    pub attempt: u32,
    pub timestamp_ms: u64,
    pub step: TaskStep,
    pub previous: TaskState,
    pub state: TaskState,
    pub evidence: Option<TaskEvidence>,
    pub reason: Option<TaskReason>,
    #[serde(default, skip_serializing_if = "TaskEventMetadata::is_empty")]
    pub metadata: TaskEventMetadata,
}

#[cfg(feature = "control")]
impl TaskEvent {
    pub(crate) fn has_safe_metadata(&self) -> bool {
        !self.metadata.retry_started || (self.attempt > 1 && self.step == TaskStep::Reconcile)
    }
}

/// Confirmed state from the control plane.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskHistorySnapshot {
    pub descriptor: TaskDescriptor,
    pub revision: u64,
    pub state: TaskState,
    pub attempt: u32,
    pub last_server_sequence: u64,
}

/// Send unconfirmed client events and request remote events after a saved position.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskHistorySyncRequest {
    pub id: TaskId,
    pub initial: Option<TaskDescriptor>,
    pub events: Vec<TaskEvent>,
    pub after_server_sequence: u64,
    pub after_client_sequence: u64,
}

/// Acknowledgments and ordered events from the control plane.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskHistorySyncResponse {
    pub snapshot: TaskHistorySnapshot,
    pub acknowledged_client_sequence: u64,
    pub events: Vec<TaskEvent>,
    pub client_events: Vec<TaskEvent>,
}

/// The operator action requested for an existing task.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskRecovery {
    Resume,
    Retry,
    Cancel,
}

/// Claim recovery at the expected revision.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskHistoryRecoverRequest {
    pub id: TaskId,
    pub expected_revision: u64,
    pub action: TaskRecovery,
    pub claim: TaskId,
}

/// Release a matching remote recovery claim.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskHistoryReleaseRequest {
    pub id: TaskId,
    pub expected_revision: u64,
    pub claim: TaskId,
}

/// Request the next page of tasks in the authenticated scope.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskHistoryQuery {
    pub after: Option<TaskId>,
    pub workload: Option<SlaveName>,
    pub limit: u16,
}

/// A page of task snapshots and the cursor of the next page.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskHistoryPage {
    pub tasks: Vec<TaskHistorySnapshot>,
    pub next: Option<TaskId>,
}

impl TaskEvidence {
    /// Check that a record contains only bounded, structured public evidence.
    #[must_use]
    pub fn is_safe(&self) -> bool {
        match self {
            Self::Listed { .. }
            | Self::ExecExit { .. }
            | Self::Stopped { .. }
            | Self::SandboxTarget { .. }
            | Self::SandboxList
            | Self::WorkloadRoot { .. }
            | Self::Receipt { .. }
            | Self::Removed { .. }
            | Self::Previous { .. } => true,
            Self::ImageBuild { receipt, input, .. } => {
                crate::shared::rpc::image_build::ImageBuildOperation::valid_receipt(receipt)
                    && input.as_deref().is_none_or(digest)
            }
            Self::HttpStatus { code } => (100..=599).contains(code),
            Self::ProjectRevision {
                project,
                deployment,
                account,
                revision,
            } => {
                dns_label(project)
                    && dns_label(deployment)
                    && account.len() == 32
                    && account.bytes().all(|byte| byte.is_ascii_hexdigit())
                    && *revision > 0
            }
            Self::NativeReceipt { receipt } => receipt.len() == 32 && lower_hex(receipt),
            Self::Archive { sha256, .. } => digest(sha256),
            Self::Selected { address, .. } => address.as_deref().is_none_or(public_origin),
            Self::Provider {
                destination,
                publication,
                ..
            } => {
                destination.account.len() == 32
                    && destination
                        .account
                        .bytes()
                        .all(|byte| byte.is_ascii_hexdigit())
                    && dns_label(&destination.script)
                    && public_origin(&destination.address)
                    && publication.as_ref().is_none_or(|result| {
                        result.address == destination.address
                            && bounded_identifier(&result.deployment)
                    })
            }
            Self::Artifact {
                source_sha256,
                modules,
            } => digest(source_sha256) && modules.iter().all(safe_module),
            Self::Build { manifest } => {
                let version = match &manifest.tool {
                    WorkerBase::Ewe(version) | WorkerBase::Wrangler(version) => version,
                };
                bounded_identifier(version)
                    && manifest.validate(u64::MAX, u64::MAX, usize::MAX).is_ok()
                    && manifest.modules.iter().all(safe_module)
            }
        }
    }
}

fn safe_module(module: &WorkerWorkloadModule) -> bool {
    module
        .name
        .strip_prefix("./")
        .unwrap_or(&module.name)
        .split('/')
        .all(|part| {
            !matches!(part, "" | "." | "..")
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b".-_@+".contains(&byte))
        })
        && matches!(
            module.content_type.as_str(),
            "application/javascript+module"
                | "application/wasm"
                | "text/plain"
                | "application/octet-stream"
                | "application/json"
        )
        && digest(&module.artifact.sha256)
}

fn public_origin(address: &str) -> bool {
    address
        .strip_prefix("https://")
        .is_some_and(|host| host.ends_with(".workers.dev") && host.split('.').all(dns_label))
}

fn dns_label(value: &str) -> bool {
    (1..=63).contains(&value.len())
        && !value.starts_with('-')
        && !value.ends_with('-')
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn bounded_identifier(value: &str) -> bool {
    (1..=128).contains(&value.len())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b".-_".contains(&byte))
}

fn digest(value: &str) -> bool {
    value.len() == 64 && lower_hex(value)
}

fn lower_hex(value: &str) -> bool {
    value
        .bytes()
        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
