//! Inspect the installed release without downloading files or starting a guest.

use super::{check, Ctx, DriverId, HostReport};
use crate::native::{artifacts::ArtifactStore, driver_files::files, images::ImageStore};
use crate::shared::driver::HostCheck;
use crate::shared::{
    error::SandboxResult,
    release_catalog::{KernelDriver, RELEASE_GUEST_NAME},
    spec::{GuestArch, ImageRef},
};
use foundation_sandbox_release::preset::PresetArtifacts;
use std::collections::BTreeMap;

#[cfg(feature = "cli")]
pub(super) fn default_driver() -> Option<DriverId> {
    if cfg!(all(target_os = "linux", feature = "firecracker")) {
        Some(DriverId::Firecracker)
    } else if cfg!(all(
        target_os = "macos",
        target_arch = "aarch64",
        feature = "libkrun"
    )) {
        Some(DriverId::Libkrun)
    } else {
        None
    }
}

pub(super) async fn inspect(ctx: &Ctx, reports: &mut [HostReport], required: Option<DriverId>) {
    let mut disks = BTreeMap::new();
    for report in reports {
        let driver = match report.driver {
            DriverId::Firecracker if cfg!(all(target_os = "linux", feature = "firecracker")) => {
                KernelDriver::Firecracker
            }
            DriverId::Libkrun if cfg!(feature = "libkrun") => KernelDriver::Libkrun,
            _ => continue,
        };
        let result = inspect_assets(ctx, driver, report, &mut disks).await;
        let ok = match result {
            Ok(verified) => verified,
            Err(error) => {
                report.checks.push(check(
                    "release_catalog",
                    false,
                    format!("Run ewe_sandbox install. {}", error.current_context()),
                ));
                false
            }
        };
        if required == Some(report.driver) {
            report.usable &= ok;
        }
    }
}

async fn inspect_assets(
    ctx: &Ctx,
    driver: KernelDriver,
    report: &mut HostReport,
    disks: &mut BTreeMap<String, HostCheck>,
) -> SandboxResult<bool> {
    let images = ImageStore::open(ctx.clone()).await?;
    let fs = files(ctx)?;
    report.checks.push(match images.mkfs_path(&fs).await {
        Ok(path) => check("mkfs.ext4", true, path.display().to_string()),
        Err(error) => check(
            "mkfs.ext4",
            false,
            format!(
                "{} Only new disks need this formatter. Ask an administrator to install e2fsprogs.",
                error.current_context()
            ),
        ),
    });
    let store = ArtifactStore::for_host(ctx.clone()).await?;
    let (catalog, bytes) = store
        .installed_release_catalog_data(option_env!("FOUNDATION_SANDBOX_RELEASE_TAG"))
        .await?;
    if crate::native::artifacts::release::embedded_catalog()
        .is_some_and(|embedded| embedded != bytes)
    {
        report.checks.push(check(
            "release_catalog",
            false,
            "The catalog differs from the operator release. Run ewe_sandbox install.",
        ));
        return Ok(false);
    }
    report
        .checks
        .push(check("release_catalog", true, catalog.release_tag.as_str()));
    let arch = GuestArch::host();
    let mut found = false;
    let mut verified = true;
    for guest in catalog.guests.iter().filter(|guest| guest.arch == arch) {
        found = true;
        let name = guest.name.as_deref().unwrap_or(RELEASE_GUEST_NAME);
        let guest = verify_disk(&images, disks, name).await;
        verified &= guest.ok;
        report.checks.push(guest);
    }
    for preset in catalog
        .presets
        .values()
        .flatten()
        .filter(|p| p.arch == arch)
    {
        let target = match &preset.artifacts {
            PresetArtifacts::Firecracker { driver, .. } => *driver,
            PresetArtifacts::Libkrun { .. } => KernelDriver::Libkrun,
            _ => continue,
        };
        if target == driver {
            let guest = verify_disk(&images, disks, &preset.base).await;
            verified &= guest.ok;
            report.checks.push(guest);
        }
    }
    if !found {
        report.checks.push(check(
            "release_guest",
            false,
            "No matching guest. Run ewe_sandbox install.",
        ));
    }
    let kernel = verify_kernel(&store, &catalog, driver, arch).await;
    verified &= found && kernel.ok;
    report.checks.push(kernel);
    Ok(verified)
}

async fn verify_kernel(
    store: &ArtifactStore,
    catalog: &crate::shared::release_catalog::Catalog,
    driver: KernelDriver,
    arch: GuestArch,
) -> HostCheck {
    let Some(entry) = catalog
        .kernels
        .iter()
        .find(|k| k.arch == arch && k.driver == driver)
    else {
        return check(
            "release_kernel",
            false,
            "No matching kernel. Run ewe_sandbox install.",
        );
    };
    let name = entry
        .name
        .as_deref()
        .unwrap_or_else(|| driver.release_name());
    match store.named_kernel(name, driver, arch).await {
        Ok(Some(_)) => check("release_kernel", true, name),
        Ok(None) => check(
            "release_kernel",
            false,
            format!("Missing {name}. Run ewe_sandbox install."),
        ),
        Err(error) => check(
            "release_kernel",
            false,
            format!(
                "{name}. Run ewe_sandbox install. {}",
                error.current_context()
            ),
        ),
    }
}

async fn verify_disk(
    images: &ImageStore,
    disks: &mut BTreeMap<String, HostCheck>,
    name: &str,
) -> HostCheck {
    if let Some(record) = disks.get(name) {
        return record.clone();
    }
    let record = match images.verify(&ImageRef::Tag(name.to_owned())).await {
        Ok(()) => check("release_guest", true, name),
        Err(error) => check(
            "release_guest",
            false,
            format!(
                "{name}. Run ewe_sandbox install. {}",
                error.current_context()
            ),
        ),
    };
    disks.insert(name.to_owned(), record.clone());
    record
}
