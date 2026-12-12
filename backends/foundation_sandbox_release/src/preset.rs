//! Resolve the same versioned service base for each supported execution driver.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::{release_name::ReleaseGuestName, valid_digest, GuestArch, KernelDriver};

/// Preset identifier used by the ordinary deployment command.
pub const AGENT_RPC_PRESET: &str = "agent_rpc";
/// First candidate version of the packaged agent service.
pub const AGENT_RPC_BASE: &str = "ewe/agent-rpc:0.0.5";
/// Stable release file name of the prepared agent Worker modules.
///
/// The release producer packages the Wrangler `deploy --dry-run` upload under
/// this name. The catalog names the same file for the Worker preset.
pub const AGENT_RPC_WORKER_ARCHIVE: &str = "agent-rpc-worker.tar.gz";

/// One target namespace in the release catalog.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PresetTarget {
    /// A registry image that Docker can start.
    Docker,
    /// A Linux guest disk with its matching Firecracker kernel.
    Firecracker,
    /// A Linux guest disk with its matching libkrun kernel.
    Libkrun,
    /// An agent-enabled Worker with its Worker modules and compatible image.
    CloudflareWorker,
    /// A Cloudflare container image that carries the program.
    CloudflareContainer,
}

impl PresetTarget {
    /// The target accepts the guest architecture.
    #[must_use]
    pub fn supports_arch(self, arch: GuestArch) -> bool {
        !matches!(
            (self, arch),
            (
                Self::CloudflareWorker | Self::CloudflareContainer,
                GuestArch::Aarch64
            )
        )
    }

    /// The target runs the native workload path.
    #[must_use]
    pub fn is_native(self) -> bool {
        matches!(self, Self::Docker | Self::Firecracker | Self::Libkrun)
    }

    /// The target runs through the Cloudflare project deployer.
    #[must_use]
    pub fn is_cloudflare(self) -> bool {
        matches!(self, Self::CloudflareWorker | Self::CloudflareContainer)
    }

    /// The kernel driver that a guest target loads.
    #[must_use]
    pub fn kernel_driver(self) -> Option<KernelDriver> {
        match self {
            Self::Firecracker => Some(KernelDriver::Firecracker),
            Self::Libkrun => Some(KernelDriver::Libkrun),
            Self::Docker | Self::CloudflareWorker | Self::CloudflareContainer => None,
        }
    }
}

/// One immutable artifact selected by its location and digest.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PresetArtifact {
    /// Name in the operator release or a repository with a verified digest.
    pub location: String,
    /// Lowercase digest of the exact selected bytes or OCI manifest.
    pub sha256: String,
}

impl PresetArtifact {
    /// Parse a digest-pinned registry reference such as `repo/image@sha256:...`.
    ///
    /// The release producer uses this constructor so a catalog never holds an
    /// empty, tag-only, or digest-free image reference.
    ///
    /// # Errors
    /// Returns [`PresetResolutionError::InvalidArtifact`] when the reference is
    /// empty, has no repository, or is not pinned to a valid SHA-256 digest.
    #[must_use]
    pub fn pinned_image(reference: &str) -> Result<Self, PresetResolutionError> {
        let sha256 = reference
            .split_once("@sha256:")
            .map_or("", |(_, digest)| digest)
            .to_owned();
        let artifact = Self {
            location: reference.to_owned(),
            sha256,
        };
        artifact
            .verified_image()
            .then_some(artifact)
            .ok_or(PresetResolutionError::InvalidArtifact)
    }

    fn verified_archive(&self) -> bool {
        self.location.strip_suffix(".tar.gz").is_some_and(|name| {
            !name.is_empty()
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
        }) && valid_digest(&self.sha256)
    }

    fn verified_image(&self) -> bool {
        self.location
            .split_once("@sha256:")
            .is_some_and(|(repository, digest)| {
                repository.contains('/')
                    && repository.bytes().all(|byte| {
                        byte.is_ascii_lowercase()
                            || byte.is_ascii_digit()
                            || matches!(byte, b'.' | b'-' | b'_' | b'/' | b':')
                    })
                    && digest == self.sha256
                    && valid_digest(digest)
            })
    }
}

