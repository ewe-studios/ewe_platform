//! Check the host requirements of a custom guest before artifact transfer.

use serde::{Deserialize, Serialize};

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::ids::DriverId;
use crate::shared::rpc::messages::ProbeResponse;
use crate::shared::spec::GuestArch;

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
    /// The client’s saved instance, when it already has a route.
    #[serde(default)]
    pub expected_id: Option<crate::shared::ids::SandboxId>,
}

/// The execution format the host must accept before upload.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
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
}

/// Host information confirmed before the client sends artifact bytes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkloadPreflight {
    /// The execution host architecture.
    pub guest_arch: GuestArch,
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
