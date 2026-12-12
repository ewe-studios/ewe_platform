//! Validate release archives and attach them to the release for an existing tag.
use crate::{workspace::capture, CiEnvironment};
use clap::Args;
use foundation_sandbox_release::{
    kernel_archive, preset::AGENT_RPC_WORKER_ARCHIVE, stable_tag, Catalog, CATALOG_FILE,
    GUEST_ARCHITECTURES, KERNEL_DRIVERS, NAMESPACED_CATALOG_VERSION, RELEASE_GUESTS,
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
    /// Upload the verified sandbox inventory to a draft release.
    #[arg(long, conflicts_with_all = ["publish_sandbox", "verify_sandbox"])]
    stage_sandbox: bool,
    /// Publish a verified, signed sandbox draft.
    #[arg(long)]
    publish_sandbox: bool,
    /// Path to the signed release manifest. Its signature is beside it.
    #[arg(long, requires = "publish_sandbox")]
    manifest: Option<PathBuf>,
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

fn release_files(
    dir: &Path,
    tag: &str,
    sandbox_inventory: bool,
    require_presets: bool,
) -> Result<Vec<PathBuf>, TaskError> {
    let sandbox = stable_tag(tag);
    let slave_names = ["x86_64-unknown-linux-musl", "aarch64-unknown-linux-musl"]
        .map(|target| format!("agent-sandbox-slave-{tag}-{target}"));
    let catalog = sandbox_inventory
        .then(|| read_sandbox_catalog(dir, tag))
        .transpose()?;
    if require_presets
        && catalog
            .as_ref()
            .is_none_or(|catalog| catalog.version != NAMESPACED_CATALOG_VERSION)
    {
        return Err(TaskError::operation(
            "A stable Sandbox release requires the version 6 preset catalog",
        ));
    }
    let stable = sandbox_inventory.then(|| stable_assets(tag, catalog.as_ref()));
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
        let allowed = if sandbox_inventory {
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
    if sandbox_inventory {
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
            "sandbox-named-host-slave-examples.tar.gz",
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
    let sandbox = args.stage_sandbox || args.publish_sandbox || args.verify_sandbox;
    if sandbox && !stable_tag(&args.tag) {
        return Err(TaskError::operation(
            "Expected a stable sandbox release tag",
        ));
    }
    let dir = host.root.join(args.dir);
    let assets_dir = dir.clone();
    let tag = args.tag.clone();
    let require_presets = args.stage_sandbox || args.publish_sandbox;
    let files =
        blocking::unblock(move || release_files(&dir, &tag, sandbox, require_presets)).await?;
    if args.verify_sandbox {
        return Ok(());
    }
    let repo = args
        .repo
        .or_else(|| host.text("GITHUB_REPOSITORY"))
        .ok_or_else(|| TaskError::operation("Missing release repository"))?;
    if args.publish_sandbox {
        let manifest = args
            .manifest
            .ok_or_else(|| TaskError::operation("A signed release manifest is required"))?;
        let manifest = host.root.join(manifest);
        let signature = manifest.with_file_name("operator-release.json.sig");
        if manifest.file_name().and_then(|name| name.to_str()) != Some("operator-release.json") {
            return Err(TaskError::operation("Expected operator-release.json"));
        }
        let mut inventory = release_inventory(&files)?;
        let names = inventory.keys().cloned().collect::<Vec<_>>().join(",");
        ctx.exec(
            ProcessCommand::new("bash")
                .arg(host.root.join("scripts/sandbox/sign-release.sh"))
                .args(["--verify-only", "--tag", &args.tag, "--assets", &names])
                .arg("--assets-dir")
                .arg(assets_dir)
                .arg("--manifest")
                .arg(&manifest),
        )
        .await?;
        let envelope = [manifest, signature];
        inventory.extend(release_inventory(&envelope)?);
        return publish_sandbox(&ctx, &repo, &args.tag, &inventory, &envelope).await;
    }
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
    if args.stage_sandbox {
        return stage_sandbox(&ctx, &repo, &args.tag, &files).await;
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

fn release_inventory(files: &[PathBuf]) -> Result<BTreeMap<String, String>, TaskError> {
    files
        .iter()
        .map(|file| {
            if !fs::symlink_metadata(file).is_ok_and(|metadata| metadata.is_file()) {
                return Err(TaskError::operation("Expected a regular release asset"));
            }
            let name = file
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(|| TaskError::operation("Invalid release filename"))?;
            let digest = crate::staging::sha256(file).map_err(TaskError::operation)?;
            Ok((name.to_owned(), format!("sha256:{digest}")))
        })
        .collect()
}

const ENVELOPE_ASSETS: [&str; 2] = ["operator-release.json", "operator-release.json.sig"];

async fn stage_sandbox(ctx: &TaskContext, repo: &str, tag: &str, files: &[PathBuf]) -> TaskResult {
    let inventory = release_inventory(files)?;
    let release = uploaded_release(ctx, repo, tag).await?;
    verify_release_assets(&release, &inventory, true, false)?;
    if release.draft {
        upload_missing(ctx, repo, tag, &release, files).await?;
    }
    let staged = uploaded_release(ctx, repo, tag).await?;
    verify_release_assets(&staged, &inventory, true, true)
}

async fn upload_missing(
    ctx: &TaskContext,
    repo: &str,
    tag: &str,
    release: &UploadedRelease,
    files: &[PathBuf],
) -> TaskResult {
    let pending = files
        .iter()
        .filter(|file| {
            !release.assets.iter().any(|asset| {
                file.file_name()
                    .is_some_and(|name| name == asset.name.as_str())
            })
        })
        .collect::<Vec<_>>();
    if pending.is_empty() {
        return Ok(());
    }
    ctx.exec(
        ProcessCommand::new("gh")
            .args(["release", "upload", "--repo", repo, "--", tag])
            .args(pending),
    )
    .await
}

async fn publish_sandbox(
    ctx: &TaskContext,
    repo: &str,
    tag: &str,
    inventory: &BTreeMap<String, String>,
    envelope: &[PathBuf],
) -> TaskResult {
    let release = uploaded_release(ctx, repo, tag).await?;
    verify_release_assets(&release, inventory, false, !release.draft)?;
    if release.draft {
        for (name, digest) in inventory {
            if !ENVELOPE_ASSETS.contains(&name.as_str()) && !release.matches(name, digest) {
                return Err(TaskError::operation(format!("Draft asset missing: {name}")));
            }
        }
        upload_missing(ctx, repo, tag, &release, envelope).await?;
        let staged = uploaded_release(ctx, repo, tag).await?;
        verify_release_assets(&staged, inventory, false, true)?;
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
    verify_release_assets(&public, inventory, false, true)?;
    if public.draft || public.prerelease {
        return Err(TaskError::operation(
            "The sandbox release is not public and stable",
        ));
    }
    Ok(())
}

fn verify_release_assets(
    release: &UploadedRelease,
    inventory: &BTreeMap<String, String>,
    allow_envelope: bool,
    complete: bool,
) -> TaskResult {
    let mut seen = std::collections::BTreeSet::new();
    for asset in &release.assets {
        if !seen.insert(&asset.name) {
            return Err(TaskError::operation(format!(
                "Duplicate release asset {}",
                asset.name
            )));
        }
        match inventory.get(&asset.name) {
            Some(digest) if release.matches(&asset.name, digest) => (),
            None if allow_envelope && ENVELOPE_ASSETS.contains(&asset.name.as_str()) => (),
            _ => {
                return Err(TaskError::operation(format!(
                    "Unexpected or changed release asset {}",
                    asset.name
                )))
            }
        }
    }
    if complete {
        for (name, digest) in inventory {
            if !release.matches(name, digest) {
                return Err(TaskError::operation(format!(
                    "Release digest missing for {name}"
                )));
            }
        }
    }
    Ok(())
}
