//! Install and resolve the private libkrun runtime.

/// Root inside an unprivileged user namespace cannot modify host-owned files.
#[cfg(target_os = "linux")]
async fn is_host_root(
    files: &foundation_nativeapis::native::vfs::NativeFs,
) -> Result<bool, String> {
    // SAFETY: Reading the effective identity does not change the process.
    if unsafe { libc::geteuid() } != 0 {
        return Ok(false);
    }
    // The Linux kernel allows at most 340 user ID ranges. The read budget
    // covers every range, even with three full-width 32-bit values.
    let mapping = files
        .read_file_prefix_async("/proc/self/uid_map".into(), 16 * 1024)
        .await
        .map_err(|error| format!("read the Linux user namespace identity: {error}"))?;
    let identity = std::str::from_utf8(&mapping)
        .map_err(|_| "invalid Linux user namespace identity")?
        .lines()
        .find_map(|range| {
            let mut columns = range.split_ascii_whitespace();
            (columns.next()? == "0").then_some(columns.next()?)
        })
        .ok_or("missing Linux root user namespace identity")?;
    Ok(identity == "0")
}

use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::VfsError;
#[cfg(feature = "installer-runtime")]
use std::fmt::Write as _;
use std::{
    collections::BTreeMap,
    os::unix::fs::MetadataExt as _,
    path::{Path, PathBuf},
};

use crate::shared::host::{HostConfig, SandboxHost};

#[cfg(target_os = "linux")]
pub(crate) const LIBRARY: &str = "lib/ewe-sandbox/libkrun.so.1";
#[cfg(target_os = "linux")]
const FIRMWARE: &str = "lib/ewe-sandbox/libkrunfw.so.5";
#[cfg(target_os = "macos")]
pub(crate) const LIBRARY: &str = "lib/ewe-sandbox/libkrun.1.dylib";
#[cfg(target_os = "macos")]
const FIRMWARE: &str = "lib/ewe-sandbox/libkrunfw.5.dylib";
const MANIFEST: &str = "SHA256SUMS";
const RUNTIME_DESCRIPTOR: &str = "lib/ewe-sandbox/runtime.toml";
const PRIVATE_RUNTIME_PREFIX: &str = "lib/ewe-sandbox/";
#[cfg(feature = "installer-runtime")]
const RELEASE_RECEIPT: &str = "operator-runtime.json";

#[derive(Clone)]
pub(crate) struct RuntimeLocation {
    infra: PathBuf,
    #[cfg(feature = "installer-runtime")]
    source: Option<PathBuf>,
}

impl RuntimeLocation {
    #[cfg(feature = "libkrun-runner")]
    pub(crate) fn discover(executable: &Path, env: impl Fn(&str) -> Option<String>) -> Self {
        #[cfg(not(feature = "installer-runtime"))]
        let _ = executable;
        let root = env("EWE_SANDBOX_CONFIG_DIR")
            .filter(|path| !path.is_empty())
            .map_or_else(
                || PathBuf::from(env("HOME").unwrap_or_default()).join(".config/ewe_sandbox"),
                PathBuf::from,
            );
        Self {
            infra: root.join("infra"),
            #[cfg(feature = "installer-runtime")]
            source: source_root(executable),
        }
    }
}

#[cfg(all(feature = "libkrun-runner", feature = "installer-runtime"))]
fn source_root(executable: &Path) -> Option<PathBuf> {
    let bin = executable.parent()?;
    if bin.file_name() != Some(std::ffi::OsStr::new("bin")) {
        return None;
    }
    bin.parent().map(Path::to_path_buf)
}

fn not_found(error: &foundation_errstacks::ErrorTrace<VfsError>) -> bool {
    matches!(error.current_context(), VfsError::NotFound { .. })
        || matches!(error.current_context(), VfsError::Io { source } if source.kind() == std::io::ErrorKind::NotFound)
}

fn failure(message: impl std::fmt::Display) -> std::io::Error {
    std::io::Error::other(message.to_string())
}

