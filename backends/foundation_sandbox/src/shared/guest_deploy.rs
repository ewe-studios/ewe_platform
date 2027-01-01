//! Check the host requirements of a custom guest before artifact transfer.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Component, Path};
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::ids::DriverId;
use crate::shared::rpc::messages::ProbeResponse;
use crate::shared::spec::{FirecrackerLaunch, GuestArch};

/// The target of an ext4 guest disk and its Linux kernel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuestBundleTarget {
    /// The driver that must load the disk and kernel.
    pub driver: DriverId,
    /// The architecture of both files.
    pub arch: GuestArch,
}

impl GuestBundleTarget {
    /// Confirm support for an ext4 disk and a custom kernel before sending them.
    /// # Errors
    /// Returns an error when the host does not report the required capabilities.
    pub fn confirm(self, probe: &ProbeResponse) -> SandboxResult<()> {
        if probe.guest_arch != Some(self.arch) {
            return Err(SandboxError::UnsupportedCapability {
                capability: format!("guest architecture {}", self.arch.as_str()),
            }
            .into());
        }

        if self.driver != DriverId::Firecracker {
            return Err(SandboxError::UnsupportedCapability {
                capability: format!("load a custom kernel with {}", self.driver),
            }
            .into());
        }
        if !probe.reports.iter().any(|report| {
            report.driver == self.driver && report.usable && report.capabilities.rootfs_ext4
        }) {
            return Err(SandboxError::UnsupportedCapability {
                capability: format!("boot an ext4 guest with {}", self.driver),
            }
            .into());
        }
        Ok(())
    }
}

/// The workload and sandbox selected by the caller.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkloadRequirements {
    /// The sandbox name on the verified host.
    pub name: crate::shared::ids::SlaveName,
    /// The required execution format.
    pub kind: WorkloadKind,
    /// The Firecracker launch request, subject to the host policy.
    #[serde(default, skip_serializing_if = "FirecrackerLaunch::is_default")]
    pub firecracker_launch: FirecrackerLaunch,
    /// The client’s saved instance, when it already has a route.
    #[serde(default)]
    pub expected_id: Option<crate::shared::ids::SandboxId>,
    /// The runtime base and entry program required on a registered cloud host.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runtime: Option<ProgramRuntimeRequirements>,
    /// The exact installed preset and its declared startup references.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<WorkloadPreset>,
}

/// A versioned release entry bound to a preset deployment.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkloadPreset {
    /// Exact platform artifacts from the verified release catalog.
    pub entry: foundation_sandbox_release::preset::PresetEntry,
    /// Startup requirements derived from the exact authored manifest.
    pub startup: crate::shared::preset_startup::PresetStartup,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
/// Compatibility claims derived from the program's Sandboxfile.
pub struct ProgramRuntimeRequirements {
    /// The same runtime base reference that the program's recipe declares.
    pub base: crate::shared::sandboxfile::BaseRef,
    /// The executable named by CMD.
    pub entry: String,
}

impl ProgramRuntimeRequirements {
    /// Derive the runtime requirement for a program that runs in a prepared container.
    /// # Errors
    /// Rejects unsupported construction steps, unsafe bases, or a missing entry executable.
    pub fn from_recipe(recipe: &[u8]) -> SandboxResult<Self> {
        use crate::shared::sandboxfile::{BaseRef, Sandboxfile, StepKind};

        let invalid = |reason: &str| SandboxError::InvalidSpec {
            field: "Sandboxfile".into(),
            reason: reason.into(),
        };
        let text =
            std::str::from_utf8(recipe).map_err(|_| invalid("the program recipe is not UTF-8"))?;
        let recipe = Sandboxfile::parse(text)?;
        let mut base = None;
        let mut entry = None;
        for step in recipe.steps {
            match step.kind {
                StepKind::From(
                    value @ (BaseRef::Alpine(_)
                    | BaseRef::Image(_)
                    | BaseRef::Docker(_)
                    | BaseRef::Oci(_)),
                ) => {
                    base = Some(value);
                }
                StepKind::Cmd(command) => entry = command.into_iter().next(),
                StepKind::Expose(_) => {}
                _ => {
                    return Err(invalid(
                        "the Cloudflare program recipe uses an unsupported instruction",
                    )
                    .into());
                }
            }
        }
        Ok(Self {
            base: base.ok_or_else(|| invalid("the program must declare a compatible base"))?,
            entry: entry.ok_or_else(|| invalid("the program must declare an entry command"))?,
        })
    }
}

