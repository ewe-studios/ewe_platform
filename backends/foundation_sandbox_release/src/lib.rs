//! File names and metadata shared by sandbox release tools and the installer.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

mod arch;
/// Resolve versioned preset artifacts for the selected host.
pub mod preset;
/// Parse versioned guest and kernel names.
pub mod release_name;
/// Open the release archive for a prepared Worker upload.
#[cfg(feature = "worker-archives")]
pub mod worker_archive;

pub use arch::GuestArch;
use release_name::{ReleaseGuestName, ReleaseKernelName};

/// Catalog file name in a sandbox release.
pub const CATALOG_FILE: &str = "sandbox-release-catalog.json";
/// Checksum sidecar for the catalog file.
pub const CATALOG_SUMS: &str = "sandbox-release-catalog.json.sha256";
/// Directory in the operator cache that holds the installed catalog.
pub const VERIFIED_CATALOG_DIRECTORY: &str = "verified-release";
/// Name of the installed first-party guest image.
pub const RELEASE_GUEST_NAME: &str = "ewe/alpine:3.22.8";
/// The verified multi-platform index for the release Python recipe.
pub const RELEASE_PYTHON_OCI: &str = "docker.io/library/python@sha256:5d6f524024bca435ef0e1202bdc601fa883718491fc0a53bd139d08aeef2d419";

/// The pinned platform manifest selected by the release Python index.
#[must_use]
pub fn release_python_platform_digest(arch: GuestArch) -> &'static str {
    match arch {
        GuestArch::X86_64 => {
            "sha256:fbf2c61c22a913e496b04e7cba07834d2b927f92970b5d2b68fdb1f648773474"
        }
        GuestArch::Aarch64 => {
            "sha256:c26342aa191b679dec5a5487644bf0b706422596fe34947dfed43fe1ea861018"
        }
    }
}

/// Name of the first-party Firecracker kernel.
pub const RELEASE_FIRECRACKER_KERNEL_NAME: &str = "ewe/linux-kernel:6.1.155";
/// Name of the first-party libkrun kernel.
pub const RELEASE_LIBKRUN_KERNEL_NAME: &str = "ewe/linux-kernel:6.12.62";
/// The last catalog version without service presets.
pub const CATALOG_VERSION: u32 = 3;
/// The current format. It groups presets by target namespace.
///
/// Versions 4 and 5 are not accepted. A version 6 catalog always includes the agent preset.
pub const NAMESPACED_CATALOG_VERSION: u32 = 6;
/// Guest architectures included in a complete release.
pub const GUEST_ARCHITECTURES: [GuestArch; 2] = [GuestArch::X86_64, GuestArch::Aarch64];
/// Kernel variants included for each architecture.
pub const KERNEL_DRIVERS: [KernelDriver; 2] = [KernelDriver::Firecracker, KernelDriver::Libkrun];

/// Guest variants present in a complete version 3 release.
pub const RELEASE_GUESTS: [ReleaseGuest; 2] = [ReleaseGuest::Alpine, ReleaseGuest::Python];

/// A guest recipe that the operator release builds on both architectures.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReleaseGuest {
    /// A minimal Alpine Linux image.
    Alpine,
    /// The official Python interpreter on Alpine Linux.
    Python,
}

impl ReleaseGuest {
    /// The exact immutable name used by a recipe.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Alpine => RELEASE_GUEST_NAME,
            Self::Python => "ewe/python:3.12.16",
        }
    }

    /// The archive filename for one operator release and architecture.
    #[must_use]
    pub fn archive(self, tag: &str, arch: GuestArch) -> String {
        match self {
            Self::Alpine => guest_archive(tag, arch),
            Self::Python => format!("python-build-{tag}-{}.tar.gz", arch.as_str()),
        }
    }
}

/// The virtual machine driver that loads a kernel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KernelDriver {
    /// Firecracker.
    Firecracker,
    /// libkrun.
    Libkrun,
}

impl KernelDriver {
    /// Driver name used in the release archive.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Firecracker => "firecracker",
            Self::Libkrun => "libkrun",
        }
    }

    /// Name of this driver's pinned kernel in the operator release.
    #[must_use]
    pub fn release_name(self) -> &'static str {
        match self {
            Self::Firecracker => RELEASE_FIRECRACKER_KERNEL_NAME,
            Self::Libkrun => RELEASE_LIBKRUN_KERNEL_NAME,
        }
    }
}

