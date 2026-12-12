//! Generate the staged catalog for a complete sandbox release.

use crate::{staging, CiEnvironment};
use clap::Args;
use foundation_sandbox_release::{
    kernel_archive,
    preset::{PresetEntry, PresetTarget},
    validate_tag, Catalog, GuestAsset, KernelAsset, CATALOG_FILE, CATALOG_SUMS, CATALOG_VERSION,
    GUEST_ARCHITECTURES, KERNEL_DRIVERS, NAMESPACED_CATALOG_VERSION, RELEASE_GUESTS,
};
use foundation_tasks::{TaskContext, TaskError, TaskResult, TaskSet};
use std::{
    collections::BTreeMap,
    fs,
    io::{BufWriter, Read, Write},
    path::{Path, PathBuf},
};

#[derive(Args)]
struct Generate {
    #[arg(long)]
    tag: String,
    #[arg(long, default_value = "dist")]
    dir: PathBuf,
    /// File with the prepared platform records for the service presets.
    #[arg(long)]
    preset_manifest: Option<PathBuf>,
    /// Maximum preset manifest size in bytes. Default is the usual request header budget.
    #[arg(long, default_value_t = 64 * 1024, value_parser = clap::value_parser!(u64).range(1..))]
    max_preset_manifest_bytes: u64,
}

pub(crate) fn register(set: &mut TaskSet) -> TaskResult {
    set.add(
        "sandbox-release-catalog",
        "Verify and catalog sandbox release assets",
        generate,
    )?;
    set.expose("sandbox-release-catalog", &["sandbox-release-catalog"])
}

async fn generate(ctx: TaskContext, args: Generate) -> TaskResult {
    let environment = ctx.require::<CiEnvironment>()?;
    let dir = environment.root.join(args.dir);
    let manifest = args.preset_manifest.map(|path| environment.root.join(path));
    let limit = args.max_preset_manifest_bytes;
    let presets =
        blocking::unblock(move || manifest.map(|file| read_presets(&file, limit)).transpose())
            .await?;
    generate_catalog_with_presets(&dir, &args.tag, presets).await?;
    Ok(())
}

/// Verify all recipe assets and write the catalog and its checksum to the staging directory.
///
/// # Errors
/// Returns an error for an invalid release tag, an absent or corrupt asset, or a write failure.
pub async fn generate_catalog(dir: &Path, tag: &str) -> Result<Catalog, TaskError> {
    generate_catalog_with_presets(dir, tag, None).await
}

/// Write a catalog that includes the exact staged service preset archives.
/// # Errors
/// Returns an error for invalid metadata, absent or corrupt archives, or write failures.
pub async fn generate_catalog_with_presets(
    dir: &Path,
    tag: &str,
    presets: Option<Vec<PresetEntry>>,
) -> Result<Catalog, TaskError> {
    validate_tag(tag, None).map_err(TaskError::operation)?;
    if let Some(entries) = &presets {
        for entry in entries {
            if let foundation_sandbox_release::preset::PresetArtifacts::CloudflareWorker {
                modules,
                ..
            } = &entry.artifacts
            {
                verify_worker_archive(dir, modules).await?;
            }
        }
    }
    let dir = dir.to_owned();
    let tag = tag.to_owned();
    blocking::unblock(move || write_catalog(&dir, tag, presets)).await
}

async fn verify_worker_archive(
    directory: &Path,
    artifact: &foundation_sandbox_release::preset::PresetArtifact,
) -> TaskResult {
    use foundation_deployment_cloudflare::deploy::wrangler::{
        verify_wrangler_output, WranglerOutputLimits,
    };
    use foundation_sandbox_release::worker_archive::extract_worker_upload;
    let name = &artifact.location;
    if Path::new(name).file_name().and_then(|p| p.to_str()) != Some(name.as_str()) {
        return Err(TaskError::operation("invalid Worker archive name"));
    }
    let archive = directory.join(name);
    let (staging, source, output) = blocking::unblock(move || {
        let staging = tempfile::tempdir()?;
        if !std::fs::symlink_metadata(&archive)?.is_file() {
            return Err(std::io::Error::other(
                "expected a regular Worker archive file",
            ));
        }
        let source = std::fs::File::open(archive)?;
        let output = std::fs::File::create(staging.path().join("upload"))?;
        Ok::<_, std::io::Error>((staging, source, output))
    })
    .await
    .map_err(TaskError::operation)?;
    let limits = WranglerOutputLimits::default();
    extract_worker_upload(
        source,
        output,
        limits.max_artifact_bytes,
        artifact.sha256.clone(),
    )
    .await
    .map_err(TaskError::operation)?;
    verify_wrangler_output(&staging.path().join("upload"), staging.path(), limits)
        .await
        .map_err(TaskError::operation)?;
    Ok(())
}