/// Check the source or installation path without following its final link.
async fn check_path(files: &NativeFs, path: &Path, directory: bool) -> std::io::Result<()> {
    let metadata = files
        .inspect_path_async(path.to_path_buf())
        .await
        .map_err(|error| failure(format!("inspect libkrun path {}: {error}", path.display())))?;
    // SAFETY: Reading the effective identity does not change the process.
    let user = unsafe { libc::geteuid() };
    if (if directory {
        !metadata.is_dir()
    } else {
        !metadata.is_file()
    }) || metadata.mode() & 0o022 != 0
        || (metadata.uid() != user && metadata.uid() != 0)
    {
        return Err(failure(format!("unsafe libkrun path {}", path.display())));
    }
    Ok(())
}

async fn check_tree(files: &NativeFs, directory: &Path) -> std::io::Result<()> {
    check_path(files, directory, true).await?;
    #[cfg(target_os = "linux")]
    let privileged = is_host_root(files).await.map_err(failure)?;
    #[cfg(target_os = "macos")]
    // SAFETY: Reading the effective identity does not change the process.
    let privileged = unsafe { libc::geteuid() } == 0;
    if privileged {
        for parent in directory.ancestors().skip(1) {
            check_path(files, parent, true).await?;
        }
    }
    Ok(())
}

async fn current(files: &NativeFs, root: &Path) -> std::io::Result<Option<PathBuf>> {
    if !root.is_absolute() {
        return Err(failure(
            "the private libkrun infrastructure path must be absolute",
        ));
    }
    let pointer = root.join("libkrun-current");
    let entry = match files.inspect_path_async(pointer.clone()).await {
        Ok(entry) => entry,
        Err(error) if not_found(&error) => return Ok(None),
        Err(error) => return Err(failure(error)),
    };
    if !entry.is_file() {
        return Err(failure(format!(
            "unsafe libkrun pointer {}",
            pointer.display()
        )));
    }
    check_tree(files, root).await?;
    check_path(files, &pointer, false).await?;
    // One generation identifier has 32 hexadecimal characters.
    let name = files
        .read_file_prefix_async(pointer, 33)
        .await
        .map_err(failure)?;
    if name.len() != 32 || !name.iter().all(u8::is_ascii_hexdigit) {
        return Err(failure("invalid libkrun generation identifier"));
    }
    let name = std::str::from_utf8(&name).map_err(failure)?;
    Ok(Some(root.join(name)))
}

type Digests = BTreeMap<String, String>;

/// The signed runtime inventory for one private libkrun package.
#[derive(Clone, Debug, serde::Deserialize)]
pub(crate) struct RuntimeDescriptor {
    /// `static` for a linked runner, or `shared` for a private library.
    pub(crate) mode: String,
    /// The bundled firmware interface supported by this runtime.
    pub(crate) firmware_abi: u32,
    /// Private dependency paths in dependency-first load order.
    #[serde(default)]
    pub(crate) dependencies: Vec<String>,
}

fn is_private_runtime_member(path: &str) -> bool {
    let Some(name) = path.strip_prefix(PRIVATE_RUNTIME_PREFIX) else {
        return false;
    };
    !name.is_empty() && !name.contains('/') && name != "." && name != ".." && !name.contains('\\')
}

pub(crate) fn validate_runtime_descriptor(
    descriptor: &RuntimeDescriptor,
    max_entries: usize,
) -> std::io::Result<()> {
    match descriptor.mode.as_str() {
        "static" if descriptor.dependencies.is_empty() => {}
        "static" => {
            return Err(failure(
                "a statically linked libkrun runtime cannot list shared dependencies",
            ));
        }
        "shared" => {}
        _ => return Err(failure("invalid private libkrun runtime mode")),
    }
    if descriptor.dependencies.len() > max_entries {
        return Err(failure(
            "the private libkrun dependency inventory exceeds the entry limit",
        ));
    }
    let mut seen = std::collections::BTreeSet::new();
    for dependency in &descriptor.dependencies {
        if !is_private_runtime_member(dependency)
            || dependency == LIBRARY
            || dependency == FIRMWARE
            || !seen.insert(dependency)
        {
            return Err(failure(format!(
                "invalid private libkrun dependency path {dependency}"
            )));
        }
    }
    Ok(())
}

