//! Resolve a preset from the authenticated host and the verified install catalog.

use std::{path::Path, sync::Arc};

use foundation_context::Ctx;
use foundation_nativeapis::shared::vfs::{AsyncVfsFileSystem, SyncFs};
use foundation_sandbox_release::preset::{
    resolve_preset, PresetPlatform, PresetReference, PresetResolutionError,
};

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
    let reference = if selector.starts_with("ewe/") {
        PresetReference::Base(selector)
    } else {
        PresetReference::Preset(selector)
    };
    let catalog = catalog(ctx).await?;
    let mut selected = None;
    for report in probe.reports.iter().filter(|report| report.usable) {
        let platform = match report.driver {
            DriverId::Docker => PresetPlatform::Docker,
            DriverId::Firecracker => PresetPlatform::Firecracker,
            DriverId::CloudflareContainer | DriverId::CloudflareWorker => {
                PresetPlatform::Cloudflare
            }
            _ => continue,
        };
        match resolve_preset(catalog.presets_for(platform), reference, platform, arch) {
            Ok(entry) => {
                selected = Some(entry);
                break;
            }
            Err(PresetResolutionError::Missing) => {}
            Err(error) => {
                return Err(io_failure(format!(
                    "cannot resolve preset {selector}: {error:?}"
                )))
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
    if entry.artifacts.platform() == PresetPlatform::Cloudflare {
        return Err(io_failure(
            "use the Cloudflare project deployment path for this preset",
        ));
    }
    let fs = Arc::clone(source);
    let project = project.to_path_buf();
    let member = crate::shared::preset_startup::project_member(&entry).to_owned();
    let bytes =
        background(move || archive::preset_manifest(&SyncFs::from_arc(fs), &project, &member))
            .await?;
    let startup = PresetStartup::for_entry(&entry, &bytes)?;
    Ok(WorkloadPreset { entry, startup })
}

#[cfg(all(unix, feature = "installer-runtime", feature = "images"))]
async fn catalog(ctx: &Ctx) -> Result<foundation_sandbox_release::Catalog, NamedHostError> {
    let host = crate::shared::host::SandboxHost::from_ctx(ctx)?;
    let embedded = crate::native::artifacts::release::embedded_catalog();
    Ok(
        crate::native::artifacts::ArtifactStore::new(ctx.clone(), host.config.cache_dir.clone())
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
