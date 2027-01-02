//! Formats that an authenticated control plane accepts for named deployment.

use serde::{Deserialize, Serialize};

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::guest_deploy::CloudflareProgramRuntime;
use crate::shared::sandboxfile::WorkerBase;
use crate::shared::spec::GuestArch;
use crate::shared::worker_workload::WorkerWorkload;

/// One supported Worker build format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerWorkloadFormat {
    /// A Worker built from Rust.
    Rust,
    /// A Wrangler bundle with JavaScript modules.
    #[serde(rename = "javascript")]
    JavaScript,
    /// A Wrangler bundle with a separate WebAssembly module.
    #[serde(rename = "javascript_with_wasm")]
    JavaScriptWithWasm,
}

impl WorkerWorkloadFormat {
    /// The formats the existing prepared-module publication path supports.
    pub const ALL: [Self; 3] = [Self::Rust, Self::JavaScript, Self::JavaScriptWithWasm];

    fn accepts_recipe(self, tool: &WorkerBase) -> bool {
        matches!(
            (self, tool),
            (Self::Rust, WorkerBase::Ewe(_))
                | (
                    Self::JavaScript | Self::JavaScriptWithWasm,
                    WorkerBase::Wrangler(_)
                )
        )
    }

    fn for_bundle(bundle: &WorkerWorkload) -> Self {
        match bundle.tool {
            WorkerBase::Ewe(_) => Self::Rust,
            WorkerBase::Wrangler(_) => {
                if bundle
                    .modules
                    .iter()
                    .any(|module| module.content_type == "application/wasm")
                {
                    Self::JavaScriptWithWasm
                } else {
                    Self::JavaScript
                }
            }
        }
    }
}

/// The container runtime a project supplies for named Linux programs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgramWorkloadCapability {
    /// The architecture of programs that can run in the container.
    pub arch: GuestArch,
    /// The configured image base and its verified entry executables.
    pub runtime: CloudflareProgramRuntime,
}

/// Support for deploying native Linux `systemd` services on this host.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemdCapability {
    /// Whether the host accepts native `systemd` service deployments.
    pub supported: bool,
}

/// The formats advertised for named deployment by an authenticated host.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkloadCapabilities {
    /// The configured Linux program capability, when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<ProgramWorkloadCapability>,
    /// The prepared Worker module formats this project accepts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub workers: Vec<WorkerWorkloadFormat>,
    /// The native Linux `systemd` service deployment capability, when available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub systemd: Option<SystemdCapability>,
}

/// Return the default workload capabilities advertised by this native host build.
#[must_use]
pub fn native_host_capabilities() -> Option<WorkloadCapabilities> {
    #[cfg(all(target_os = "linux", feature = "systemd-deploy"))]
    {
        Some(WorkloadCapabilities {
            program: None,
            workers: Vec::new(),
            systemd: Some(SystemdCapability { supported: true }),
        })
    }
    #[cfg(not(all(target_os = "linux", feature = "systemd-deploy")))]
    {
        None
    }
}

impl WorkloadCapabilities {
    /// Return the program runtime for the requested architecture.
    ///
    /// # Errors
    /// Fails when the project does not supply the requested runtime.
    pub fn program(&self, arch: GuestArch) -> SandboxResult<&CloudflareProgramRuntime> {
        self.program
            .as_ref()
            .filter(|program| program.arch == arch)
            .map(|program| &program.runtime)
            .ok_or_else(|| {
                SandboxError::UnsupportedCapability {
                    capability: format!("named Linux programs for {}", arch.as_str()),
                }
                .into()
            })
    }

    /// Check that the project accepts at least one format from this recipe.
    ///
    /// # Errors
    /// Fails when the recipe tool cannot produce a supported format.
    pub fn confirm_worker_recipe(&self, tool: &WorkerBase) -> SandboxResult<()> {
        if self
            .workers
            .iter()
            .any(|format| format.accepts_recipe(tool))
        {
            return Ok(());
        }
        Err(SandboxError::UnsupportedCapability {
            capability: "the selected named Worker recipe".into(),
        }
        .into())
    }

    /// Check whether this host advertises native Linux `systemd` service deployment.
    #[must_use]
    pub fn supports_systemd(&self) -> bool {
        self.systemd.is_some_and(|capability| capability.supported)
    }

    /// Check the exact format before sending prepared modules to the project.
    ///
    /// # Errors
    /// Fails when the project does not accept the built module format.
    pub fn confirm_worker_bundle(&self, bundle: &WorkerWorkload) -> SandboxResult<()> {
        if self
            .workers
            .contains(&WorkerWorkloadFormat::for_bundle(bundle))
        {
            return Ok(());
        }
        Err(SandboxError::UnsupportedCapability {
            capability: "the prepared named Worker module format".into(),
        }
        .into())
    }
}
