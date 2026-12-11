//! Map a resolved Cloudflare preset to the inputs of the project deployer.
//!
//! The release catalog selects the exact artifacts. The registered project
//! deployment task applies them with the project's deployment authority. The
//! native workload archive is not part of this path.

use foundation_deployment_cloudflare::deploy::{ContainerImage, DeploymentPlan};
use foundation_sandbox_release::preset::{
    PresetArtifact, PresetArtifacts, PresetEntry, PresetTarget,
};

use crate::host_client::NamedHostError;
use crate::shared::error::SandboxError;

fn io_failure(error: impl std::fmt::Display) -> NamedHostError {
    NamedHostError::Sandbox(SandboxError::Io {
        op: "prepare the Cloudflare preset deployment".to_owned(),
        message: error.to_string(),
    })
}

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

    /// Apply the pinned image to the one container of a project plan.
    ///
    /// The project plan keeps its bindings, migrations, routes and secret
    /// references. The preset replaces only the container image.
    ///
    /// # Errors
    /// Returns an error when the target changed, the image has no repository,
    /// or the plan does not name exactly one container.
    pub fn apply_image(
        &self,
        plan: &mut DeploymentPlan,
        target: PresetTarget,
    ) -> Result<(), NamedHostError> {
        let image = self.container_image(target)?;
        let [container] = plan.containers.as_mut_slice() else {
            return Err(io_failure(
                "the project plan must name exactly one container for a preset",
            ));
        };
        container.image = image;
        Ok(())
    }
}
