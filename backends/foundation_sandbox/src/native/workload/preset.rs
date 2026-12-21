//! Resolve a preset from the authenticated host and the verified install catalog.

use std::{path::Path, sync::Arc};

use foundation_context::Ctx;
use foundation_nativeapis::shared::vfs::{AsyncVfsFileSystem, SyncFs};
use foundation_sandbox_release::preset::{
    resolve_preset, PresetReference, PresetResolutionError, PresetTarget,
};

use crate::host_client::NamedHostError;
use crate::shared::{
    guest_deploy::WorkloadPreset, ids::DriverId, preset_startup::PresetStartup,
    rpc::messages::ProbeResponse,
};

use super::{archive, background, io_failure};

/// The target that a reported host driver runs presets on.
#[must_use]
pub fn target_for_driver(driver: DriverId) -> Option<PresetTarget> {
    match driver {
        DriverId::Docker => Some(PresetTarget::Docker),
        DriverId::Firecracker => Some(PresetTarget::Firecracker),
        DriverId::Libkrun => Some(PresetTarget::Libkrun),
        DriverId::CloudflareWorker => Some(PresetTarget::CloudflareWorker),
        DriverId::CloudflareContainer => Some(PresetTarget::CloudflareContainer),
        _ => None,
    }
}

/// One resolved preset and the path that deploys it.
pub(super) enum PresetSelection {
    /// The native workload path uses the guest manifest and release images.
    Native(Box<WorkloadPreset>),
    /// The Cloudflare project path uses the Worker modules or a container image.
    Cloudflare(CloudflarePresetSelection),
}

/// A resolved Cloudflare preset. The deployment authority supplies credentials.
pub(super) struct CloudflarePresetSelection {
    /// The exact catalog entry for the selected form.
    #[cfg(feature = "deploy-cloudflare")]
    pub entry: Box<foundation_sandbox_release::preset::PresetEntry>,
    /// The target list that supplied the entry.
    #[cfg(feature = "deploy-cloudflare")]
    pub target: PresetTarget,
}

pub(super) async fn resolve<S: AsyncVfsFileSystem + 'static>(
    ctx: &Ctx,
    source: &Arc<S>,
    project: &Path,
    selector: &str,
    probe: &ProbeResponse,
) -> Result<PresetSelection, NamedHostError> {
    let arch = probe
        .guest_arch
        .ok_or_else(|| io_failure("the selected host did not report its guest architecture"))?;
    let reference = if selector.starts_with("ewe/") {
        PresetReference::Base(selector)
    } else {
        PresetReference::Preset(selector)
    };
    let catalog = catalog(ctx).await?;
    let mut selected = None;
    for report in probe.reports.iter().filter(|report| report.usable) {
        let Some(target) = target_for_driver(report.driver) else {
            continue;
        };
        match resolve_preset(catalog.presets_for(target), reference, target, arch) {
            Ok(entry) => {
                // Cloudflare targets never enter the native upload path.
                if target.is_cloudflare() {
                    return Ok(PresetSelection::Cloudflare(CloudflarePresetSelection {
                        #[cfg(feature = "deploy-cloudflare")]
                        entry: Box::new(entry.clone()),
                        #[cfg(feature = "deploy-cloudflare")]
                        target,
                    }));
                }
                selected = Some(entry);
                break;
            }
            Err(PresetResolutionError::Missing) => {}
            Err(error) => {
                return Err(io_failure(format!(
                    "cannot resolve preset {selector}: {error:?}"
                )));
            }
        }
    }
    let entry = selected
        .ok_or_else(|| {
            io_failure(format!(
                "the host has no available platform for preset {selector}"
            ))
        })?
        .clone();
    let fs = Arc::clone(source);
    let project = project.to_path_buf();
    let member = crate::shared::preset_startup::project_member(&entry).to_owned();
    let bytes =
        background(move || archive::preset_manifest(&SyncFs::from_arc(fs), &project, &member))
            .await?;
    let startup = PresetStartup::for_entry(&entry, &bytes)?;
    Ok(PresetSelection::Native(Box::new(WorkloadPreset {
        entry,
        startup,
    })))
}

#[cfg(all(unix, feature = "installer-runtime", feature = "images"))]
async fn catalog(ctx: &Ctx) -> Result<foundation_sandbox_release::Catalog, NamedHostError> {
    let embedded = crate::native::artifacts::release::embedded_catalog();
    Ok(
        crate::native::artifacts::ArtifactStore::for_host(ctx.clone())
            .await?
            .release_catalog(
                option_env!("FOUNDATION_SANDBOX_RELEASE_TAG"),
                embedded.as_deref(),
            )
            .await?,
    )
}

#[cfg(not(all(unix, feature = "installer-runtime", feature = "images")))]
fn catalog(
    _ctx: &Ctx,
) -> std::future::Ready<Result<foundation_sandbox_release::Catalog, NamedHostError>> {
    std::future::ready(Err(io_failure(
        "this operator has no preset catalog adapter",
    )))
}