pub(crate) fn validate_runtime_abi(descriptor: &RuntimeDescriptor) -> std::io::Result<()> {
    if descriptor.firmware_abi != 5 {
        return Err(failure("unsupported private libkrun firmware ABI"));
    }
    Ok(())
}

/// Read the bounded runtime descriptor without following its final link.
pub(crate) async fn read_runtime_descriptor(
    files: &NativeFs,
    root: &Path,
    max_bytes: usize,
    max_entries: usize,
) -> std::io::Result<Option<RuntimeDescriptor>> {
    let path = root.join(RUNTIME_DESCRIPTOR);
    let entry = match files.inspect_path_async(path.clone()).await {
        Ok(entry) => entry,
        Err(error) if not_found(&error) => return Ok(None),
        Err(error) => return Err(failure(error)),
    };
    if !entry.is_file() || entry.len() > max_bytes as u64 {
        return Err(failure("invalid private libkrun runtime descriptor"));
    }
    check_path(files, &path, false).await?;
    let data = files
        .read_file_prefix_async(path, (max_bytes as u64).saturating_add(1))
        .await
        .map_err(failure)?;
    if data.len() > max_bytes {
        return Err(failure(
            "the private libkrun runtime descriptor exceeds the size limit",
        ));
    }
    let descriptor: RuntimeDescriptor =
        toml::from_str(std::str::from_utf8(&data).map_err(failure)?).map_err(failure)?;
    validate_runtime_descriptor(&descriptor, max_entries)?;
    Ok(Some(descriptor))
}

fn verify_runtime_inventory(
    descriptor: &RuntimeDescriptor,
    digests: &Digests,
) -> std::io::Result<()> {
    if !digests.contains_key(FIRMWARE) || !digests.contains_key(RUNTIME_DESCRIPTOR) {
        return Err(failure(
            "the private libkrun checksum manifest needs firmware and runtime descriptor records",
        ));
    }
    let has_library = digests.contains_key(LIBRARY);
    match descriptor.mode.as_str() {
        "static" if !has_library => {}
        "shared" if has_library => {}
        "static" | "shared" => {
            return Err(failure(
                "the private libkrun library inventory does not match its runtime mode",
            ));
        }
        _ => return Err(failure("invalid private libkrun runtime mode")),
    }
    for dependency in &descriptor.dependencies {
        if !digests.contains_key(dependency) {
            return Err(failure(format!(
                "the private libkrun checksum manifest is missing {dependency}"
            )));
        }
    }
    Ok(())
}

async fn runtime_manifest(
    files: &NativeFs,
    root: &Path,
    limit: usize,
) -> std::io::Result<Option<Digests>> {
    let path = root.join(MANIFEST);
    match files.inspect_path_async(path.clone()).await {
        Ok(_) => check_tree(files, root).await?,
        Err(error) if not_found(&error) => return Ok(None),
        Err(error) => return Err(failure(error)),
    }
    check_path(files, &path, false).await?;
    let data = files
        .read_file_prefix_async(path, (limit as u64).saturating_add(1))
        .await
        .map_err(failure)?;
    if data.len() > limit {
        return Err(failure("libkrun package manifest exceeds the size limit"));
    }
    let mut digests = Digests::new();
    for line in std::str::from_utf8(&data).map_err(failure)?.lines() {
        let Some((digest, member)) = line.split_once(char::is_whitespace) else {
            return Err(failure("invalid libkrun package checksum record"));
        };
        let member = member
            .trim_start()
            .trim_start_matches('*')
            .trim_start_matches("./");
        if member.starts_with(PRIVATE_RUNTIME_PREFIX) && !is_private_runtime_member(&member) {
            return Err(failure("invalid private libkrun checksum path"));
        }
        if !is_private_runtime_member(&member) {
            continue;
        }
        let member = member.to_string();
        if digest.len() != 64
            || !digest.bytes().all(|byte| byte.is_ascii_hexdigit())
            || digests
                .insert(member.clone(), digest.to_ascii_lowercase())
                .is_some()
        {
            return Err(failure(format!(
                "invalid libkrun package checksum for {member}"
            )));
        }
    }
    Ok(Some(digests))
}

