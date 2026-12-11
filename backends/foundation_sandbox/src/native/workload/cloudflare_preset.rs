//! Map a resolved Cloudflare preset to the inputs of the project deployer.
//!
//! The release catalog selects the exact artifacts. The Cloudflare project
//! deployer applies them with the registered deployment authority. The native
//! workload archive is not part of this path.

use foundation_deployment_cloudflare::deploy::ContainerImage;
use foundation_sandbox_release::preset::{
    PresetArtifact, PresetArtifacts, PresetEntry, PresetTarget,
};

use crate::host_client::NamedHostError;

use super::io_failure;

/// The deployer inputs for one Cloudflare preset.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CloudflarePresetDeployment {
    /// The selected target form.
    pub target: PresetTarget,
    /// The Worker modules archive for the Worker form.
    pub modules: Option<PresetArtifact>,
    /// The container image that the deployer starts.
    pub image: PresetArtifact,
}

impl CloudflarePresetDeployment {
    /// Read the deployer inputs from a resolved catalog entry.
    ///
    /// # Errors
    /// Returns an error when the entry belongs to a native target.
    pub fn for_entry(entry: &PresetEntry) -> Result<Self, NamedHostError> {
        match &entry.artifacts {
            PresetArtifacts::CloudflareWorker { modules, image } => Ok(Self {
                target: PresetTarget::CloudflareWorker,
                modules: Some(modules.clone()),
                image: image.clone(),
            }),
            PresetArtifacts::CloudflareContainer { image } => Ok(Self {
                target: PresetTarget::CloudflareContainer,
                modules: None,
                image: image.clone(),
            }),
            _ => Err(io_failure(
                "the selected preset does not belong to a Cloudflare deployment",
            )),
        }
    }

    /// Return the registry image that the deployer receives.
    ///
    /// The catalog stores the repository and the exact digest.
    ///
    /// # Errors
    /// Returns an error when the target changed or the image has no repository.
    pub fn container_image(&self, target: PresetTarget) -> Result<ContainerImage, NamedHostError> {
        if self.target != target {
            return Err(io_failure("the preset target changed during deployment"));
        }
        let digest = format!("sha256:{}", self.image.sha256);
        let tag = self
            .image
            .location
            .split_once('@')
            .map(|(repository, _)| repository)
            .ok_or_else(|| io_failure("the preset image has no repository name"))?;
        Ok(ContainerImage::Registry {
            tag: tag.to_owned(),
            digest: Some(digest),
        })
    }

    /// The native workload archive is never used for a Cloudflare preset.
    #[must_use]
    pub const fn uses_native_archive(&self) -> bool {
        false
    }
}
