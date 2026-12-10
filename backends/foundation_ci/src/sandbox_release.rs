//! Generate the staged catalog for a complete sandbox release.

use crate::{CiEnvironment, staging};
use clap::Args;
use foundation_sandbox_release::{
    CATALOG_FILE, CATALOG_SUMS, CATALOG_VERSION, Catalog, GUEST_ARCHITECTURES, GuestAsset,
    KERNEL_DRIVERS, KernelAsset, RELEASE_GUESTS, kernel_archive, validate_tag,
};
use foundation_tasks::{TaskContext, TaskError, TaskResult, TaskSet};
use std::{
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
    let dir = ctx.require::<CiEnvironment>()?.root.join(args.dir);
    generate_catalog(&dir, &args.tag).await?;
    Ok(())
}

/// Verify all recipe assets and write the catalog and its checksum to the staging directory.
///
/// # Errors
/// Returns an error for an invalid release tag, an absent or corrupt asset, or a write failure.
pub async fn generate_catalog(dir: &Path, tag: &str) -> Result<Catalog, TaskError> {
    validate_tag(tag, None).map_err(TaskError::operation)?;
    let dir = dir.to_owned();
    let tag = tag.to_owned();
    blocking::unblock(move || write_catalog(&dir, tag)).await
}

fn write_catalog(dir: &Path, tag: String) -> Result<Catalog, TaskError> {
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
    let catalog = Catalog {
        version: CATALOG_VERSION,
        release_tag: tag,
        guests,
        kernels,
    };
    catalog
        .validate_complete(&catalog.release_tag)
        .map_err(TaskError::operation)?;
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