/// The library source expected from a verified private runner.
#[derive(Clone)]
pub(crate) struct RuntimeLibrary {
    pub(crate) library: Option<PathBuf>,
    pub(crate) firmware: PathBuf,
    pub(crate) dependencies: Vec<PathBuf>,
}

/// Resolve one immutable generation so diagnosis and launch share the same paths.
pub(crate) async fn use_private_runtime(ctx: &Ctx) -> std::io::Result<bool> {
    let Some(location) = ctx.get::<RuntimeLocation>() else {
        return Ok(false);
    };
    let files = ctx
        .get::<NativeFs>()
        .ok_or_else(|| failure("the host filesystem is unavailable"))?;
    let Some(generation) = current(&files, &location.infra).await? else {
        return Ok(false);
    };
    check_path(&files, &generation, true).await?;
    let mut host = SandboxHost::from_ctx(ctx).map_err(failure)?;
    let seed = generation.join("repair");
    let limit = host.config.artifact_limits.max_runtime_manifest_bytes;
    let descriptor = read_runtime_descriptor(
        &files,
        &seed,
        limit,
        host.config.artifact_limits.max_entries,
    )
    .await?
    .ok_or_else(|| failure("the private libkrun runtime descriptor is missing"))?;
    validate_runtime_abi(&descriptor)?;
    let digests = runtime_manifest(&files, &seed, limit)
        .await?
        .ok_or_else(|| failure("the private libkrun repair manifest is missing"))?;
    verify_runtime_inventory(&descriptor, &digests)?;
    let runtime = generation.join("runtime");
    check_path(&files, &runtime, true).await?;
    verify_files(&files, &runtime, &digests).await?;
    select_runtime(
        ctx,
        std::sync::Arc::make_mut(&mut host.config),
        &runtime,
        &descriptor,
    );
    ctx.store(host);
    Ok(true)
}

fn select_runtime(ctx: &Ctx, config: &mut HostConfig, root: &Path, descriptor: &RuntimeDescriptor) {
    let packaged_library = (descriptor.mode == "shared").then(|| root.join(LIBRARY));
    config.libkrun_path = config.libkrun_path.clone().or(packaged_library.clone());
    let dependencies = match (&config.libkrun_path, packaged_library) {
        (Some(selected), Some(packaged)) if selected == &packaged => descriptor
            .dependencies
            .iter()
            .map(|member| root.join(member))
            .collect(),
        _ => Vec::new(),
    };
    ctx.store(RuntimeLibrary {
        library: config.libkrun_path.clone(),
        firmware: root.join(FIRMWARE),
        dependencies,
    });
}

async fn check_runtime_directories(files: &NativeFs, root: &Path) -> std::io::Result<()> {
    for path in ["lib", "lib/ewe-sandbox"] {
        check_path(files, &root.join(path), true).await?;
    }
    Ok(())
}

#[cfg(feature = "installer-runtime")]
async fn read_runtime_receipt(
    files: &NativeFs,
    root: &Path,
    limit: usize,
) -> std::io::Result<Option<crate::native::install::runtime_release::RuntimeReceipt>> {
    let path = root.join(RELEASE_RECEIPT);
    match files.inspect_path_async(path.clone()).await {
        Ok(entry) if entry.len() <= limit as u64 => check_path(files, &path, false).await?,
        Ok(_) => return Err(failure("the runtime receipt exceeds the size limit")),
        Err(error) if not_found(&error) => return Ok(None),
        Err(error) => return Err(failure(error)),
    }
    let data = files
        .read_file_prefix_async(path, (limit as u64).saturating_add(1))
        .await
        .map_err(failure)?;
    if data.len() > limit {
        return Err(failure("the runtime receipt exceeds the size limit"));
    }
    serde_json::from_slice(&data).map(Some).map_err(failure)
}