/// The restart policy for a native Linux `systemd` service unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SystemdRestartPolicy {
    /// Do not restart the service automatically.
    No,
    /// Restart the service only after a clean exit.
    OnSuccess,
    /// Restart the service only after a failure.
    OnFailure,
    /// Always restart the service.
    Always,
}

impl SystemdRestartPolicy {
    /// Return the value expected in a `systemd` unit `Restart=` directive.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::No => "no",
            Self::OnSuccess => "on-success",
            Self::OnFailure => "on-failure",
            Self::Always => "always",
        }
    }
}

impl fmt::Display for SystemdRestartPolicy {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for SystemdRestartPolicy {
    type Err = SandboxError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "no" => Ok(Self::No),
            "on-success" => Ok(Self::OnSuccess),
            "on-failure" => Ok(Self::OnFailure),
            "always" => Ok(Self::Always),
            _ => Err(SandboxError::InvalidSpec {
                field: "restart".to_string(),
                reason: "expected no, on-success, on-failure, or always".to_string(),
            }),
        }
    }
}

/// Service definition for a native Linux `systemd` workload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemdServiceSpec {
    /// The service name used to render `ewe-<name>.service`.
    pub name: String,
    /// The release version directory name under the install root.
    pub version: String,
    /// Executable path relative to the unpacked `current` directory, or an absolute path.
    pub exec_path: String,
    /// Arguments passed to the service executable.
    #[serde(default)]
    pub args: Vec<String>,
    /// Non-secret environment values written to the unit file.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// The Linux user that runs the service. Defaults to `ewe`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    /// The `systemd` `Restart=` policy. Defaults to `on-failure`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restart: Option<SystemdRestartPolicy>,
    /// Optional working directory for `WorkingDirectory=`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub working_dir: Option<String>,
    /// Extra Linux groups for `SupplementaryGroups=`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supplementary_groups: Vec<String>,
    /// Optional `systemd` `KillMode=` value, such as `process` or `control-group`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kill_mode: Option<String>,
    /// Create a home directory when creating the service user.
    #[serde(default)]
    pub create_home: bool,
    /// Optional path to a private `0600` file referenced by `EnvironmentFile=`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub environment_file: Option<String>,
}

