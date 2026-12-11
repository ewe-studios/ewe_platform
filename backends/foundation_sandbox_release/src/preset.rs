//! Resolve the same versioned service base for each supported execution driver.

use serde::{Deserialize, Serialize};

use crate::{GuestArch, KernelDriver, release_name::ReleaseGuestName, valid_digest};

/// Preset identifier used by the ordinary deployment command.
pub const AGENT_RPC_PRESET: &str = "agent_rpc";
/// First candidate version of the packaged agent service.
pub const AGENT_RPC_BASE: &str = "ewe/agent-rpc:0.0.5";

/// One platform for a service release.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PresetPlatform {
    /// A registry image that Docker can start.
    Docker,
    /// A Linux guest disk with its matching kernel.
    Firecracker,
    /// An agent-enabled Worker with its compatible image.
    Cloudflare,
}

impl PresetPlatform {
    pub(crate) fn supports_arch(self, arch: GuestArch) -> bool {
        !matches!((self, arch), (Self::Cloudflare, GuestArch::Aarch64))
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
    /// A guest filesystem and kernel with verified release asset digests.
    Firecracker {
        disk: PresetArtifact,
        kernel: PresetArtifact,
        driver: KernelDriver,
    },
    /// Modules and a container image for an agent-enabled Worker.
    Cloudflare {
        modules: PresetArtifact,
        image: PresetArtifact,
    },
}

impl PresetArtifacts {
    /// The platform that consumes these artifacts.
    #[must_use]
    pub fn platform(&self) -> PresetPlatform {
        match self {
            Self::Docker { .. } => PresetPlatform::Docker,
            Self::Firecracker { .. } => PresetPlatform::Firecracker,
            Self::Cloudflare { .. } => PresetPlatform::Cloudflare,
        }
    }

    /// Return the release files required by these artifacts.
    pub fn release_archives(&self) -> impl Iterator<Item = &PresetArtifact> + Clone {
        let archives = match self {
            Self::Docker { .. } => [None, None],
            Self::Firecracker { disk, kernel, .. } => [Some(disk), Some(kernel)],
            Self::Cloudflare { modules, .. } => [Some(modules), None],
        };
        archives.into_iter().flatten()
    }

    fn verified(&self) -> bool {
        match self {
            Self::Docker { image } => image.verified_image(),
            Self::Firecracker {
                disk,
                kernel,
                driver,
            } => {
                *driver == KernelDriver::Firecracker
                    && disk.verified_archive()
                    && kernel.verified_archive()
            }
            Self::Cloudflare { modules, image } => {
                modules.verified_archive() && image.verified_image()
            }
        }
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
}

/// How the client names the exact same service base.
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
        let valid = name.distribution() == "agent-rpc"
            && (0..3).all(|_| {
                parts.next().is_some_and(|part| {
                    (part == "0" || !part.starts_with('0')) && part.parse::<u64>().is_ok()
                })
            })
            && parts.next().is_none();
        valid.then_some(Self::Base(base))
    }

    fn base(self) -> Option<&'a str> {
        match self {
            Self::Preset(AGENT_RPC_PRESET) => Some(AGENT_RPC_BASE),
            Self::Preset(_) => None,
            Self::Base(base) => Self::versioned_base(base).map(|_| base),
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

/// Select the exact requested deployment artifacts.
/// # Errors
/// Returns an error for invalid, missing, or ambiguous catalog entries.
pub fn resolve_preset<'a>(
    entries: &'a [PresetEntry],
    reference: PresetReference<'_>,
    platform: PresetPlatform,
    arch: GuestArch,
) -> Result<&'a PresetEntry, PresetResolutionError> {
    let base = reference.base().ok_or(PresetResolutionError::InvalidName)?;
    let mut selected = entries.iter().filter(|entry| {
        entry.base == base && entry.arch == arch && entry.artifacts.platform() == platform
    });
    let entry = selected.next().ok_or(PresetResolutionError::Missing)?;
    if selected.next().is_some() {
        return Err(PresetResolutionError::Ambiguous);
    }
    if !platform.supports_arch(arch) || !entry.artifacts.verified() {
        return Err(PresetResolutionError::InvalidArtifact);
    }
    Ok(entry)
}

pub(crate) fn validate_entries(entries: &[PresetEntry]) -> Result<(), PresetResolutionError> {
    let mut keys = std::collections::HashSet::new();
    for entry in entries {
        if PresetReference::versioned_base(&entry.base).is_none() {
            return Err(PresetResolutionError::InvalidName);
        }
        if !entry.artifacts.platform().supports_arch(entry.arch) || !entry.artifacts.verified() {
            return Err(PresetResolutionError::InvalidArtifact);
        }
        if !keys.insert((&entry.base, entry.arch.as_str(), entry.artifacts.platform())) {
            return Err(PresetResolutionError::Ambiguous);
        }
    }
    Ok(())
}