/// Artifacts selected together to start the service.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PresetArtifacts {
    /// A verified image manifest for the selected Docker platform.
    Docker { image: PresetArtifact },
    /// A guest filesystem and Firecracker kernel with verified release digests.
    Firecracker {
        disk: PresetArtifact,
        kernel: PresetArtifact,
        driver: KernelDriver,
    },
    /// A guest filesystem and libkrun kernel with verified release digests.
    Libkrun {
        disk: PresetArtifact,
        kernel: PresetArtifact,
    },
    /// Modules and a container image for an agent-enabled Worker.
    #[serde(rename = "cloudflareworker")]
    CloudflareWorker {
        modules: PresetArtifact,
        image: PresetArtifact,
    },
    /// A container image for Cloudflare Containers.
    #[serde(rename = "cloudflarecontainer")]
    CloudflareContainer { image: PresetArtifact },
}

impl PresetArtifacts {
    /// The target that consumes these artifacts.
    #[must_use]
    pub fn platform(&self) -> PresetTarget {
        match self {
            Self::Docker { .. } => PresetTarget::Docker,
            Self::Firecracker { .. } => PresetTarget::Firecracker,
            Self::Libkrun { .. } => PresetTarget::Libkrun,
            Self::CloudflareWorker { .. } => PresetTarget::CloudflareWorker,
            Self::CloudflareContainer { .. } => PresetTarget::CloudflareContainer,
        }
    }

    /// Return the release files required by these artifacts.
    pub fn release_archives(&self) -> impl Iterator<Item = &PresetArtifact> + Clone {
        let archives = match self {
            Self::Docker { .. } | Self::CloudflareContainer { .. } => [None, None],
            Self::Firecracker { disk, kernel, .. } | Self::Libkrun { disk, kernel } => {
                [Some(disk), Some(kernel)]
            }
            Self::CloudflareWorker { modules, .. } => [Some(modules), None],
        };
        archives.into_iter().flatten()
    }

    fn verified(&self) -> bool {
        match self {
            Self::Docker { image } | Self::CloudflareContainer { image } => image.verified_image(),
            Self::Firecracker {
                disk,
                kernel,
                driver,
            } => {
                *driver == KernelDriver::Firecracker
                    && disk.verified_archive()
                    && kernel.verified_archive()
            }
            Self::Libkrun { disk, kernel } => disk.verified_archive() && kernel.verified_archive(),
            Self::CloudflareWorker { modules, image } => {
                modules.verified_archive() && image.verified_image()
            }
        }
    }
}

/// A program installed from a trusted release recipe.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgramRecipe {
    /// One project file included with the program.
    pub file: String,
    /// The executable and its arguments, in execution order.
    pub command: Vec<String>,
    /// The port the program listens on inside the sandbox.
    pub port: u16,
}

impl ProgramRecipe {
    fn valid(&self) -> bool {
        self.port != 0
            && self
                .file
                .as_bytes()
                .first()
                .is_some_and(u8::is_ascii_alphanumeric)
            && self
                .file
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
            && !matches!(self.file.as_str(), "Sandboxfile" | "manifest.json")
            && self.command.first().is_some_and(|arg| arg.starts_with('/'))
            && self
                .command
                .iter()
                .all(|arg| !arg.contains(char::is_control))
    }
}

/// One release catalog row for a version and platform.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PresetEntry {
    /// Exact canonical release base, for example `ewe/agent-rpc:0.0.5`.
    pub base: String,
    /// The architecture of the execution host or its container.
    pub arch: GuestArch,
    /// Verified artifacts that the execution platform can consume.
    pub artifacts: PresetArtifacts,
    /// The program definition for a custom workload.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<ProgramRecipe>,
}