impl SystemdServiceSpec {
    /// Validate all fields before preflight, archive unpack, or unit rendering.
    ///
    /// # Errors
    /// Rejects invalid service names, unsafe paths, or newline-bearing directives.
    pub fn validate(&self) -> SandboxResult<()> {
        let invalid = |field: &str, reason: &str| SandboxError::InvalidSpec {
            field: field.to_string(),
            reason: reason.to_string(),
        };
        if self.name.is_empty()
            || self.name.len() > 63
            || self.name.starts_with('-')
            || self.name.ends_with('-')
            || !self
                .name
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        {
            return Err(invalid(
                "name",
                "use 1 to 63 lowercase ASCII letters, digits, or hyphens without leading or trailing hyphens",
            )
            .into());
        }
        if self.version.is_empty()
            || self.version == "current"
            || self.version == "."
            || self.version == ".."
            || self.version.contains(['/', '\\', '\0', '\n', '\r'])
        {
            return Err(invalid(
                "version",
                "use a single non-empty version directory name other than 'current'",
            )
            .into());
        }
        if self.exec_path.is_empty() || self.exec_path.contains(['\0', '\n', '\r']) {
            return Err(invalid("exec_path", "provide a valid executable path").into());
        }
        if Path::new(&self.exec_path)
            .components()
            .any(|component| matches!(component, Component::ParentDir))
        {
            return Err(invalid("exec_path", "executable path must not contain '..'").into());
        }
        if let Some(user) = &self.user {
            if user.is_empty() || user.chars().any(char::is_whitespace) {
                return Err(invalid("user", "user must be non-empty without whitespace").into());
            }
        }
        if let Some(working_dir) = &self.working_dir {
            if !working_dir.starts_with('/') || working_dir.contains(['\0', '\n', '\r']) {
                return Err(invalid(
                    "working_dir",
                    "working directory must be an absolute path without newlines",
                )
                .into());
            }
        }
        for group in &self.supplementary_groups {
            if group.is_empty() || group.chars().any(char::is_whitespace) {
                return Err(invalid(
                    "supplementary_groups",
                    "each supplementary group must be non-empty without whitespace",
                )
                .into());
            }
        }
        if let Some(kill_mode) = &self.kill_mode {
            if !matches!(
                kill_mode.as_str(),
                "control-group" | "mixed" | "process" | "none"
            ) {
                return Err(invalid(
                    "kill_mode",
                    "kill mode must be control-group, mixed, process, or none",
                )
                .into());
            }
        }
        if let Some(env_file) = &self.environment_file {
            if !env_file.starts_with('/') || env_file.contains(['\0', '\n', '\r']) {
                return Err(invalid(
                    "environment_file",
                    "environment file must be an absolute path without newlines",
                )
                .into());
            }
        }
        Ok(())
    }
}

/// The execution format the host must accept before upload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[allow(
    clippy::large_enum_variant,
    reason = "systemd service specifications travel once per workload header"
)]
pub enum WorkloadKind {
    /// A program archive for the guest architecture.
    Program {
        /// The architecture of the program.
        arch: GuestArch,
    },
    /// A disk and custom kernel for the selected driver.
    Guest {
        /// The target architecture and driver.
        target: GuestBundleTarget,
    },
    /// Prepared modules for a project which can publish a Worker.
    Worker {
        /// The pinned build tool selected by the recipe.
        tool: crate::shared::sandboxfile::WorkerBase,
    },
    /// A native Linux `systemd` service archive and unit specification.
    Systemd(SystemdServiceSpec),
}

/// Project binding with the verified container base and its entry executables.
pub const PROGRAM_RUNTIME_BINDING: &str = "SANDBOX_PROGRAM_RUNTIME";

/// The pinned base and executable list of this project's preprovisioned container.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CloudflareProgramRuntime {
    /// The image identity declared by the project's deployment.
    pub base: crate::shared::sandboxfile::BaseRef,
    /// The executable names verified when preparing the project image.
    pub entries: Vec<String>,
}

impl CloudflareProgramRuntime {
    /// Validate the caller's program requirements before receiving artifact bytes.
    /// # Errors
    /// Fails if this project cannot supply the requested base or executable.
    pub fn confirm(
        &self,
        required: Option<&crate::shared::guest_deploy::ProgramRuntimeRequirements>,
    ) -> SandboxResult<()> {
        let Some(required) = required else {
            return Err(SandboxError::InvalidSpec {
                field: "runtime".into(),
                reason: "the Cloudflare program must declare its runtime requirements".into(),
            }
            .into());
        };
        if required.base != self.base || !self.entries.contains(&required.entry) {
            return Err(SandboxError::UnsupportedCapability {
                capability:
                    "the project image does not supply the declared program base and executable"
                        .into(),
            }
            .into());
        }
        Ok(())
    }
}

/// Host information confirmed before the client sends artifact bytes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkloadPreflight {
    /// The execution architecture of a program or guest disk.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_arch: Option<GuestArch>,
    /// The current sandbox, if the host already has this name.
    pub existing_id: Option<crate::shared::ids::SandboxId>,
    /// Whether this host knows the saved instance as an earlier instance of this name.
    #[serde(default)]
    pub replaces_expected: bool,
}