fn read_presets(path: &Path, limit: u64) -> Result<Vec<PresetEntry>, TaskError> {
    let mut file = fs::File::open(path).map_err(TaskError::operation)?;
    let mut data = Vec::new();
    Read::by_ref(&mut file)
        .take(limit.saturating_add(1))
        .read_to_end(&mut data)
        .map_err(TaskError::operation)?;
    if data.len() as u64 > limit {
        return Err(TaskError::operation(
            "preset catalog metadata exceeds the release catalog limit",
        ));
    }
    serde_json::from_slice(&data).map_err(TaskError::operation)
}

fn write_catalog(
    dir: &Path,
    tag: String,
    presets: Option<Vec<PresetEntry>>,
) -> Result<Catalog, TaskError> {
    let mut guests = Vec::new();
    for guest in RELEASE_GUESTS {
        for arch in GUEST_ARCHITECTURES {
            let file = guest.archive(&tag, arch);
            let sha256 = recipe_checksum(dir, &file)?;
            guests.push(GuestAsset {
                name: Some(guest.name().to_owned()),
                arch,
                file,
                sha256,
            });
        }
    }
    let mut kernels = Vec::new();
    for driver in KERNEL_DRIVERS {
        for arch in GUEST_ARCHITECTURES {
            let file = kernel_archive(&tag, driver, arch);
            let sha256 = recipe_checksum(dir, &file)?;
            kernels.push(KernelAsset {
                name: Some(driver.release_name().to_owned()),
                driver,
                arch,
                file,
                sha256,
            });
        }
    }
    let version = if presets.is_some() {
        NAMESPACED_CATALOG_VERSION
    } else {
        CATALOG_VERSION
    };
    let mut grouped: BTreeMap<PresetTarget, Vec<PresetEntry>> = BTreeMap::new();
    for entry in presets.unwrap_or_default() {
        grouped
            .entry(entry.artifacts.platform())
            .or_default()
            .push(entry);
    }
    let catalog = Catalog {
        version,
        presets: grouped,
        release_tag: tag,
        guests,
        kernels,
    };
    // A version 6 catalog always names the agent preset. A legacy catalog
    // without presets keeps the version 3 form.
    let missing_agent = if catalog.version == NAMESPACED_CATALOG_VERSION {
        catalog.missing_agent_preset()
    } else {
        None
    };
    if let Some((target, arch)) = missing_agent {
        return Err(TaskError::operation(format!(
            "the preset manifest lacks the agent_rpc preset for {target:?} on {}",
            arch.as_str()
        )));
    }
    catalog
        .validate_complete(&catalog.release_tag)
        .map_err(TaskError::operation)?;
    verify_preset_archives(dir, &catalog.presets)?;
    let stage = tempfile::tempdir_in(dir).map_err(TaskError::operation)?;
    let path = stage.path().join(CATALOG_FILE);
    let mut output = BufWriter::new(fs::File::create(&path).map_err(TaskError::operation)?);
    serde_json::to_writer_pretty(&mut output, &catalog).map_err(TaskError::operation)?;
    output.write_all(b"\n").map_err(TaskError::operation)?;
    output.flush().map_err(TaskError::operation)?;
    drop(output);
    let digest = staging::sha256(&path).map_err(TaskError::operation)?;
    fs::write(
        stage.path().join(CATALOG_SUMS),
        format!("{digest}  {CATALOG_FILE}\n"),
    )
    .map_err(TaskError::operation)?;
    staging::publish(
        stage,
        dir,
        [CATALOG_FILE, CATALOG_SUMS].map(|name| (name, dir.join(name))),
        false,
    )?;
    Ok(catalog)
}

fn recipe_checksum(dir: &Path, name: &str) -> Result<String, TaskError> {
    let archive = dir.join(name);
    let sidecar = dir.join(format!("{name}.sha256"));
    for path in [&archive, &sidecar] {
        if !fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_file()) {
            return Err(TaskError::operation(format!(
                "Missing or invalid sandbox release file {}",
                path.display()
            )));
        }
    }
    let digest = staging::sha256(&archive).map_err(TaskError::operation)?;
    let expected = format!("{digest}  {name}\n");
    let mut checksum = Vec::new();
    fs::File::open(sidecar)
        .map_err(TaskError::operation)?
        .take(expected.len() as u64 + 1)
        .read_to_end(&mut checksum)
        .map_err(TaskError::operation)?;
    if checksum != expected.as_bytes() {
        return Err(TaskError::operation(format!("Invalid checksum for {name}")));
    }
    Ok(digest)
}

fn verify_preset_archives(
    dir: &Path,
    presets: &BTreeMap<PresetTarget, Vec<PresetEntry>>,
) -> TaskResult {
    for entry in presets.values().flatten() {
        for archive in entry.artifacts.release_archives() {
            let digest = recipe_checksum(dir, &archive.location)?;
            if digest != archive.sha256 {
                return Err(TaskError::operation(format!(
                    "Preset digest differs from the verified archive {}",
                    archive.location
                )));
            }
        }
    }
    Ok(())
}
