//! Validate release archives and attach them to the release for an existing tag.
use crate::{CiEnvironment, workspace::capture};
use clap::Args;
use foundation_tasks::{ProcessCommand, TaskContext, TaskError, TaskResult, TaskSet};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
};

#[derive(Args)]
struct Attach {
    #[arg(long)]
    tag: String,
    #[arg(long)]
    repo: Option<String>,
    #[arg(long, default_value = "dist")]
    dir: PathBuf,
    /// Publish a stable sandbox release after verifying every uploaded asset.
    #[arg(long)]
    publish_sandbox: bool,
}

pub(super) fn register(set: &mut TaskSet) -> TaskResult {
    set.add(
        "attach-binaries",
        "Verify and upload release binaries",
        attach,
    )?;
    set.expose("attach-binaries", &["attach-binaries"])
}

const SANDBOX_CATALOG: &str = "sandbox-release-catalog.json";
const GUEST_ARCHITECTURES: [&str; 2] = ["x86_64", "aarch64"];
const KERNEL_DRIVERS: [&str; 2] = ["firecracker", "libkrun"];

fn guest_archive(tag: &str, arch: &str) -> String {
    format!("linux-build-{tag}-{arch}.tar.gz")
}

fn kernel_archive(tag: &str, driver: &str, arch: &str) -> String {
    format!("build-kernel-{tag}-{driver}-{arch}.tar.gz")
}

fn release_files(dir: &Path, tag: &str, publish_sandbox: bool) -> Result<Vec<PathBuf>, TaskError> {
    let sandbox = stable_sandbox_tag(tag);
    let slave_names = ["x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl"]
        .map(|target| format!("agent-sandbox-slave-{tag}-{target}"));
    let hosts = [
        "aarch64-apple-darwin",
        "aarch64-unknown-linux-gnu",
        "x86_64-pc-windows-msvc",
        "x86_64-unknown-linux-gnu",
    ]
    .map(|target| format!("agent_sandbox-{tag}-{target}.tar.gz"));
    let guest_archives = GUEST_ARCHITECTURES.map(|arch| guest_archive(tag, arch));
    let kernel_archives = KERNEL_DRIVERS
        .map(|driver| GUEST_ARCHITECTURES.map(|arch| kernel_archive(tag, driver, arch)));
    let stable_assets = hosts
        .iter()
        .chain(guest_archives.iter())
        .chain(kernel_archives.iter().flatten())
        .map(String::as_str)
        .chain(["install-release.sh", SANDBOX_CATALOG]);
    let mut archives = BTreeMap::<String, (Option<PathBuf>, Option<PathBuf>)>::new();
    for item in fs::read_dir(dir).map_err(TaskError::operation)? {
        let item = item.map_err(TaskError::operation)?;
        let kind = item.file_type().map_err(TaskError::operation)?;
        if kind.is_dir() {
            continue;
        }
        let name = item
            .file_name()
            .into_string()
            .map_err(|_| TaskError::operation("Invalid release filename"))?;
        if !kind.is_file() {
            return Err(TaskError::operation(format!(
                "Expected a regular release file: {name}"
            )));
        }
        let asset = name.strip_suffix(".sha256");
        let binary = asset.unwrap_or(&name);
        let matches_slave = sandbox && slave_names.iter().any(|slave| slave == binary);
        let allowed = if publish_sandbox {
            matches_slave || stable_assets.clone().any(|asset| asset == binary)
        } else {
            matches_slave || binary.ends_with(".tar.gz")
        };
        if !allowed {
            return Err(TaskError::operation(format!(
                "Unexpected release asset {name}"
            )));
        }
        let entry = archives.entry(binary.to_owned()).or_default();
        if asset.is_some() {
            entry.1 = Some(item.path());
        } else {
            entry.0 = Some(item.path());
        }
    }
    if sandbox {
        for slave in slave_names {
            if !archives.contains_key(&slave) {
                return Err(TaskError::operation(format!(
                    "Missing release asset {slave}"
                )));
            }
        }
    }
    if publish_sandbox {
        for name in stable_assets {
            if !archives.contains_key(name) {
                return Err(TaskError::operation(format!(
                    "Missing release asset {name}"
                )));
            }
        }
    }
    if archives.is_empty() {
        return Err(TaskError::operation("Missing release binaries"));
    }
    let mut files = Vec::new();
    let mut digests = BTreeMap::new();
    for (name, pair) in archives {
        let (Some(archive), Some(checksum)) = pair else {
            return Err(TaskError::operation(format!(
                "Missing binary or checksum for {name}"
            )));
        };
        let digest = verify_checksum(&name, &archive, &checksum)?;
        digests.insert(name, digest);
        files.extend([archive, checksum]);
    }
    if publish_sandbox {
        verify_sandbox_catalog(dir, tag, &digests)?;
    }
    Ok(files)
}