/// How the client names the exact same service base.
#[derive(Clone, Copy)]
pub enum PresetReference<'a> {
    /// A preset identifier, such as `agent_rpc`.
    Preset(&'a str),
    /// The complete version selected by a recipe.
    Base(&'a str),
}

impl<'a> PresetReference<'a> {
    /// Parse the exact versioned base recognized by a recipe.
    #[must_use]
    pub fn versioned_base(base: &'a str) -> Option<Self> {
        let name = ReleaseGuestName::parse(base)?;
        let mut parts = name.version().split('.');
        let valid = (0..3).all(|_| {
            parts.next().is_some_and(|part| {
                (part == "0" || !part.starts_with('0')) && part.parse::<u64>().is_ok()
            })
        }) && parts.next().is_none();
        valid.then_some(Self::Base(base))
    }

    fn selection(self) -> Result<Selection<'a>, PresetResolutionError> {
        match self {
            Self::Preset(AGENT_RPC_PRESET) => Ok(Selection::Exact(AGENT_RPC_BASE)),
            Self::Preset(alias)
                if !alias.is_empty()
                    && alias
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') =>
            {
                Ok(Selection::Distribution(alias.replace('_', "-")))
            }
            Self::Base(base) if Self::versioned_base(base).is_some() => Ok(Selection::Exact(base)),
            _ => Err(PresetResolutionError::InvalidName),
        }
    }
}

enum Selection<'a> {
    Exact(&'a str),
    Distribution(String),
}

impl Selection<'_> {
    fn matches(&self, base: &str) -> bool {
        match self {
            Self::Exact(requested) => *requested == base,
            Self::Distribution(distribution) => ReleaseGuestName::parse(base)
                .is_some_and(|name| name.distribution() == distribution),
        }
    }
}

/// Reject invalid, missing, or ambiguous service catalog rows.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PresetResolutionError {
    /// The versioned name or preset identifier has the wrong form.
    InvalidName,
    /// No row supplies the exact service release for this platform.
    Missing,
    /// More than one row claims the same release and platform.
    Ambiguous,
    /// The matching row has unsafe or incomplete artifact metadata.
    InvalidArtifact,
}

/// Select the exact requested deployment artifacts from one target list.
/// # Errors
/// Returns an error for invalid, missing, or ambiguous catalog entries.
pub fn resolve_preset<'a>(
    entries: &'a [PresetEntry],
    reference: PresetReference<'_>,
    target: PresetTarget,
    arch: GuestArch,
) -> Result<&'a PresetEntry, PresetResolutionError> {
    if !target.supports_arch(arch) {
        return Err(PresetResolutionError::InvalidArtifact);
    }
    let selection = reference.selection()?;
    let mut selected = entries.iter().filter(|entry| {
        selection.matches(&entry.base) && entry.arch == arch && entry.artifacts.platform() == target
    });
    let entry = selected.next().ok_or(PresetResolutionError::Missing)?;
    if selected.next().is_some() {
        return Err(PresetResolutionError::Ambiguous);
    }
    if !entry.valid(target) {
        return Err(PresetResolutionError::InvalidArtifact);
    }
    Ok(entry)
}

pub(crate) fn validate_entries(
    entries: &BTreeMap<PresetTarget, Vec<PresetEntry>>,
) -> Result<(), PresetResolutionError> {
    for (target, list) in entries {
        let mut keys = HashSet::new();
        for entry in list {
            if PresetReference::versioned_base(&entry.base).is_none() {
                return Err(PresetResolutionError::InvalidName);
            }
            if !entry.valid(*target) {
                return Err(PresetResolutionError::InvalidArtifact);
            }
            if !keys.insert((&entry.base, entry.arch.as_str())) {
                return Err(PresetResolutionError::Ambiguous);
            }
        }
    }
    Ok(())
}

impl PresetEntry {
    fn valid(&self, target: PresetTarget) -> bool {
        let agent = ReleaseGuestName::parse(&self.base)
            .is_some_and(|name| name.distribution() == "agent-rpc");
        self.artifacts.platform() == target
            && target.supports_arch(self.arch)
            && self.artifacts.verified()
            && match &self.program {
                Some(program) => !agent && program.valid(),
                // A container image carries its program. Every other target
                // needs the trusted agent service when it names no program.
                None => agent || target == PresetTarget::CloudflareContainer,
            }
    }
}