/// Release manifest shared by the publisher and installer.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(from = "CatalogWire")]
pub struct Catalog {
    /// Catalog format version.
    pub version: u32,
    /// Stable tag of the matching operator release.
    pub release_tag: String,
    /// Guest filesystem archives.
    pub guests: Vec<GuestAsset>,
    /// Kernel archives.
    pub kernels: Vec<KernelAsset>,
    /// The exact target artifacts for each named service preset.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub presets: BTreeMap<preset::PresetTarget, Vec<preset::PresetEntry>>,
}

/// The catalog fields as they appear in a published document.
///
/// The presets accept both the version 4 flat list and the version 6 target map.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CatalogWire {
    version: u32,
    release_tag: String,
    guests: Vec<GuestAsset>,
    kernels: Vec<KernelAsset>,
    #[serde(default)]
    presets: PresetsWire,
}

/// The two published shapes of the `presets` field.
#[derive(Deserialize)]
#[serde(untagged)]
enum PresetsWire {
    /// The version 6 target map.
    Map(BTreeMap<preset::PresetTarget, Vec<PresetEntryWire>>),
    /// The version 4 flat list.
    Flat(Vec<PresetEntryWire>),
}

impl Default for PresetsWire {
    fn default() -> Self {
        Self::Map(BTreeMap::new())
    }
}

/// One preset entry in either published shape.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PresetEntryWire {
    base: String,
    arch: GuestArch,
    artifacts: PresetArtifactsWire,
    #[serde(default)]
    program: Option<preset::ProgramRecipe>,
}

impl From<PresetEntryWire> for preset::PresetEntry {
    fn from(entry: PresetEntryWire) -> Self {
        Self {
            base: entry.base,
            arch: entry.arch,
            artifacts: entry.artifacts.into(),
            program: entry.program,
        }
    }
}

/// The artifact keys of both the old and the current preset forms.
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum PresetArtifactsWire {
    /// A registry image that Docker can start.
    Docker { image: preset::PresetArtifact },
    /// A guest disk and its Firecracker kernel.
    Firecracker {
        disk: preset::PresetArtifact,
        kernel: preset::PresetArtifact,
        driver: KernelDriver,
    },
    /// A guest disk and its libkrun kernel.
    Libkrun {
        disk: preset::PresetArtifact,
        kernel: preset::PresetArtifact,
    },
    /// The current Worker form.
    #[serde(rename = "cloudflareworker")]
    CloudflareWorker {
        modules: preset::PresetArtifact,
        image: preset::PresetArtifact,
    },
    /// The current container form.
    #[serde(rename = "cloudflarecontainer")]
    CloudflareContainer { image: preset::PresetArtifact },
    /// The version 4 combined Cloudflare form.
    #[serde(rename = "cloudflare")]
    Cloudflare {
        #[serde(default)]
        modules: Option<preset::PresetArtifact>,
        image: preset::PresetArtifact,
    },
}

impl From<PresetArtifactsWire> for preset::PresetArtifacts {
    fn from(artifacts: PresetArtifactsWire) -> Self {
        match artifacts {
            PresetArtifactsWire::Docker { image } => Self::Docker { image },
            PresetArtifactsWire::Firecracker {
                disk,
                kernel,
                driver,
            } => Self::Firecracker {
                disk,
                kernel,
                driver,
            },
            PresetArtifactsWire::Libkrun { disk, kernel } => Self::Libkrun { disk, kernel },
            PresetArtifactsWire::CloudflareWorker { modules, image } => {
                Self::CloudflareWorker { modules, image }
            }
            PresetArtifactsWire::CloudflareContainer { image } => {
                Self::CloudflareContainer { image }
            }
            PresetArtifactsWire::Cloudflare {
                modules: Some(modules),
                image,
            } => Self::CloudflareWorker { modules, image },
            PresetArtifactsWire::Cloudflare {
                modules: None,
                image,
            } => Self::CloudflareContainer { image },
        }
    }
}

impl From<CatalogWire> for Catalog {
    fn from(wire: CatalogWire) -> Self {
        let (presets, flat) = match wire.presets {
            PresetsWire::Map(rows) => (
                rows.into_iter()
                    .map(|(target, entries)| {
                        (
                            target,
                            entries.into_iter().map(preset::PresetEntry::from).collect(),
                        )
                    })
                    .collect(),
                false,
            ),
            PresetsWire::Flat(entries) => {
                let mut rows: BTreeMap<preset::PresetTarget, Vec<preset::PresetEntry>> =
                    BTreeMap::new();
                for entry in entries {
                    let entry = preset::PresetEntry::from(entry);
                    rows.entry(entry.artifacts.platform())
                        .or_default()
                        .push(entry);
                }
                (rows, true)
            }
        };
        // Version 4 published the presets as a flat list. Reading that list
        // migrates it to the version 6 target map. The version gate in
        // `validate` still rejects a version 4 target map.
        let version = if flat && wire.version == 4 {
            NAMESPACED_CATALOG_VERSION
        } else {
            wire.version
        };
        Self {
            version,
            release_tag: wire.release_tag,
            guests: wire.guests,
            kernels: wire.kernels,
            presets,
        }
    }
}