/// The opaque key of a verified workload awaiting activation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkloadReceipt {
    /// The one-use key. The host also checks the original authenticated caller.
    pub id: String,
    /// The verified provider destination for a Worker workload.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worker_destination: Option<crate::shared::worker_workload::WorkerPublicationDestination>,
    /// The local publication result supplied during Worker activation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worker_publication: Option<crate::shared::worker_workload::WorkerPublication>,
}

impl WorkloadReceipt {
    /// Create a receipt without Worker publication data.
    #[must_use]
    pub fn new(id: String) -> Self {
        Self {
            id,
            worker_destination: None,
            worker_publication: None,
        }
    }
}

/// The current state of a receipt owned by the authenticated caller.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkloadStatus {
    /// The host can still accept an activation.
    Pending,
    /// The host can no longer accept an activation.
    Expired,
    /// The host accepted the request and has no final result yet.
    Activating,
    /// The activation failed.
    Failed,
    /// The exact published deployment is ready.
    Ready(WorkloadResult),
    /// The exact published deployment is no longer ready.
    Inactive(WorkloadResult),
}

/// A progress point or the final result of workload activation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkloadActivationEvent {
    /// The host reports an activation step or heartbeat.
    Progress(crate::shared::driver::CreateProgress),
    /// The requested workload is active.
    Ready(WorkloadResult),
}

/// The first upload message. The receiver verifies its claims before activation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkloadBegin {
    /// The preflight requirements.
    pub requirements: WorkloadRequirements,
    /// The byte length of the compressed archive.
    pub length: u64,
    /// The lowercase Secure Hash Algorithm 256 (SHA-256) archive digest.
    pub sha256: String,
    /// The recipe and artifact metadata.
    pub manifest: WorkloadManifest,
}

/// Recipe and artifact metadata for the received archive.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkloadManifest {
    /// The SHA-256 digest of the originating Sandboxfile.
    pub sandboxfile_sha256: String,
    /// The startup argument vector.
    pub startup: Vec<String>,
    /// The TCP service port inside the guest, when declared.
    pub service_port: Option<u16>,
    /// The guest disk and kernel metadata for a guest bundle.
    pub guest: Option<GuestBundleMembers>,
    /// The verified modules for Worker publication.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worker: Option<crate::shared::worker_workload::WorkerWorkload>,
}

/// Derive the verified startup, service port, and digest from one recipe.
#[cfg(any(
    feature = "workload-client",
    all(target_family = "wasm", feature = "cloudflare")
))]
pub(crate) fn recipe_manifest(
    recipe: &[u8],
    guest: Option<GuestBundleMembers>,
) -> SandboxResult<WorkloadManifest> {
    use crate::shared::sandboxfile::{Sandboxfile, StepKind};
    use sha2::{Digest, Sha256};
    let text = std::str::from_utf8(recipe).map_err(|error| SandboxError::InvalidSpec {
        field: "Sandboxfile".into(),
        reason: error.to_string(),
    })?;
    let parsed = Sandboxfile::parse(text)?;
    let mut startup = Vec::new();
    let mut service_port = None;
    for step in parsed.steps {
        match step.kind {
            StepKind::Cmd(command) => startup = command,
            StepKind::Expose(port) => service_port = Some(port.get()),
            _ => {}
        }
    }
    Ok(WorkloadManifest {
        sandboxfile_sha256: format!("{:x}", Sha256::digest(recipe)),
        startup,
        service_port,
        guest,
        worker: None,
    })
}

/// The files and kernel recipe of a complete guest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuestBundleMembers {
    /// The ext4 guest disk.
    pub disk: WorkloadMember,
    /// The Linux kernel.
    pub kernel: WorkloadMember,
    /// The digest of the optional originating Kernelfile.
    pub kernelfile_sha256: Option<String>,
    /// The kernel release recorded by the build, when known.
    pub kernel_release: Option<String>,
}