#[cfg(feature = "installer-runtime")]
#[allow(
    clippy::too_many_lines,
    reason = "installation holds one lock through release selection, generation staging, and activation"
)]
pub(crate) async fn install_private_runtime(
    ctx: &Ctx,
    host: &SandboxHost,
) -> Result<bool, Box<dyn std::error::Error + Send + Sync>> {
    use crate::native::install::runtime_release::{RuntimeRelease, Selection};
    use crate::shared::driver::SandboxDriver;
    use foundation_context::env::EntropySourceExt as _;

    let Some(location) = ctx.get::<RuntimeLocation>() else {
        return Ok(false);
    };
    if !location.infra.is_absolute() {
        return Err(failure("the private libkrun infrastructure path must be absolute").into());
    }
    let files = ctx
        .get::<NativeFs>()
        .ok_or_else(|| failure("the host filesystem is unavailable"))?;
    files
        .create_directory_tree_async(location.infra.clone(), 0o700)
        .await?;
    check_tree(&files, &location.infra).await?;
    let _lock = files
        .try_owned_lock_path_async(location.infra.join("libkrun.lock"))
        .await?
        .ok_or_else(|| failure("another installer holds the private libkrun lock"))?;
    let previous = current(&files, &location.infra).await?;
    let limit = host.config.artifact_limits.max_runtime_manifest_bytes;
    let saved = match &previous {
        Some(generation) => {
            match files.inspect_path_async(generation.clone()).await {
                Ok(_) => check_path(&files, generation, true).await?,
                Err(error) if not_found(&error) => {}
                Err(error) => return Err(failure(error).into()),
            }
            let repair = generation.join("repair");
            runtime_manifest(&files, &repair, limit)
                .await?
                .map(|digests| (repair, digests))
        }
        None => None,
    };
    let (saved, retained_receipt) = match saved {
        Some((root, digests)) if verify_files(&files, &root, &digests).await.is_ok() => {
            let receipt = read_runtime_receipt(&files, &root, limit).await?;
            if receipt
                .as_ref()
                .is_some_and(|saved| !saved.mode.supported())
            {
                (None, None)
            } else {
                (Some((root, digests)), receipt)
            }
        }
        _ => (None, None),
    };

    let nonce: [u8; 16] = ctx.require_env()?.entropy().fill_new()?;
    let name = format!("{:032x}", u128::from_be_bytes(nonce));
    let download_path = location.infra.join(format!(".download-{name}"));
    let download = files
        .create_staging_directory_async(download_path.clone(), 0o700)
        .await?;
    let download_files = files.with_staging_lifetime(&download);
    let selected = RuntimeRelease::new(
        ctx,
        &download_files,
        &host.config.artifact_limits,
        &download_path,
    )?
    .latest(&host.config.cache_dir, retained_receipt.as_ref())
    .await?;
    let mut receipt = retained_receipt;
    let mut package = None;
    let allow_sibling = match selected {
        Selection::Downloaded(release) => {
            let digests = runtime_manifest(&download_files, &release.directory, limit)
                .await?
                .ok_or_else(|| failure("the signed operator archive has no runtime checksums"))?;
            verify_files(&download_files, &release.directory, &digests).await?;
            package = Some((release.directory, digests));
            receipt = Some(release.receipt);
            false
        }
        Selection::Retained(released) => {
            receipt = Some(released);
            false
        }
        Selection::Unavailable => receipt.is_none(),
        Selection::Offline(error) => {
            if saved.is_none() && location.source.is_none() {
                return Err(error);
            }
            tracing::warn!(%error, "the release endpoint is unavailable");
            receipt.is_none()
        }
    };
    if allow_sibling {
        if let Some(source) = &location.source {
            if let Some(digests) = runtime_manifest(&files, source, limit).await? {
                match verify_files(&files, source, &digests).await {
                    Ok(()) => package = Some((source.clone(), digests)),
                    Err(_)
                        if saved
                            .as_ref()
                            .is_some_and(|(_, trusted)| *trusted == digests) => {}
                    Err(error) => return Err(error.into()),
                }
            }
        }
    }
    let Some((source, digests)) = package.as_ref().or(saved.as_ref()) else {
        return Ok(false);
    };
    let descriptor = read_runtime_descriptor(
        if source.starts_with(&download_path) {
            &download_files
        } else {
            &files
        },
        source,
        limit,
        host.config.artifact_limits.max_entries,
    )
    .await?
    .ok_or_else(|| failure("the private libkrun runtime descriptor is missing"))?;
    validate_runtime_abi(&descriptor)?;
    verify_runtime_inventory(&descriptor, digests)?;
    if let (Some(previous), Some((repair, saved_digests))) = (&previous, &saved) {
        let runtime = previous.join("runtime");
        let old_receipt = read_runtime_receipt(&files, repair, limit).await?;
        if saved_digests == digests
            && old_receipt.as_ref().map(|receipt| &receipt.archive_sha256)
                == receipt.as_ref().map(|receipt| &receipt.archive_sha256)
            && verify_files(&files, &runtime, digests).await.is_ok()
        {
            return Ok(true);
        }
    }
    check_runtime_directories(&files, source).await?;
    verify_files(&files, source, digests).await?;

    let staging_path = location.infra.join(format!(".stage-{name}"));
    let staging = files
        .create_staging_directory_async(staging_path.clone(), 0o700)
        .await?;
    let scoped_files = files.with_staging_lifetime(&staging);
    for kind in ["runtime", "repair"] {
        let target = staging_path.join(kind);
        for member in digests.keys() {
            scoped_files
                .clone_path_async(source.join(member), target.join(member))
                .await?;
            scoped_files
                .set_path_mode_async(target.join(member), 0o600)
                .await?;
        }
        verify_files(&scoped_files, &target, digests).await?;
    }
    let mut manifest = String::new();
    for (member, digest) in digests {
        writeln!(manifest, "{digest}  {member}")?;
    }
    scoped_files
        .write_path_async(
            staging_path.join("repair").join(MANIFEST),
            manifest.into_bytes(),
        )
        .await?;
    scoped_files
        .set_path_mode_async(staging_path.join("repair").join(MANIFEST), 0o600)
        .await?;

    if let Some(receipt) = &receipt {
        let path = staging_path.join("repair").join(RELEASE_RECEIPT);
        scoped_files
            .write_path_async(path.clone(), serde_json::to_vec(receipt)?)
            .await?;
        scoped_files.set_path_mode_async(path, 0o600).await?;
    }

    let staged_context = ctx.fork();
    let mut staged_host = host.clone();
    select_runtime(
        &staged_context,
        std::sync::Arc::make_mut(&mut staged_host.config),
        &staging_path.join("runtime"),
        &descriptor,
    );
    staged_context.store(scoped_files.clone());
    staged_context.store(staged_host);
    let report = crate::native::libkrun::LibkrunDriver::new()
        .probe(staged_context)
        .await;
    let failed: Vec<_> = report
        .checks
        .iter()
        .filter(|check| {
            matches!(
                check.name.as_str(),
                "host" | "runner" | "runner_signed" | "libkrun"
            ) && !check.ok
        })
        .map(|check| check.message.as_str())
        .collect();
    if !failed.is_empty() {
        return Err(failure(format!(
            "private libkrun probe failed: {}",
            failed.join(". ")
        ))
        .into());
    }

    scoped_files
        .write_path_async(staging_path.join("activate"), name.as_bytes().to_vec())
        .await?;
    scoped_files
        .set_path_mode_async(staging_path.join("activate"), 0o600)
        .await?;
    let generation = location.infra.join(name);
    files
        .publish_staging_directory_async(&staging, generation.clone())
        .await?;
    files
        .rename_entry_async(
            generation.join("activate"),
            location.infra.join("libkrun-current"),
        )
        .await?;
    Ok(true)
}

async fn verify_files(files: &NativeFs, root: &Path, digests: &Digests) -> std::io::Result<()> {
    check_runtime_directories(files, root).await?;
    for (member, digest) in digests {
        let path = root.join(member);
        check_path(files, &path, false).await?;
        let actual = crate::native::driver_files::sha256_file(files, &path)
            .await
            .map_err(failure)?;
        if actual != *digest {
            return Err(failure(format!(
                "libkrun checksum mismatch for {}",
                path.display()
            )));
        }
    }
    Ok(())
}