/// A guest filesystem archive for one processor architecture.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuestAsset {
    /// Versioned first-party guest name. Version 1 catalogs omit this field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Guest architecture.
    pub arch: GuestArch,
    /// Archive file name.
    pub file: String,
    /// Lower-case SHA-256 digest of the archive.
    pub sha256: String,
}

/// A kernel archive for one driver and processor architecture.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KernelAsset {
    /// Versioned Linux kernel name. Version 1 catalogs omit this field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Virtual machine driver.
    pub driver: KernelDriver,
    /// Guest architecture.
    pub arch: GuestArch,
    /// Archive file name.
    pub file: String,
    /// Lower-case SHA-256 digest of the archive.
    pub sha256: String,
}

/// Construct the file name for a guest archive.
#[must_use]
pub fn guest_archive(tag: &str, arch: GuestArch) -> String {
    format!("linux-build-{tag}-{}.tar.gz", arch.as_str())
}

/// Construct the file name for a kernel archive.
#[must_use]
pub fn kernel_archive(tag: &str, driver: KernelDriver, arch: GuestArch) -> String {
    format!(
        "build-kernel-{tag}-{}-{}.tar.gz",
        driver.name(),
        arch.as_str()
    )
}

/// Check for a stable operator release tag.
#[must_use]
pub fn stable_tag(tag: &str) -> bool {
    tag.strip_prefix("agent_sandbox-v").is_some_and(|version| {
        let mut parts = version.split('.');
        parts
            .by_ref()
            .take(3)
            .filter(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
            .count()
            == 3
            && parts.next().is_none()
    })
}

/// Check a stable tag and an optional expected release tag.
///
/// # Errors
/// Returns an error for an invalid or different release tag.
pub fn validate_tag(tag: &str, expected: Option<&str>) -> Result<(), CatalogError> {
    if !stable_tag(tag) || expected.is_some_and(|release| release != tag) {
        return Err(CatalogError::InvalidTag);
    }
    Ok(())
}

impl Catalog {
    /// Check the version, tag, archive names, and digests.
    ///
    /// # Errors
    /// Returns an error for invalid metadata and duplicate archives.
    pub fn validate(&self, expected_tag: Option<&str>) -> Result<(), CatalogError> {
        validate_tag(&self.release_tag, expected_tag)?;
        if !matches!(
            self.version,
            1 | 2 | CATALOG_VERSION | NAMESPACED_CATALOG_VERSION
        ) {
            return Err(CatalogError::UnsupportedVersion);
        }
        if self.version < NAMESPACED_CATALOG_VERSION && !self.presets.is_empty() {
            return Err(CatalogError::InvalidPreset);
        }
        preset::validate_entries(&self.presets).map_err(|_| CatalogError::InvalidPreset)?;
        if self.version == NAMESPACED_CATALOG_VERSION {
            self.validate_agent_presets()?;
        }
        let mut files = HashSet::new();
        for entry in &self.guests {
            entry.logical_name(self.version)?;
            let expected = if self.version < CATALOG_VERSION {
                guest_archive(&self.release_tag, entry.arch)
            } else {
                let guest = RELEASE_GUESTS
                    .into_iter()
                    .find(|guest| entry.name.as_deref() == Some(guest.name()))
                    .ok_or(CatalogError::InvalidGuestName)?;
                guest.archive(&self.release_tag, entry.arch)
            };
            if entry.file != expected || !valid_digest(&entry.sha256) || !files.insert(&entry.file)
            {
                return Err(CatalogError::InvalidArchive);
            }
        }
        for entry in &self.kernels {
            entry.logical_name(self.version)?;
        }
        let kernels = self.kernels.iter().map(|asset| {
            (
                &asset.file,
                &asset.sha256,
                kernel_archive(&self.release_tag, asset.driver, asset.arch),
            )
        });
        for (file, digest, expected) in kernels {
            if file != &expected || !valid_digest(digest) || !files.insert(file) {
                return Err(CatalogError::InvalidArchive);
            }
        }
        Ok(())
    }

    /// Check that every release variant is present.
    ///
    /// # Errors
    /// Returns an error for invalid metadata or a missing archive.
    pub fn validate_complete(&self, expected_tag: &str) -> Result<(), CatalogError> {
        self.validate(Some(expected_tag))?;
        let guest_variants = if self.version < CATALOG_VERSION {
            1
        } else {
            RELEASE_GUESTS.len()
        };
        if self.guests.len() != GUEST_ARCHITECTURES.len() * guest_variants
            || self.kernels.len() != GUEST_ARCHITECTURES.len() * KERNEL_DRIVERS.len()
        {
            return Err(CatalogError::MissingArchive);
        }
        Ok(())
    }

    /// Version 6 always includes the agent preset for every native target and
    /// the Worker form. The container form is optional.
    fn validate_agent_presets(&self) -> Result<(), CatalogError> {
        if self.missing_agent_preset().is_some() {
            return Err(CatalogError::InvalidPreset);
        }
        Ok(())
    }

    /// Return the first supported target and architecture without the agent preset.
    ///
    /// A version 6 catalog must name the agent preset for every supported
    /// target. The container form is optional.
    #[must_use]
    pub fn missing_agent_preset(&self) -> Option<(preset::PresetTarget, GuestArch)> {
        for arch in GUEST_ARCHITECTURES {
            for target in [
                preset::PresetTarget::Docker,
                preset::PresetTarget::Firecracker,
                preset::PresetTarget::Libkrun,
                preset::PresetTarget::CloudflareWorker,
            ] {
                if !target.supports_arch(arch) {
                    continue;
                }
                if preset::resolve_preset(
                    self.presets_for(target),
                    preset::PresetReference::Preset(preset::AGENT_RPC_PRESET),
                    target,
                    arch,
                )
                .is_err()
                {
                    return Some((target, arch));
                }
            }
        }
        None
    }

    /// Return the presets for one target.
    #[must_use]
    pub fn presets_for(&self, target: preset::PresetTarget) -> &[preset::PresetEntry] {
        self.presets.get(&target).map_or(&[], Vec::as_slice)
    }
}

impl GuestAsset {
    /// Read the versioned image name, including the pinned guest in a version 1 release.
    ///
    /// # Errors
    /// Returns an error when the current format lacks a valid first-party name.
    pub fn logical_name(&self, version: u32) -> Result<ReleaseGuestName<'_>, CatalogError> {
        let name = self
            .name
            .as_deref()
            .or_else(|| (version == 1).then_some(RELEASE_GUEST_NAME));
        name.and_then(ReleaseGuestName::parse)
            .ok_or(CatalogError::InvalidGuestName)
    }
}

