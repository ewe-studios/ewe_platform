//! Generate the staged catalog for a complete sandbox release.

use crate::{staging, CiEnvironment};
use clap::Args;
use foundation_sandbox_release::{
    kernel_archive,
    preset::{
        PresetArtifact, PresetArtifacts, PresetEntry, PresetTarget, AGENT_RPC_BASE,
        AGENT_RPC_WORKER_ARCHIVE,
    },
    validate_tag, Catalog, GuestAsset, KernelAsset, KernelDriver, CATALOG_FILE, CATALOG_SUMS,
    CATALOG_VERSION, GUEST_ARCHITECTURES, KERNEL_DRIVERS, NAMESPACED_CATALOG_VERSION,
    RELEASE_GUESTS,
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

/// Package one prepared Wrangler upload for a sandbox release.
#[derive(Args)]
struct WorkerArchive {
    #[arg(long, default_value = "dist")]
    dir: PathBuf,
    /// Prepared Wrangler `deploy --dry-run --outfile` upload.
    #[arg(long)]
    upload: PathBuf,
    /// Maximum prepared upload size in bytes. The default is the Wrangler artifact limit.
    #[arg(long, default_value_t = 128 * 1024 * 1024, value_parser = clap::value_parser!(u64).range(1..))]
    max_upload_bytes: u64,
}

/// Write the complete version 6 preset manifest for a sandbox release.
#[derive(Args)]
struct PresetManifest {
    #[arg(long)]
    tag: String,
    #[arg(long, default_value = "dist")]
    dir: PathBuf,
    /// Digest-pinned Docker image for the agent preset.
    #[arg(long)]
    docker_image: String,
    /// Digest-pinned Worker container image for the agent preset.
    #[arg(long)]
    worker_image: String,
    /// Producer manifest with the Firecracker and libkrun agent disks.
    #[arg(long)]
    native_manifest: Option<PathBuf>,
    /// Output path for the complete preset manifest.
    #[arg(long)]
    out: PathBuf,
    /// Maximum producer manifest size in bytes.
    #[arg(long, default_value_t = 64 * 1024, value_parser = clap::value_parser!(u64).range(1..))]
    max_manifest_bytes: u64,
}

pub(crate) fn register(set: &mut TaskSet) -> TaskResult {
    set.add(
        "sandbox-release-catalog",
        "Verify and catalog sandbox release assets",
        generate,
    )?;
    set.add(
        "sandbox-worker-archive",
        "Package a prepared Worker upload for the release",
        package_worker,
    )?;
    set.add(
        "sandbox-preset-manifest",
        "Write the complete version 6 preset manifest",
        write_preset_manifest,
    )?;
    set.expose("sandbox-release-catalog", &["sandbox-release-catalog"])?;
    set.expose("sandbox-worker-archive", &["sandbox-worker-archive"])?;
    set.expose("sandbox-preset-manifest", &["sandbox-preset-manifest"])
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

async fn package_worker(ctx: TaskContext, args: WorkerArchive) -> TaskResult {
    use foundation_deployment_cloudflare::deploy::wrangler::{
        verify_wrangler_output, WranglerOutputLimits,
    };
    let environment = ctx.require::<CiEnvironment>()?;
    let dir = environment.root.join(args.dir);
    let upload = environment.root.join(args.upload);
    let maximum = args.max_upload_bytes;
    if !fs::symlink_metadata(&upload).is_ok_and(|metadata| metadata.is_file()) {
        return Err(TaskError::operation(format!(
            "Missing prepared Worker upload {}",
            upload.display()
        )));
    }
    let limits = WranglerOutputLimits::default().with_max_artifact_bytes(maximum);
    let staging = tempfile::tempdir().map_err(TaskError::operation)?;
    verify_wrangler_output(&upload, staging.path(), limits)
        .await
        .map_err(|error| TaskError::operation(format!("Invalid Worker upload: {error}")))?;
    blocking::unblock(move || write_worker_release(&dir, &upload, maximum)).await
}

fn write_worker_release(dir: &Path, upload: &Path, maximum: u64) -> TaskResult {
    use foundation_sandbox_release::worker_archive::write_worker_archive;
    let stage = tempfile::tempdir_in(dir).map_err(TaskError::operation)?;
    let archive = stage.path().join(AGENT_RPC_WORKER_ARCHIVE);
    write_worker_archive(upload, &archive, maximum).map_err(TaskError::operation)?;
    let digest = staging::sha256(&archive).map_err(TaskError::operation)?;
    let checksum = format!("{AGENT_RPC_WORKER_ARCHIVE}.sha256");
    fs::write(
        stage.path().join(&checksum),
        format!("{digest}  {AGENT_RPC_WORKER_ARCHIVE}\n"),
    )
    .map_err(TaskError::operation)?;
    staging::publish(
        stage,
        dir,
        [AGENT_RPC_WORKER_ARCHIVE, checksum.as_str()].map(|name| (name, dir.join(name))),
        false,
    )?;
    Ok(())
}

async fn write_preset_manifest(ctx: TaskContext, args: PresetManifest) -> TaskResult {
    let environment = ctx.require::<CiEnvironment>()?;
    let dir = environment.root.join(args.dir);
    let out = environment.root.join(args.out);
    let native = args.native_manifest.map(|path| environment.root.join(path));
    let limit = args.max_manifest_bytes;
    let tag = args.tag;
    let (docker_image, worker_image) = (args.docker_image, args.worker_image);
    blocking::unblock(move || {
        build_preset_manifest(
            &dir,
            &tag,
            &docker_image,
            &worker_image,
            native.as_deref(),
            &out,
            limit,
        )
    })
    .await
}

fn build_preset_manifest(
    dir: &Path,
    tag: &str,
    docker_image: &str,
    worker_image: &str,
    native_manifest: Option<&Path>,
    out: &Path,
    maximum: u64,
) -> TaskResult {
    validate_tag(tag, None).map_err(TaskError::operation)?;
    let docker = pinned_preset_image(docker_image, "Docker")?;
    let worker = pinned_preset_image(worker_image, "Worker container")?;
    let worker_digest = worker_archive_checksum(dir)?;
    let native = match native_manifest {
        Some(path) => read_presets(path, maximum)?,
        None => Vec::new(),
    };
    let mut entries = native_preset_entries(dir, tag, &native)?;
    entries.extend(docker_preset_entries(&docker));
    entries.push(PresetEntry {
        base: AGENT_RPC_BASE.to_owned(),
        arch: foundation_sandbox_release::GuestArch::X86_64,
        artifacts: PresetArtifacts::CloudflareWorker {
            modules: PresetArtifact {
                location: AGENT_RPC_WORKER_ARCHIVE.to_owned(),
                sha256: worker_digest,
            },
            image: worker,
        },
        program: None,
    });
    let mut grouped: BTreeMap<PresetTarget, Vec<PresetEntry>> = BTreeMap::new();
    for entry in &entries {
        grouped
            .entry(entry.artifacts.platform())
            .or_default()
            .push(entry.clone());
    }
    let catalog = Catalog {
        version: NAMESPACED_CATALOG_VERSION,
        presets: grouped,
        release_tag: tag.to_owned(),
        guests: Vec::new(),
        kernels: Vec::new(),
    };
    if let Some((target, arch)) = catalog.missing_agent_preset() {
        return Err(TaskError::operation(format!(
            "the preset manifest lacks the agent_rpc preset for {target:?} on {}",
            arch.as_str()
        )));
    }
    catalog
        .validate(None)
        .map_err(|error| TaskError::operation(format!("Invalid preset manifest: {error}")))?;
    write_json(out, &entries)
}

fn native_preset_entries(
    dir: &Path,
    tag: &str,
    native: &[PresetEntry],
) -> Result<Vec<PresetEntry>, TaskError> {
    let mut entries = Vec::new();
    for arch in GUEST_ARCHITECTURES {
        for driver in KERNEL_DRIVERS {
            let target = match driver {
                KernelDriver::Firecracker => PresetTarget::Firecracker,
                KernelDriver::Libkrun => PresetTarget::Libkrun,
            };
            let entry = native
                .iter()
                .find(|entry| {
                    entry.artifacts.platform() == target
                        && entry.arch == arch
                        && entry.base == AGENT_RPC_BASE
                        && entry.program.is_none()
                })
                .ok_or_else(|| {
                    TaskError::operation(format!(
                        "the preset producer manifest lacks the agent_rpc {target:?} preset for {}",
                        arch.as_str()
                    ))
                })?;
            let disk = match &entry.artifacts {
                PresetArtifacts::Firecracker { disk, .. }
                | PresetArtifacts::Libkrun { disk, .. } => disk.clone(),
                _ => {
                    return Err(TaskError::operation(format!(
                        "the preset producer manifest has the wrong artifacts for {target:?} on {}",
                        arch.as_str()
                    )))
                }
            };
            let disk_digest = release_archive_checksum(dir, &disk.location)?;
            if disk_digest != disk.sha256 {
                return Err(TaskError::operation(format!(
                    "Preset disk digest differs from the verified archive {}",
                    disk.location
                )));
            }
            let kernel_file = kernel_archive(tag, driver, arch);
            let kernel_digest = release_archive_checksum(dir, &kernel_file)?;
            let kernel = PresetArtifact {
                location: kernel_file,
                sha256: kernel_digest,
            };
            let artifacts = match driver {
                KernelDriver::Firecracker => PresetArtifacts::Firecracker {
                    disk,
                    kernel,
                    driver,
                },
                KernelDriver::Libkrun => PresetArtifacts::Libkrun { disk, kernel },
            };
            entries.push(PresetEntry {
                base: AGENT_RPC_BASE.to_owned(),
                arch,
                artifacts,
                program: None,
            });
        }
    }
    Ok(entries)
}

fn docker_preset_entries(image: &PresetArtifact) -> Vec<PresetEntry> {
    GUEST_ARCHITECTURES
        .into_iter()
        .map(|arch| PresetEntry {
            base: AGENT_RPC_BASE.to_owned(),
            arch,
            artifacts: PresetArtifacts::Docker {
                image: image.clone(),
            },
            program: None,
        })
        .collect()
}

fn pinned_preset_image(reference: &str, kind: &str) -> Result<PresetArtifact, TaskError> {
    PresetArtifact::pinned_image(reference).map_err(|_| {
        TaskError::operation(format!(
            "the sandbox preset {kind} image must be a digest-pinned registry reference"
        ))
    })
}

fn worker_archive_checksum(dir: &Path) -> Result<String, TaskError> {
    if !dir.join(AGENT_RPC_WORKER_ARCHIVE).is_file() {
        return Err(TaskError::operation(format!(
            "Missing Worker archive {AGENT_RPC_WORKER_ARCHIVE}; run sandbox-worker-archive first"
        )));
    }
    recipe_checksum(dir, AGENT_RPC_WORKER_ARCHIVE)
}

fn release_archive_checksum(dir: &Path, name: &str) -> Result<String, TaskError> {
    if Path::new(name).file_name().and_then(|value| value.to_str()) != Some(name) {
        return Err(TaskError::operation(format!(
            "Invalid release archive name {name}"
        )));
    }
    recipe_checksum(dir, name)
}

fn write_json<T: serde::Serialize>(path: &Path, value: &T) -> TaskResult {
    let parent = path
        .parent()
        .ok_or_else(|| TaskError::operation("Missing preset manifest directory"))?;
    fs::create_dir_all(parent).map_err(TaskError::operation)?;
    let mut file = tempfile::NamedTempFile::new_in(parent).map_err(TaskError::operation)?;
    serde_json::to_writer_pretty(&mut file, value).map_err(TaskError::operation)?;
    file.write_all(b"\n").map_err(TaskError::operation)?;
    file.as_file().sync_all().map_err(TaskError::operation)?;
    file.persist(path)
        .map_err(|error| TaskError::operation(error.error))?;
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
    if !fs::symlink_metadata(&archive).is_ok_and(|metadata| metadata.is_file()) {
        return Err(TaskError::operation(format!(
            "Missing Worker archive {name}"
        )));
    }
    let (staging, source, output) = blocking::unblock(move || {
        let staging = tempfile::tempdir()?;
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