/// The verified length and digest of one bundle member.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkloadMember {
    /// The byte length.
    pub length: u64,
    /// The lowercase SHA-256 digest.
    pub sha256: String,
}

/// One part of the single workload upload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[allow(
    clippy::large_enum_variant,
    reason = "one upload carries one small manifest"
)]
pub enum WorkloadUpload {
    /// The metadata, sent before any artifact bytes.
    Begin(WorkloadBegin),
    /// The next bytes of the compressed archive.
    Chunk(Vec<u8>),
}

/// An owned stream of workload upload messages.
pub type WorkloadStream =
    std::pin::Pin<Box<dyn futures::Stream<Item = WorkloadUpload> + Send + 'static>>;

/// The ready sandbox returned by activation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkloadResult {
    /// The new or updated sandbox.
    pub id: crate::shared::ids::SandboxId,
    /// A service address reachable by the client, when available.
    pub service_address: Option<String>,
}

/// Progress and the final result returned by one activation.
pub type WorkloadActivationStream =
    std::pin::Pin<Box<dyn futures::Stream<Item = SandboxResult<WorkloadActivationEvent>> + Send>>;

#[cfg(any(
    feature = "cloudflare",
    all(not(target_family = "wasm"), feature = "workload-delivery")
))]
pub(crate) async fn receive_workload_bytes<S, F, W>(
    ctx: &foundation_context::Ctx,
    begin: &WorkloadBegin,
    input: S,
    limits: &crate::shared::limits::SandboxLimits,
    mut write: F,
) -> SandboxResult<()>
where
    S: futures::Stream<Item = foundation_connectrpc::ConnectResult<WorkloadUpload>>,
    F: FnMut(Vec<u8>, u64) -> W,
    W: std::future::Future<Output = SandboxResult<()>>,
{
    use futures::StreamExt as _;
    use sha2::{Digest, Sha256};

    let invalid = |reason: &str| SandboxError::InvalidSpec {
        field: "workload".to_string(),
        reason: reason.to_string(),
    };
    let mut input = std::pin::pin!(input);
    let mut digest = Sha256::new();
    let mut written = 0u64;
    let clock = ctx.clock();
    loop {
        let receive = input.next();
        let deadline =
            crate::shared::control::wait_until(clock.now() + limits.upload_idle_timeout, ctx);
        let frame = match futures::future::select(receive, Box::pin(deadline)).await {
            futures::future::Either::Left((frame, _)) => frame,
            futures::future::Either::Right((elapsed, _)) => {
                elapsed?;
                return Err(invalid("the workload upload stopped sending bytes").into());
            }
        };
        let Some(frame) = frame else { break };
        let frame = frame.map_err(|error| SandboxError::from_connect(error.current_context()))?;
        let WorkloadUpload::Chunk(bytes) = frame else {
            return Err(invalid("the upload must have exactly one header").into());
        };
        if bytes.is_empty() || bytes.len() > limits.chunk_bytes {
            return Err(invalid("the workload chunk has an invalid size").into());
        }
        let end = written.saturating_add(bytes.len() as u64);
        if end > begin.length {
            return Err(invalid("the upload exceeded its declared length").into());
        }
        digest.update(&bytes);
        write(bytes, written).await?;
        written = end;
    }
    if written != begin.length {
        return Err(invalid("the upload ended before its declared length").into());
    }
    let actual = format!("{:x}", digest.finalize());
    if actual != begin.sha256 {
        return Err(SandboxError::ArtifactHashMismatch {
            expected: begin.sha256.clone(),
            actual,
        }
        .into());
    }
    Ok(())
}

pub(crate) fn unsupported_delivery() -> foundation_errstacks::ErrorTrace<SandboxError> {
    SandboxError::UnsupportedCapability {
        capability: "workload upload".to_string(),
    }
    .into()
}