impl KernelAsset {
    /// Read the versioned kernel name, including the pinned kernel in a version 1 release.
    ///
    /// # Errors
    /// Returns an error when the current format lacks a valid first-party kernel name.
    pub fn logical_name(&self, version: u32) -> Result<ReleaseKernelName<'_>, CatalogError> {
        let name = self
            .name
            .as_deref()
            .or_else(|| (version == 1).then(|| self.driver.release_name()));
        name.and_then(ReleaseKernelName::parse)
            .ok_or(CatalogError::InvalidKernelName)
    }
}

/// Invalid release catalog metadata.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CatalogError {
    /// The operator release tag is invalid or does not match.
    InvalidTag,
    /// The catalog version is unsupported.
    UnsupportedVersion,
    /// An archive name or digest is invalid or duplicated.
    InvalidArchive,
    /// The catalog lacks a required release archive.
    MissingArchive,
    /// A versioned guest name is missing or invalid.
    InvalidGuestName,
    /// A versioned kernel name is missing or invalid.
    InvalidKernelName,
    /// A preset row is unsupported, incomplete, or conflicts with another row.
    InvalidPreset,
}

impl std::fmt::Display for CatalogError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidTag => "the catalog must match the operator release tag",
            Self::UnsupportedVersion => "unsupported catalog version",
            Self::InvalidArchive => "invalid or duplicate archive entry",
            Self::MissingArchive => "missing guest or kernel archive",
            Self::InvalidGuestName => "invalid or missing first-party guest name",
            Self::InvalidKernelName => "invalid or missing first-party kernel name",
            Self::InvalidPreset => "invalid, conflicting, or missing preset artifact",
        })
    }
}

impl std::error::Error for CatalogError {}

/// Check a lowercase SHA-256 digest.
#[must_use]
pub fn valid_digest(digest: &str) -> bool {
    digest.len() == 64
        && digest
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