fn verify_checksum(name: &str, archive: &Path, checksum: &Path) -> Result<String, TaskError> {
    let mut lines = BufReader::new(fs::File::open(checksum).map_err(TaskError::operation)?).lines();
    let line = lines
        .next()
        .transpose()
        .map_err(TaskError::operation)?
        .ok_or_else(|| TaskError::operation("Empty release checksum"))?;
    let (hash, path) = line
        .split_once("  ")
        .ok_or_else(|| TaskError::operation("Invalid release checksum record"))?;
    if Path::new(path).file_name() != archive.file_name()
        || lines
            .next()
            .transpose()
            .map_err(TaskError::operation)?
            .is_some()
        || crate::staging::sha256(archive).map_err(TaskError::operation)? != hash
    {
        return Err(TaskError::operation(format!("Invalid checksum for {name}")));
    }
    Ok(hash.to_owned())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SandboxCatalog {
    version: u32,
    release_tag: String,
    guests: Vec<CatalogGuest>,
    kernels: Vec<CatalogKernel>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CatalogGuest {
    arch: String,
    file: String,
    sha256: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CatalogKernel {
    driver: String,
    arch: String,
    file: String,
    sha256: String,
}

fn verify_sandbox_catalog(dir: &Path, tag: &str, digests: &BTreeMap<String, String>) -> TaskResult {
    let file = fs::File::open(dir.join(SANDBOX_CATALOG)).map_err(TaskError::operation)?;
    let catalog: SandboxCatalog =
        serde_json::from_reader(BufReader::new(file)).map_err(TaskError::operation)?;
    if catalog.version != 1 || catalog.release_tag != tag {
        return Err(TaskError::operation(
            "The catalog does not identify this sandbox release",
        ));
    }
    let mut expected = GUEST_ARCHITECTURES
        .into_iter()
        .map(|arch| guest_archive(tag, arch))
        .chain(KERNEL_DRIVERS.into_iter().flat_map(|driver| {
            GUEST_ARCHITECTURES
                .into_iter()
                .map(move |arch| kernel_archive(tag, driver, arch))
        }))
        .collect::<std::collections::BTreeSet<_>>();
    let guests = catalog
        .guests
        .iter()
        .map(|asset| (&asset.file, &asset.sha256, guest_archive(tag, &asset.arch)));
    let kernels = catalog.kernels.iter().map(|asset| {
        (
            &asset.file,
            &asset.sha256,
            kernel_archive(tag, &asset.driver, &asset.arch),
        )
    });
    for (file, digest, name) in guests.chain(kernels) {
        if file != &name || !expected.remove(file) || digests.get(file) != Some(digest) {
            return Err(TaskError::operation(format!(
                "Invalid sandbox catalog entry {file}"
            )));
        }
    }
    if let Some(file) = expected.first() {
        return Err(TaskError::operation(format!(
            "Missing sandbox catalog entry {file}"
        )));
    }
    Ok(())
}

#[derive(Deserialize)]
struct Response {
    data: Data,
}
#[derive(Deserialize)]
struct Data {
    repository: Repository,
}
#[derive(Deserialize)]
struct Repository {
    release: Option<Release>,
}
#[derive(Deserialize)]
struct Release {
    #[serde(rename = "tagName")]
    tag: String,
}

async fn present(ctx: &TaskContext, repo: &str, tag: &str) -> Result<bool, TaskError> {
    let (owner, name) = repo
        .split_once('/')
        .filter(|(o, n)| !o.is_empty() && !n.is_empty() && !n.contains('/'))
        .ok_or_else(|| TaskError::operation("Expected owner/repository"))?;
    let query = "query($owner:String!,$name:String!,$tag:String!){repository(owner:$owner,name:$name){release(tagName:$tag){tagName}}}";
    let command = ProcessCommand::new("gh")
        .args(["api", "graphql", "-f"])
        .arg(format!("query={query}"))
        .arg("-f")
        .arg(format!("owner={owner}"))
        .arg("-f")
        .arg(format!("name={name}"))
        .arg("-f")
        .arg(format!("tag={tag}"));
    let result: Response = serde_json::from_reader(BufReader::new(capture(ctx, command).await?))
        .map_err(TaskError::operation)?;
    match result.data.repository.release {
        None => Ok(false),
        Some(value) if value.tag == tag => Ok(true),
        Some(_) => Err(TaskError::operation(
            "The release query returned a different tag",
        )),
    }
}
async fn attach(ctx: TaskContext, args: Attach) -> TaskResult {
    let host = ctx.require::<CiEnvironment>()?;
    let repo = args
        .repo
        .or_else(|| host.text("GITHUB_REPOSITORY"))
        .ok_or_else(|| TaskError::operation("Missing release repository"))?;
    if args.publish_sandbox && !stable_sandbox_tag(&args.tag) {
        return Err(TaskError::operation(
            "Expected a stable sandbox release tag",
        ));
    }
    let files = release_files(&host.root.join(args.dir), &args.tag, args.publish_sandbox)?;
    if !present(&ctx, &repo, &args.tag).await? {
        let create = ProcessCommand::new("gh").args([
            "release",
            "create",
            "--draft",
            "--verify-tag",
            "--repo",
            &repo,
            "--title",
            &args.tag,
            "--notes",
            "Built by the Release binaries workflow.",
            "--",
            &args.tag,
        ]);
        if let Err(error) = ctx.exec(create).await {
            if !matches!(error, TaskError::Exit { .. }) || !present(&ctx, &repo, &args.tag).await? {
                return Err(error);
            }
        }
    }
    if args.publish_sandbox {
        return publish_sandbox(&ctx, &repo, &args.tag, &files).await;
    }
    ctx.exec(upload_command(&repo, &args.tag).args(files)).await
}

fn upload_command(repo: &str, tag: &str) -> ProcessCommand {
    ProcessCommand::new("gh").args(["release", "upload", "--repo", repo, "--clobber", "--", tag])
}

fn stable_sandbox_tag(tag: &str) -> bool {
    tag.strip_prefix("agent_sandbox-v").is_some_and(|version| {
        let mut parts = version.split('.');
        parts
            .by_ref()
            .take(3)
            .filter(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
            .count()
            == 3
            && parts.next().is_none()
    })
}

#[derive(Deserialize)]
struct UploadedRelease {
    #[serde(rename = "isDraft")]
    draft: bool,
    #[serde(rename = "isPrerelease")]
    prerelease: bool,
    assets: Vec<UploadedAsset>,
}

#[derive(Deserialize)]
struct UploadedAsset {
    name: String,
    digest: Option<String>,
    state: String,
}

async fn uploaded_release(
    ctx: &TaskContext,
    repo: &str,
    tag: &str,
) -> Result<UploadedRelease, TaskError> {
    let command = ProcessCommand::new("gh").args([
        "release",
        "view",
        "--repo",
        repo,
        "--json",
        "isDraft,isPrerelease,assets",
        "--",
        tag,
    ]);
    serde_json::from_reader(BufReader::new(capture(ctx, command).await?))
        .map_err(TaskError::operation)
}

impl UploadedRelease {
    fn matches(&self, name: &str, digest: &str) -> bool {
        self.assets.iter().any(|asset| {
            asset.name == name
                && asset.state == "uploaded"
                && asset.digest.as_deref() == Some(digest)
        })
    }
}

async fn publish_sandbox(
    ctx: &TaskContext,
    repo: &str,
    tag: &str,
    files: &[PathBuf],
) -> TaskResult {
    let release = uploaded_release(ctx, repo, tag).await?;
    let mut local = Vec::with_capacity(files.len());
    let mut pending = Vec::new();
    for file in files {
        let name = file
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| TaskError::operation("Invalid release filename"))?;
        let digest = format!(
            "sha256:{}",
            crate::staging::sha256(file).map_err(TaskError::operation)?
        );
        if !release.matches(name, &digest) {
            pending.push(file);
        }
        local.push((name, digest));
    }
    if release.draft {
        if !pending.is_empty() {
            ctx.exec(upload_command(repo, tag).args(pending)).await?;
        }
        let staged = uploaded_release(ctx, repo, tag).await?;
        verify_uploads(&staged, &local)?;
        ctx.exec(ProcessCommand::new("gh").args([
            "release",
            "edit",
            "--repo",
            repo,
            "--draft=false",
            "--prerelease=false",
            "--latest=false",
            "--",
            tag,
        ]))
        .await?;
    }
    let public = uploaded_release(ctx, repo, tag).await?;
    verify_uploads(&public, &local)?;
    if public.draft || public.prerelease {
        return Err(TaskError::operation(
            "The sandbox release is not public and stable",
        ));
    }
    Ok(())
}

fn verify_uploads(release: &UploadedRelease, local: &[(&str, String)]) -> TaskResult {
    for (name, digest) in local {
        if !release.matches(name, digest) {
            return Err(TaskError::operation(format!(
                "Published digest missing or different for {name}"
            )));
        }
    }
    Ok(())
}
