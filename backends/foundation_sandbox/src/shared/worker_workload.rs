//! Describes the verified build output of a Worker workload.

use serde::{Deserialize, Serialize};

use crate::host_client::HostIdentity;
use crate::shared::guest_deploy::WorkloadMember;
use crate::shared::ids::{SandboxId, SlaveName};
use crate::shared::personal_host::PersonalHostKey;
use crate::shared::sandboxfile::WorkerBase;

/// The exact recipe and generated modules of a Worker workload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerWorkload {
    /// The project whose configured authority can publish the workload.
    pub project: HostIdentity,
    /// The workload name within the project's namespace.
    pub name: SlaveName,
    /// The optional explicit Cloudflare Worker script name from the recipe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script_name: Option<String>,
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

/// The only provider destination authorized for one staged receipt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerPublicationDestination {
    /// The verified Cloudflare account.
    pub account: String,
    /// The receipt's provider script name.
    pub script: String,
    /// The exact HTTPS route of the script.
    pub address: String,
}

/// Requests cleanup for one workload in the authenticated plane.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerCleanupRequest {
    /// The selected workload name.
    pub name: SlaveName,
    /// A receipt the caller no longer intends to activate.
    pub abandon: Option<SandboxId>,
}

/// A receipt whose unselected provider resource can be removed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerCleanupCandidate {
    /// The receipt that owns the provider resource.
    pub receipt: SandboxId,
    /// The exact provider destination.
    pub destination: WorkerPublicationDestination,
}

/// Cleanup authorized for one workload and authenticated caller.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerCleanupBatch {
    /// The inactive candidates. The selected candidate is absent.
    pub candidates: Vec<WorkerCleanupCandidate>,
    /// Reservations that still need an explicit abandonment decision.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pending: Vec<WorkerCleanupCandidate>,
}

/// Acknowledges removal of one inactive candidate by the local Deployer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerCleanupAck {
    /// The workload whose candidate the caller removes.
    pub name: SlaveName,
    /// The retired candidate that the caller removed or verified absent.
    pub receipt: SandboxId,
}

impl WorkerPublicationDestination {
    /// Derive a candidate from the verified personal plane and full receipt.
    ///
    /// # Errors
    /// Rejects an endpoint or binding that does not match the plane.
    pub fn for_receipt(
        host: &PersonalHostKey,
        project: &HostIdentity,
        endpoint: &str,
        receipt: &SandboxId,
    ) -> crate::shared::error::SandboxResult<Self> {
        use sha2::{Digest, Sha256};

        let subdomain = Self::verify_plane(host, project, endpoint)?;
        let plane = host.digest();
        let digest = Sha256::new()
            .chain_update(b"ewe-sandbox-worker-candidate-v1")
            .chain_update(plane)
            .chain_update(receipt.as_str())
            .finalize();
        let encoded = format!("{digest:x}");
        let script = format!("ewe-wl-{}", &encoded[..56]);
        let address = format!("https://{script}.{subdomain}.workers.dev");
        Ok(Self {
            account: host.account().to_owned(),
            script,
            address,
        })
    }

    /// Derive a candidate for an explicit Worker script name, or fall back to the receipt-derived name.
    ///
    /// # Errors
    /// Rejects an invalid script name or an endpoint or binding that does not match the plane.
    pub fn for_receipt_with_name(
        host: &PersonalHostKey,
        project: &HostIdentity,
        endpoint: &str,
        receipt: &SandboxId,
        script_name: Option<&str>,
    ) -> crate::shared::error::SandboxResult<Self> {
        let Some(script) = script_name else {
            return Self::for_receipt(host, project, endpoint, receipt);
        };
        if !crate::shared::sandboxfile::is_valid_worker_script_name(script) {
            return Err(crate::shared::error::SandboxError::InvalidSpec {
                field: "worker.script_name".into(),
                reason: "Worker script name must use 1 to 63 lowercase letters, digits, or hyphens without outer hyphens or reserved platform prefixes".into(),
            }
            .into());
        }
        let subdomain = Self::verify_plane(host, project, endpoint)?;
        let address = format!("https://{script}.{subdomain}.workers.dev");
        Ok(Self {
            account: host.account().to_owned(),
            script: script.to_owned(),
            address,
        })
    }

