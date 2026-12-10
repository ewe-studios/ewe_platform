//! Prepare the pinned Firecracker source for the linked Linux product.

use crate::{CiEnvironment, staging};
use foundation_tasks::{TaskContext, TaskError, TaskResult, TaskSet};
use serde::Deserialize;
use std::{fs, path::Path, process::Command};

const UPSTREAM: &str = "infrastructure/firecracker";
const PRODUCT: &str = "infrastructure/sandbox_firecracker_host";
const PIN: &str = "backends/foundation_sandbox/specs/firecracker-release.toml";
const EVENT_SOURCE: &str = "vmm-sys-util-0.15.0";
const MONITOR_PATCH: &str = "01-linked-monitor.patch";
const EVENT_PATCH: &str = "02-event-wait.patch";
const JOIN_PATCH: &str = "03-monitor-join.patch";

#[derive(clap::Args)]
struct Prepare {}

#[derive(Deserialize)]
struct Pin {
    #[serde(rename = "firecracker_commit")]
    commit: String,
    #[serde(rename = "firecracker_swagger_sha256")]
    swagger_sha256: String,
    #[serde(rename = "firecracker_upstream_lock_sha256")]
    upstream_lock_sha256: String,
    #[serde(rename = "firecracker_x86_64_seccomp_sha256")]
    x86_64_seccomp_sha256: String,
    #[serde(rename = "firecracker_aarch64_seccomp_sha256")]
    aarch64_seccomp_sha256: String,
}

#[derive(Deserialize)]
struct Lock {
    package: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    version: String,
    checksum: Option<String>,
}

pub(crate) fn register(set: &mut TaskSet) -> TaskResult {
    let name = "sandbox-prepare-firecracker";
    set.add(
        name,
        "Prepare the pinned linked Firecracker source",
        prepare,
    )?;
    set.expose(name, &[name])
}

async fn prepare(ctx: TaskContext, _args: Prepare) -> TaskResult {
    let root = ctx.require::<CiEnvironment>()?.root.clone();
    blocking::unblock(move || prepare_source(&root)).await
}

fn prepare_source(root: &Path) -> TaskResult {
    let pin: Pin = read_toml(&root.join(PIN))?;
    let upstream = root.join(UPSTREAM);
    let product = root.join(PRODUCT);
    let patches = product.join("patches");
    let output = product.join("source");
    let stamp = format!(
        "{}\n{}\n{}\n{}\n",
        pin.commit,
        sha256(&patches.join(MONITOR_PATCH))?,
        sha256(&patches.join(EVENT_PATCH))?,
        sha256(&patches.join(JOIN_PATCH))?,
    );
    if output.exists() {
        if fs::read_to_string(output.join(".ewe-prepared"))
            .as_deref()
            .ok()
            == Some(&stamp)
        {
            verify_upstream(&output.join("firecracker"), &pin)?;
            return Ok(());
        }
        return Err(TaskError::operation(format!(
            "Move the previous generated Firecracker source aside before preparing {}",
            output.display(),
        )));
    }

    ensure_checkout(root, &upstream, &pin.commit)?;
    let temporary = tempfile::Builder::new()
        .prefix("prepare-")
        .tempdir_in(product)
        .map_err(TaskError::operation)?;
    let stage = temporary.path().join("source");
    let monitor = stage.join("firecracker");
    fs::create_dir_all(&monitor).map_err(TaskError::operation)?;
    let archive = temporary.path().join("firecracker.tar");
    run(Command::new("git")
        .current_dir(&upstream)
        .args(["archive", "--output"])
        .arg(&archive)
        .arg(&pin.commit))?;
    let input = fs::File::open(archive).map_err(TaskError::operation)?;
    tar::Archive::new(input)
        .unpack(&monitor)
        .map_err(TaskError::operation)?;
    verify_upstream(&monitor, &pin)?;
    prepare_events(temporary.path(), &stage, &monitor)?;
    apply_patch(&monitor, &patches.join(MONITOR_PATCH))?;
    apply_patch(&stage.join(EVENT_SOURCE), &patches.join(EVENT_PATCH))?;
    apply_patch(&monitor, &patches.join(JOIN_PATCH))?;
    fs::write(stage.join(".ewe-prepared"), stamp).map_err(TaskError::operation)?;
    fs::rename(stage, output).map_err(TaskError::operation)
}

