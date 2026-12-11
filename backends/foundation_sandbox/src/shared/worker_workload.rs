//! Describes the verified build output of a Worker workload.

use serde::{Deserialize, Serialize};

use crate::host_client::HostIdentity;
use crate::shared::guest_deploy::WorkloadMember;
use crate::shared::ids::SlaveName;
use crate::shared::sandboxfile::WorkerBase;

/// The exact recipe and generated modules of a Worker workload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerWorkload {
    /// The project whose configured authority can publish the workload.
    pub project: HostIdentity,
    /// The workload name within the project's namespace.
    pub name: SlaveName,
    /// The recipe's exact build tool selection.
    pub tool: WorkerBase,
    /// The digest of the source snapshot used to prepare these modules.
    pub source_sha256: String,
    /// The digest of the Sandboxfile within the source archive.
    pub sandboxfile_sha256: String,
    /// The module that the Worker runtime starts.
    pub main_module: String,
    /// Every module in the prepared artifact.
    pub modules: Vec<WorkerWorkloadModule>,
}

/// The verified data and identifying name of one generated module.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerWorkloadModule {
    /// The relative import name in the bundle.
    pub name: String,
    /// The actual media type of the generated module.
    pub content_type: String,
    /// The verified length and digest of the bytes in the archive.
    pub artifact: WorkloadMember,
}

/// The result of publishing a workload through its registered authority.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerPublication {
    /// The exact provider deployment identifier.
    pub deployment: String,
    /// The authenticated project's workload address.
    pub address: String,
}

/// Checks whether this registered authority accepts the requested build format.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerPublicationTarget {
    /// The verified identity of the project.
    pub project: HostIdentity,
    /// The exact build tool and version selected by the recipe.
    pub tool: WorkerBase,
    /// The named workload in the project's publication namespace.
    pub name: SlaveName,
}

impl WorkerWorkload {
    /// Check the build identity, unique module names, and declared limits.
    /// # Errors
    /// Reports an incomplete or invalid prepared manifest.
    pub fn validate(
        &self,
        max_module_bytes: u64,
        max_bundle_bytes: u64,
        max_modules: usize,
    ) -> crate::shared::error::SandboxResult<()> {
        use crate::shared::error::SandboxError;
        use std::collections::BTreeSet;

        let invalid = |reason: &str| SandboxError::InvalidSpec {
            field: "Worker workload".into(),
            reason: reason.into(),
        };
        let digest = |text: &str| {
            text.len() == 64
                && text
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        };
        if !digest(&self.source_sha256)
            || !digest(&self.sandboxfile_sha256)
            || self.modules.is_empty()
            || self.modules.len() > max_modules
        {
            return Err(invalid("the build identity or module count is invalid").into());
        }
        let mut names = BTreeSet::new();
        let mut total = 0_u64;
        for module in &self.modules {
            let name = module.name.strip_prefix("./").unwrap_or(&module.name);
            if name == "metadata"
                || name.split('/').any(|part| {
                    matches!(part, "" | "." | "..")
                        || !part
                            .bytes()
                            .all(|byte| byte.is_ascii_alphanumeric() || b"._-@+".contains(&byte))
                })
                || !names.insert(name)
            {
                return Err(invalid("a prepared module name is unsafe or repeated").into());
            }
            if module.artifact.length > max_module_bytes || !digest(&module.artifact.sha256) {
                return Err(
                    invalid("a module exceeds its limit or has an invalid checksum").into(),
                );
            }
            total = total
                .checked_add(module.artifact.length)
                .ok_or_else(|| invalid("the prepared bundle exceeds its byte budget"))?;
        }
        if total > max_bundle_bytes
            || !self.modules.iter().any(|module| {
                module.name == self.main_module
                    && module.content_type == "application/javascript+module"
            })
        {
            return Err(invalid("the bundle exceeds its budget or lacks its entry module").into());
        }
        Ok(())
    }
}
