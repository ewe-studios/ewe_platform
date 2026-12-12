//! Validate release archives and attach them to the release for an existing tag.
use crate::{workspace::capture, CiEnvironment};
use clap::Args;
use foundation_sandbox_release::{
    kernel_archive, preset::AGENT_RPC_WORKER_ARCHIVE, stable_tag, Catalog, CATALOG_FILE,
    GUEST_ARCHITECTURES, KERNEL_DRIVERS, RELEASE_GUESTS,
};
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
    /// Verify the complete sandbox inventory without contacting GitHub.
    #[arg(long, conflicts_with = "publish_sandbox")]
    verify_sandbox: bool,
}

pub(super) fn register(set: &mut TaskSet) -> TaskResult {
    set.add(
        "attach-binaries",
        "Verify and upload release binaries",
        attach,
    )?;
    set.expose("attach-binaries", &["attach-binaries"])
}

fn release_files(dir: &Path, tag: &str, publish_sandbox: bool) -> Result<Vec<PathBuf>, TaskError> {
    let sandbox = stable_tag(tag);
    let slave_names = ["x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl"]
        .map(|target| format!("agent-sandbox-slave-{tag}-{target}"));
    let catalog = publish_sandbox
        .then(|| read_sandbox_catalog(dir, tag))
        .transpose()?;
    let stable = publish_sandbox.then(|| stable_assets(tag, catalog.as_ref()));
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
        let binary = name.strip_suffix(".sha256").unwrap_or(&name);
        let matches_slave = sandbox && slave_names.iter().any(|slave| slave == binary);
        let allowed = if publish_sandbox {
            matches_slave
                || stable
                    .as_ref()
                    .is_some_and(|assets| assets.iter().any(|asset| asset.as_str() == binary))
        } else {
            matches_slave || binary.ends_with(".tar.gz")
        };
        if !allowed {
            return Err(TaskError::operation(format!(
                "Unexpected release asset {name}"
            )));
        }
        let entry = archives.entry(binary.to_owned()).or_default();
        if binary == name {
            entry.0 = Some(item.path());
        } else {
            entry.1 = Some(item.path());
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
        for name in stable.as_deref().unwrap_or_default() {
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
    if let Some(catalog) = &catalog {
        verify_sandbox_catalog(catalog, &digests)?;
    }
    Ok(files)
}

fn stable_assets(tag: &str, catalog: Option<&Catalog>) -> Vec<String> {
    let hosts = [
        "aarch64-apple-darwin",
        "aarch64-unknown-linux-gnu",
        "x86_64-pc-windows-msvc",
        "x86_64-unknown-linux-gnu",
    ]
    .map(|target| format!("agent_sandbox-{tag}-{target}.tar.gz"));
    let guests =
        RELEASE_GUESTS.map(|guest| GUEST_ARCHITECTURES.map(|arch| guest.archive(tag, arch)));
    let kernels = KERNEL_DRIVERS
        .map(|driver| GUEST_ARCHITECTURES.map(|arch| kernel_archive(tag, driver, arch)));
    let mut assets: Vec<String> = hosts
        .into_iter()
        .chain(guests.into_iter().flatten())
        .chain(kernels.into_iter().flatten())
        .collect();
    assets.extend(
        [
            "install-release.sh",
            "release-key.pub",
            CATALOG_FILE,
            AGENT_RPC_WORKER_ARCHIVE,
        ]
        .map(str::to_owned),
    );
    assets.extend(
        catalog
            .into_iter()
            .flat_map(|catalog| catalog.presets.values().flatten())
            .flat_map(|entry| entry.artifacts.release_archives())
            .map(|entry| entry.location.clone()),
    );
    assets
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

fn read_sandbox_catalog(dir: &Path, tag: &str) -> Result<Catalog, TaskError> {
    let path = dir.join(CATALOG_FILE);
    if !fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.is_file()) {
        return Err(TaskError::operation(format!(
            "Missing or invalid sandbox release file {CATALOG_FILE}"
        )));
    }
    let file = fs::File::open(path).map_err(TaskError::operation)?;
    let catalog: Catalog =
        serde_json::from_reader(BufReader::new(file)).map_err(TaskError::operation)?;
    catalog
        .validate_complete(tag)
        .map_err(TaskError::operation)?;
    Ok(catalog)
}

fn verify_sandbox_catalog(catalog: &Catalog, digests: &BTreeMap<String, String>) -> TaskResult {
    let guests = catalog
        .guests
        .iter()
        .map(|entry| (&entry.file, &entry.sha256));
    let kernels = catalog
        .kernels
        .iter()
        .map(|entry| (&entry.file, &entry.sha256));
    let preset_archives = catalog
        .presets
        .values()
        .flatten()
        .flat_map(|entry| entry.artifacts.release_archives())
        .map(|entry| (&entry.location, &entry.sha256));
    for (file, digest) in guests.chain(kernels).chain(preset_archives) {
        if digests.get(file) != Some(digest) {
            return Err(TaskError::operation(format!(
                "Invalid sandbox catalog entry {file}"
            )));
        }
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
    let sandbox = args.publish_sandbox || args.verify_sandbox;
    if sandbox && !stable_tag(&args.tag) {
        return Err(TaskError::operation(
            "Expected a stable sandbox release tag",
        ));
    }
    let dir = host.root.join(args.dir);
    let tag = args.tag.clone();
    let files = blocking::unblock(move || release_files(&dir, &tag, sandbox)).await?;
    if args.verify_sandbox {
        return Ok(());
    }
    let repo = args
        .repo
        .or_else(|| host.text("GITHUB_REPOSITORY"))
        .ok_or_else(|| TaskError::operation("Missing release repository"))?;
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
    if release.assets.len() != local.len() {
        return Err(TaskError::operation(
            "Published asset count differs from the release inventory",
        ));
    }
    for (name, digest) in local {
        if !release.matches(name, digest) {
            return Err(TaskError::operation(format!(
                "Published digest missing or different for {name}"
            )));
        }
    }
    Ok(())
}