fn ensure_checkout(root: &Path, upstream: &Path, revision: &str) -> TaskResult {
    if !upstream.join(".git").exists() {
        run(Command::new("git").current_dir(root).args([
            "-c",
            "submodule.infrastructure/firecracker.url=https://github.com/firecracker-microvm/firecracker.git",
            "submodule",
            "update",
            "--init",
            "--depth",
            "1",
            "--",
            UPSTREAM,
        ]))?;
    }
    let head = Command::new("git")
        .current_dir(upstream)
        .args(["rev-parse", "HEAD"])
        .output()
        .map_err(TaskError::operation)?;
    if head.status.success() && String::from_utf8_lossy(&head.stdout).trim() == revision {
        return Ok(());
    }
    Err(TaskError::operation(format!(
        "Firecracker checkout must select {revision}. Run git submodule update -- {UPSTREAM}."
    )))
}

fn verify_upstream(monitor: &Path, pin: &Pin) -> TaskResult {
    let policies = monitor.join("resources/seccomp");
    for (file, digest) in [
        (monitor.join("Cargo.lock"), &pin.upstream_lock_sha256),
        (
            monitor.join("src/firecracker/swagger/firecracker.yaml"),
            &pin.swagger_sha256,
        ),
        (
            policies.join("x86_64-unknown-linux-musl.json"),
            &pin.x86_64_seccomp_sha256,
        ),
        (
            policies.join("aarch64-unknown-linux-musl.json"),
            &pin.aarch64_seccomp_sha256,
        ),
    ] {
        verify_digest(&file, digest)?;
    }
    Ok(())
}

fn prepare_events(temporary: &Path, stage: &Path, monitor: &Path) -> TaskResult {
    let lock: Lock = read_toml(&monitor.join("Cargo.lock"))?;
    let checksum = lock
        .package
        .into_iter()
        .find(|package| package.name == "vmm-sys-util" && package.version == "0.15.0")
        .and_then(|package| package.checksum)
        .ok_or_else(|| {
            TaskError::operation("Review the Firecracker event patch for the new dependency")
        })?;
    let archive = temporary.join(format!("{EVENT_SOURCE}.crate"));
    run(Command::new("curl")
        .args([
            "--fail",
            "--silent",
            "--show-error",
            "--location",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
        ])
        .arg(format!(
            "https://static.crates.io/crates/vmm-sys-util/{EVENT_SOURCE}.crate"
        ))
        .arg("--output")
        .arg(&archive))?;
    verify_digest(&archive, &checksum)?;
    let input = fs::File::open(archive).map_err(TaskError::operation)?;
    tar::Archive::new(flate2::read::GzDecoder::new(input))
        .unpack(stage)
        .map_err(TaskError::operation)
}

fn apply_patch(directory: &Path, patch: &Path) -> TaskResult {
    run(Command::new("patch")
        .current_dir(directory)
        .args(["--batch", "--forward", "--fuzz=0", "-p1", "-i"])
        .arg(patch))
}

fn read_toml<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, TaskError> {
    let contents = fs::read_to_string(path).map_err(TaskError::operation)?;
    toml::from_str(&contents).map_err(TaskError::operation)
}

fn sha256(path: &Path) -> Result<String, TaskError> {
    staging::sha256(path).map_err(TaskError::operation)
}

fn verify_digest(path: &Path, expected: &str) -> TaskResult {
    if sha256(path)? == expected {
        return Ok(());
    }
    Err(TaskError::operation(format!(
        "Firecracker source digest differs for {}",
        path.display(),
    )))
}

fn run(command: &mut Command) -> TaskResult {
    let status = command.status().map_err(TaskError::operation)?;
    if status.success() {
        return Ok(());
    }
    Err(TaskError::operation(format!(
        "Firecracker source preparation command failed with {status}: {command:?}"
    )))
}