    /// Verify a published Worker address against this plane and return its explicit script name, if any.
    ///
    /// Returns `Ok(None)` for a receipt-derived Worker (`ewe-wl-...`) and `Ok(Some(name))` for a
    /// valid `NAME`-based Worker in the same verified plane.
    ///
    /// # Errors
    /// Rejects addresses from another plane, reserved prefixes, or invalid script names.
    pub fn script_name_for_address(
        host: &PersonalHostKey,
        project: &HostIdentity,
        endpoint: &str,
        receipt: &SandboxId,
        address: &str,
    ) -> crate::shared::error::SandboxResult<Option<String>> {
        let receipt_dest = Self::for_receipt(host, project, endpoint, receipt)?;
        if address == receipt_dest.address {
            return Ok(None);
        }
        let subdomain = Self::verify_plane(host, project, endpoint)?;
        let suffix = format!(".{subdomain}.workers.dev");
        let Some(script) = address
            .strip_prefix("https://")
            .and_then(|rest| rest.strip_suffix(&suffix))
        else {
            return Err(crate::shared::error::SandboxError::Unauthorized.into());
        };
        if !crate::shared::sandboxfile::is_valid_worker_script_name(script) {
            return Err(crate::shared::error::SandboxError::Unauthorized.into());
        }
        let named = Self::for_receipt_with_name(host, project, endpoint, receipt, Some(script))?;
        if named.address == address {
            Ok(Some(script.to_owned()))
        } else {
            Err(crate::shared::error::SandboxError::Unauthorized.into())
        }
    }

    /// Verify a cleanup candidate destination against this plane and return the verified script name.
    ///
    /// Returns `Ok(None)` when the candidate is the receipt-derived Worker for this plane and receipt,
    /// or `Ok(Some(script))` when it is a valid `NAME`-based Worker in this plane.
    ///
    /// # Errors
    /// Rejects foreign planes, reserved platform prefixes, mismatched accounts, or invalid routes.
    pub fn verify_cleanup_destination(
        host: &PersonalHostKey,
        project: &HostIdentity,
        endpoint: &str,
        receipt: &SandboxId,
        destination: &Self,
        expected_script: Option<&str>,
    ) -> crate::shared::error::SandboxResult<Option<String>> {
        let receipt_dest = Self::for_receipt(host, project, endpoint, receipt)?;
        if destination == &receipt_dest {
            return Ok(None);
        }
        if let Some(script) = expected_script {
            if Self::for_receipt_with_name(host, project, endpoint, receipt, Some(script))
                .is_ok_and(|named| &named == destination)
            {
                return Ok(Some(script.to_owned()));
            }
        }
        if crate::shared::sandboxfile::is_valid_worker_script_name(&destination.script)
            && Self::for_receipt_with_name(
                host,
                project,
                endpoint,
                receipt,
                Some(&destination.script),
            )
            .is_ok_and(|named| &named == destination)
        {
            return Ok(Some(destination.script.clone()));
        }
        Err(crate::shared::error::SandboxError::Unauthorized.into())
    }

    /// Check the registered plane before selecting its saved credentials.
    ///
    /// # Errors
    /// Rejects an endpoint or binding that does not match the plane.
    pub fn verify_plane<'a>(
        host: &PersonalHostKey,
        project: &HostIdentity,
        endpoint: &'a str,
    ) -> crate::shared::error::SandboxResult<&'a str> {
        use sha2::{Digest, Sha256};

        let invalid = || crate::shared::error::SandboxError::Unauthorized;
        let plane = host.digest();
        let worker = format!("ewe-ph-{}", &plane[..56]);
        let expected = HostIdentity::new(
            Sha256::new()
                .chain_update(host.account())
                .chain_update([0_u8])
                .chain_update(&worker)
                .finalize()
                .into(),
        );
        if project != &expected {
            return Err(invalid().into());
        }
        let prefix = format!("https://{worker}.");
        let endpoint = endpoint.strip_suffix('/').unwrap_or(endpoint);
        endpoint
            .strip_prefix(&prefix)
            .and_then(|address| address.strip_suffix(".workers.dev"))
            .filter(|name| {
                !name.is_empty()
                    && name.len() <= 63
                    && !name.starts_with('-')
                    && !name.ends_with('-')
                    && name.bytes().all(|byte| {
                        byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'
                    })
            })
            .ok_or_else(|| invalid().into())
    }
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
        if let Some(script_name) = &self.script_name {
            if !crate::shared::sandboxfile::is_valid_worker_script_name(script_name) {
                return Err(
                    invalid("the Worker script name is invalid or uses a reserved prefix").into(),
                );
            }
        }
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
