//! Resolve a preset from the authenticated host and the verified install catalog.

use std::{path::Path, sync::Arc};

use foundation_context::Ctx;
use foundation_nativeapis::shared::vfs::{AsyncVfsFileSystem, SyncFs};
use foundation_sandbox_release::preset::{resolve_preset, PresetPlatform, PresetReference};

use crate::host_client::NamedHostError;
use crate::shared::{
    guest_deploy::WorkloadPreset, ids::DriverId, preset_startup::PresetStartup,
    rpc::messages::ProbeResponse,
};

use super::{archive, background, io_failure};

pub(super) async fn resolve<S: AsyncVfsFileSystem + 'static>(
    ctx: &Ctx,
    source: &Arc<S>,
    project: &Path,
    selector: &str,
    probe: &ProbeResponse,
) -> Result<WorkloadPreset, NamedHostError> {
    let arch = probe
        .guest_arch
        .ok_or_else(|| io_failure("the selected host did not report its guest architecture"))?;
    let platform = probe
        .reports
        .iter()
        .find_map(|report| {
            if !report.usable {
                return None;
            }
            match report.driver {
                DriverId::Docker => Some(PresetPlatform::Docker),
                DriverId::Firecracker => Some(PresetPlatform::Firecracker),
                DriverId::CloudflareContainer | DriverId::CloudflareWorker => {
                    Some(PresetPlatform::Cloudflare)
                }
                _ => None,
            }
        })
        .ok_or_else(|| io_failure("the host has no driver that supports preset deployments"))?;
    let reference = if selector.starts_with("ewe/") {
        PresetReference::Base(selector)
    } else {
        PresetReference::Preset(selector)
    };
    let catalog = catalog(ctx).await?;
    let entry = resolve_preset(&catalog.presets, reference, platform, arch)
        .map_err(|error| io_failure(format!("cannot resolve preset {selector}: {error:?}")))?
        .clone();
    if platform == PresetPlatform::Cloudflare {
        return Err(io_failure(
            "the selected project has no configured preset startup path",
        ));
    }
    let fs = Arc::clone(source);
    let project = project.to_path_buf();
    let bytes =
        background(move || archive::preset_manifest(&SyncFs::from_arc(fs), &project)).await?;
    let startup = PresetStartup::read(&bytes)?;
    Ok(WorkloadPreset { entry, startup })
}

#[cfg(all(unix, feature = "installer-runtime", feature = "images"))]
async fn catalog(ctx: &Ctx) -> Result<foundation_sandbox_release::Catalog, NamedHostError> {
    let host = crate::shared::host::SandboxHost::from_ctx(ctx)?;
    Ok(
        crate::native::artifacts::ArtifactStore::new(ctx.clone(), host.config.cache_dir.clone())
            .installed_release_catalog(option_env!("FOUNDATION_SANDBOX_RELEASE_TAG"))
            .await?,
    )
}

#[cfg(not(all(unix, feature = "installer-runtime", feature = "images")))]
async fn catalog(_ctx: &Ctx) -> Result<foundation_sandbox_release::Catalog, NamedHostError> {
    Err(io_failure("this operator has no preset catalog adapter"))
}
