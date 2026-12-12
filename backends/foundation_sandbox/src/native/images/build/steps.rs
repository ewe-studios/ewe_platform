//! The steps that change the image: `ADD`, `FETCH` and `RUN` (feature 14,
//! sections 6.3 to 6.5).
//!
//! `ADD` and `FETCH` build one tar stream and send it to the guest through
//! [`SandboxHandle::unpack`](crate::shared::control::SandboxHandle::unpack).
//! The stream reads each file in bounded chunks, so an input tree never sits
//! whole in host memory.
//!
//! `RUN` starts the step's shell in the build sandbox and writes the script to
//! its standard input.

use std::collections::VecDeque;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::{native_fs::NativeFile, NativeFs};
use foundation_nativeapis::shared::vfs::{AsyncVfsFile as _, OpenMode, VfsFileType};
use futures::stream;

use crate::native::publication::{file_error, hash_output};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::limits::BuildLimits;
use crate::shared::BoxByteStream;

use super::keys::{tree_hash, TreeEntry, TreeKind};

/// The largest chunk of file content that the tar stream yields.
const TAR_CHUNK: usize = 64 * 1024;

/// One entry of a tar stream.
#[derive(Clone, Debug)]
pub struct TarSpec {
    /// The absolute path in the guest.
    pub path: String,
    /// The type of the entry.
    pub kind: TreeKind,
    /// The mode.
    pub mode: u32,
    /// The content size. A directory has size 0.
    pub size: u64,
    /// Where the content comes from.
    pub source: TarSource,
}

/// Where the content of one tar entry comes from.
#[derive(Clone, Debug)]
pub enum TarSource {
    /// No content: a directory, or a symbolic link whose target is `link`.
    Empty,
    /// A host file, read in bounded chunks.
    File(PathBuf),
    /// The target of a symbolic link.
    Link(String),
}

/// One tar stream over a list of entries.
#[derive(Clone, Debug)]
pub struct TarPlan {
    /// The entries, parents first.
    pub entries: Vec<TarSpec>,
}

impl TarPlan {
    /// The sum of the file content sizes.
    #[must_use]
    pub fn file_bytes(&self) -> u64 {
        self.entries
            .iter()
            .filter(|entry| entry.kind == TreeKind::File)
            .fold(0_u64, |total, entry| total.saturating_add(entry.size))
    }

    /// The tar stream of this plan.
    ///
    /// The stream yields at most one 64 KiB chunk of file content at a time.
    pub fn tar_stream(self, fs: Arc<NativeFs>) -> BoxByteStream {
        Box::pin(stream::unfold(
            TarStream::new(self.entries, fs),
            |mut state| async move {
                let chunk = match state.next_chunk().await {
                    Ok(None) => return None,
                    Ok(Some(chunk)) => Ok(chunk),
                    Err(error) => {
                        state.phase = TarPhase::Done;
                        Err(error)
                    }
                };
                Some((chunk, state))
            },
        ))
    }
}

/// The input plan of one `ADD` step.
#[derive(Clone, Debug)]
pub struct AddPlan {
    /// The tar stream and its entries.
    pub tar: TarPlan,
    /// The tree hash of the input.
    pub tree_hash: String,
}

/// Builds the `ADD` plan of one source.
///
/// # Errors
/// [`SandboxError::InvalidSpec`] when the source leaves the build context or
/// is missing, and [`SandboxError::ArtifactTooLarge`] when the input passes a
/// configured limit.
pub async fn plan_add(
    fs: &NativeFs,
    context: &Path,
    source: &str,
    destination: &str,
    mode: Option<u32>,
    limits: &BuildLimits,
) -> SandboxResult<AddPlan> {
    plan_add_excluding(fs, context, source, destination, mode, limits, None).await
}

/// Plans one copy without adding generated output from an ancestor source.
pub(super) async fn plan_add_excluding(
    fs: &NativeFs,
    context: &Path,
    source: &str,
    destination: &str,
    mode: Option<u32>,
    limits: &BuildLimits,
    excluded_dir: Option<&Path>,
) -> SandboxResult<AddPlan> {
    let canonical_context = fs
        .canonicalize_path_async(context.to_owned())
        .await
        .map_err(|error| {
            invalid(format!(
                "the build context {} is not readable: {error}",
                context.display()
            ))
        })?;
    let source_path = Path::new(source);
    if source_path.is_absolute()
        || source_path
            .components()
            .any(|component| component == Component::ParentDir)
    {
        return Err(invalid(
            "the ADD source must stay inside the build context".to_string(),
        ));
    }
    let joined = context.join(source_path);
    let canonical = fs
        .canonicalize_path_async(joined.clone())
        .await
        .map_err(|_| invalid(format!("the ADD source {source} does not exist")))?;
    if !canonical.starts_with(&canonical_context) {
        return Err(invalid(format!(
            "the ADD source {source} leaves the build context"
        )));
    }
    let mut entries = Vec::new();
    let mut guest_paths = Vec::new();
    collect_add(
        fs,
        &joined,
        &canonical,
        destination,
        mode,
        &mut entries,
        &mut guest_paths,
        excluded_dir,
    )
    .await?;
    entries.sort_by(|left, right| left.path.cmp(&right.path));
    entries.dedup_by(|left, right| left.path == right.path);
    if entries.len() > limits.max_context_entries {
        return Err(SandboxError::ArtifactTooLarge {
            limit: u64::try_from(limits.max_context_entries).unwrap_or(u64::MAX),
            message: format!(
                "the ADD input has more than {} entries",
                limits.max_context_entries
            ),
        }
        .into());
    }
    let plan = TarPlan { entries };
    let bytes = plan.file_bytes();
    if bytes > limits.max_context_bytes {
        return Err(SandboxError::ArtifactTooLarge {
            limit: limits.max_context_bytes,
            message: format!(
                "the ADD input is larger than {} bytes",
                limits.max_context_bytes
            ),
        }
        .into());
    }
    let tree_hash = tree_hash(&guest_paths);
    Ok(AddPlan {
        tar: plan,
        tree_hash,
    })
}

/// The `FETCH` plan: one verified file plus its parent directories.
#[must_use]
pub fn plan_fetch(cache_path: &Path, destination: &str, size: u64) -> TarPlan {
    let mut entries = Vec::new();
    push_parents(&mut entries, destination);
    entries.push(TarSpec {
        path: destination.to_string(),
        kind: TreeKind::File,
        mode: 0o644,
        size,
        source: TarSource::File(cache_path.to_path_buf()),
    });
    entries.sort_by(|left, right| left.path.cmp(&right.path));
    entries.dedup_by(|left, right| left.path == right.path);
    TarPlan { entries }
}

/// Collects the entries of one `ADD` source.
#[allow(
    clippy::too_many_arguments,
    reason = "one traversal keeps the input and both output lists"
)]
async fn collect_add(
    fs: &NativeFs,
    source: &Path,
    canonical: &Path,
    destination: &str,
    mode: Option<u32>,
    entries: &mut Vec<TarSpec>,
    tree: &mut Vec<TreeEntry>,
    excluded_dir: Option<&Path>,
) -> SandboxResult<()> {
    let meta = fs
        .stat_path_async(source.to_owned())
        .await
        .map_err(|error| file_error("inspect an ADD source", source, error))?;
    if matches!(meta.file_type, VfsFileType::Regular) {
        let name = canonical
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        let target = if destination.ends_with('/') {
            join_guest(destination, &name)
        } else {
            destination.to_string()
        };
        push_parents(entries, &target);
        let mode = mode.unwrap_or(meta.permissions & 0o777);
        let (content, size) = hash_output(fs, source).await?;
        entries.push(TarSpec {
            path: target,
            kind: TreeKind::File,
            mode,
            size,
            source: TarSource::File(source.to_owned()),
        });
        tree.push(TreeEntry {
            path: name,
            kind: TreeKind::File,
            mode,
            size,
            content,
        });
        return Ok(());
    }
    if !matches!(meta.file_type, VfsFileType::Directory) {
        return Err(invalid(format!(
            "the ADD source {} must be a file or a directory",
            source.display()
        )));
    }
    let root = destination.trim_end_matches('/');
    push_parents(entries, root);
    entries.push(TarSpec {
        path: root.to_string(),
        kind: TreeKind::Dir,
        mode: 0o755,
        size: 0,
        source: TarSource::Empty,
    });
    walk_directory(fs, source, source, root, mode, entries, tree, excluded_dir).await
}

/// Walks one directory that `ADD` copies.
#[allow(
    clippy::too_many_arguments,
    reason = "recursion keeps the original input and both output lists"
)]
async fn walk_directory(
    fs: &NativeFs,
    root: &Path,
    directory: &Path,
    guest_root: &str,
    mode: Option<u32>,
    entries: &mut Vec<TarSpec>,
    tree: &mut Vec<TreeEntry>,
    excluded_dir: Option<&Path>,
) -> SandboxResult<()> {
    let mut children = fs
        .list_paths_async(directory.to_owned())
        .await
        .map_err(|error| file_error("list an ADD directory", directory, error))?;
    children.sort();
    for child in children {
        let meta = fs
            .inspect_path_async(child.clone())
            .await
            .map_err(|error| file_error("inspect an ADD entry", &child, error))?;
        if meta.is_dir() {
            if let Some(excluded) = excluded_dir {
                let canonical = fs
                    .canonicalize_path_async(child.clone())
                    .await
                    .map_err(|error| file_error("resolve an ADD entry", &child, error))?;
                if canonical == excluded {
                    continue;
                }
            }
        }
        let relative = child.strip_prefix(root).map_err(|_| {
            invalid(format!(
                "the ADD path {} leaves its source",
                child.display()
            ))
        })?;
        let relative = guest_relative(relative)?;
        let guest = join_guest(guest_root, &relative);
        if meta.is_dir() {
            entries.push(TarSpec {
                path: guest.clone(),
                kind: TreeKind::Dir,
                mode: 0o755,
                size: 0,
                source: TarSource::Empty,
            });
            tree.push(TreeEntry {
                path: relative,
                kind: TreeKind::Dir,
                mode: 0o755,
                size: 0,
                content: String::new(),
            });
            Box::pin(walk_directory(
                fs,
                root,
                &child,
                guest_root,
                mode,
                entries,
                tree,
                excluded_dir,
            ))
            .await?;
        } else if meta.is_file() {
            let file_mode = mode.unwrap_or_else(|| native_mode(&meta));
            let (content, size) = hash_output(fs, &child).await?;
            entries.push(TarSpec {
                path: guest,
                kind: TreeKind::File,
                mode: file_mode,
                size,
                source: TarSource::File(child),
            });
            tree.push(TreeEntry {
                path: relative,
                kind: TreeKind::File,
                mode: file_mode,
                size,
                content,
            });
        } else if meta.is_symlink() {
            push_link(fs, &child, guest, relative, entries, tree).await?;
        } else {
            return Err(invalid(format!(
                "the ADD entry {} is not a file, a directory or a link",
                child.display()
            )));
        }
    }
    Ok(())
}

/// Adds a link without following it on the host.
async fn push_link(
    fs: &NativeFs,
    path: &Path,
    guest: String,
    relative: String,
    entries: &mut Vec<TarSpec>,
    tree: &mut Vec<TreeEntry>,
) -> SandboxResult<()> {
    let target = fs
        .read_link_path_async(path.to_owned())
        .await
        .map_err(|error| file_error("read an ADD symbolic link", path, error))?;
    let target = target.to_string_lossy().into_owned();
    let size = u64::try_from(target.len()).unwrap_or(u64::MAX);
    entries.push(TarSpec {
        path: guest,
        kind: TreeKind::Symlink,
        mode: 0o777,
        size,
        source: TarSource::Link(target.clone()),
    });
    tree.push(TreeEntry {
        path: relative,
        kind: TreeKind::Symlink,
        mode: 0o777,
        size,
        content: target,
    });
    Ok(())
}

/// Adds the parent directories of one guest path.
fn push_parents(entries: &mut Vec<TarSpec>, guest: &str) {
    let mut current = Path::new(guest).parent();
    let mut parents = Vec::new();
    while let Some(path) = current {
        if path.as_os_str().is_empty() || path == Path::new("/") {
            break;
        }
        parents.push(path.to_string_lossy().into_owned());
        current = path.parent();
    }
    parents.reverse();
    for parent in parents {
        if entries.iter().any(|entry| entry.path == parent) {
            continue;
        }
        entries.push(TarSpec {
            path: parent,
            kind: TreeKind::Dir,
            mode: 0o755,
            size: 0,
            source: TarSource::Empty,
        });
    }
}

/// Joins one guest directory and one relative path.
fn join_guest(base: &str, relative: &str) -> String {
    let base = base.trim_end_matches('/');
    if base.is_empty() {
        format!("/{relative}")
    } else {
        format!("{base}/{relative}")
    }
}

/// The text of one relative host path with `/` separators.
fn guest_relative(path: &Path) -> SandboxResult<String> {
    let mut parts = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => parts.push(
                part.to_str()
                    .ok_or_else(|| invalid("an ADD path is not valid UTF-8".to_string()))?
                    .to_string(),
            ),
            Component::CurDir => {}
            _ => {
                return Err(invalid(
                    "an ADD path leaves its source directory".to_string(),
                ))
            }
        }
    }
    Ok(parts.join("/"))
}

/// The SHA-256 of one host file.
#[cfg(unix)]
fn native_mode(meta: &std::fs::Metadata) -> u32 {
    use std::os::unix::fs::MetadataExt as _;
    meta.mode() & 0o777
}

#[cfg(not(unix))]
fn native_mode(_meta: &std::fs::Metadata) -> u32 {
    0o644
}

/// The error of a wrong `ADD` input.
fn invalid(reason: String) -> foundation_errstacks::ErrorTrace<SandboxError> {
    SandboxError::InvalidSpec {
        field: "sandboxfile".to_string(),
        reason,
    }
    .into()
}

/// The state of the tar stream.
enum TarPhase {
    /// The next entry needs its header.
    Entry,
    /// The content of the current file.
    Body,
    /// The zero bytes that align the content to a 512-byte block.
    Pad,
    /// The two zero blocks that end an archive.
    End,
    /// The stream ended.
    Done,
}

/// The tar stream of one plan.
struct TarStream {
    fs: Arc<NativeFs>,
    entries: VecDeque<TarSpec>,
    current: Option<TarSpec>,
    reader: Option<NativeFile>,
    remaining: u64,
    pad: usize,
    phase: TarPhase,
}

impl TarStream {
    fn new(entries: Vec<TarSpec>, fs: Arc<NativeFs>) -> Self {
        Self {
            fs,
            entries: entries.into(),
            current: None,
            reader: None,
            remaining: 0,
            pad: 0,
            phase: TarPhase::Entry,
        }
    }

    /// The next chunk, or `None` at the end.
    async fn next_chunk(&mut self) -> SandboxResult<Option<Vec<u8>>> {
        loop {
            match self.phase {
                TarPhase::Done => return Ok(None),
                TarPhase::Entry => {
                    self.current = None;
                    self.reader = None;
                    let Some(entry) = self.entries.pop_front() else {
                        self.phase = TarPhase::End;
                        continue;
                    };
                    let header = tar_header(&entry)?;
                    if let TarSource::File(path) = &entry.source {
                        let reader = self
                            .fs
                            .open_path_async(path.clone(), OpenMode::Read)
                            .await
                            .map_err(|error| file_error("open an ADD file", path, error))?;
                        if entry.size > 0 {
                            self.remaining = entry.size;
                            self.reader = Some(reader);
                            self.phase = TarPhase::Body;
                        }
                    }
                    self.current = Some(entry);
                    return Ok(Some(header.to_vec()));
                }
                TarPhase::Body => {
                    let size = self.current.as_ref().map_or(0, |entry| entry.size);
                    let want =
                        usize::try_from(self.remaining.min(TAR_CHUNK as u64)).unwrap_or(TAR_CHUNK);
                    let Some(reader) = self.reader.as_ref() else {
                        return Err(invalid("the ADD file has no reader".to_string()));
                    };
                    let buffer = reader
                        .read_at_async(want, size - self.remaining)
                        .await
                        .map_err(|error| SandboxError::Io {
                            op: "read an ADD file".to_string(),
                            message: error.to_string(),
                        })?;
                    if buffer.is_empty() {
                        return Err(SandboxError::Io {
                            op: "read an ADD file".to_string(),
                            message: "the file is shorter than its size".to_string(),
                        }
                        .into());
                    }
                    self.remaining -= buffer.len() as u64;
                    if self.remaining == 0 {
                        self.pad = (512 - (size % 512) as usize) % 512;
                        self.phase = TarPhase::Pad;
                    }
                    return Ok(Some(buffer));
                }
                TarPhase::Pad => {
                    if self.pad == 0 {
                        self.phase = TarPhase::Entry;
                        continue;
                    }
                    let take = self.pad.min(TAR_CHUNK);
                    self.pad -= take;
                    if self.pad == 0 {
                        self.phase = TarPhase::Entry;
                    }
                    return Ok(Some(vec![0_u8; take]));
                }
                TarPhase::End => {
                    self.phase = TarPhase::Done;
                    return Ok(Some(vec![0_u8; 1024]));
                }
            }
        }
    }
}

/// Builds the 512-byte tar header of one entry.
fn tar_header(entry: &TarSpec) -> SandboxResult<[u8; 512]> {
    let mut header = tar::Header::new_gnu();
    let path = entry.path.trim_start_matches('/');
    let entry_type = match entry.kind {
        TreeKind::File => tar::EntryType::Regular,
        TreeKind::Dir => tar::EntryType::Directory,
        TreeKind::Symlink => tar::EntryType::Symlink,
    };
    header.set_entry_type(entry_type);
    header.set_path(path).map_err(|error| SandboxError::Io {
        op: "write a tar header".to_string(),
        message: format!("{path}: {error}"),
    })?;
    header.set_size(if entry.kind == TreeKind::File {
        entry.size
    } else {
        0
    });
    header.set_mode(entry.mode);
    header.set_uid(0);
    header.set_gid(0);
    header.set_mtime(0);
    header
        .set_username("root")
        .map_err(|error| SandboxError::Io {
            op: "write a tar header".to_string(),
            message: error.to_string(),
        })?;
    header
        .set_groupname("root")
        .map_err(|error| SandboxError::Io {
            op: "write a tar header".to_string(),
            message: error.to_string(),
        })?;
    if let TarSource::Link(target) = &entry.source {
        header
            .set_link_name_literal(target.as_bytes())
            .map_err(|error| SandboxError::Io {
                op: "write a tar link".to_string(),
                message: error.to_string(),
            })?;
    }
    header.set_cksum();
    Ok(*header.as_bytes())
}

/// The limits of one `RUN` step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunLimits {
    /// The most bytes of one input write.
    pub chunk_bytes: usize,
}

/// Writes `script` to the standard input of `handle` and closes it.
///
/// # Errors
/// The error of the input call.
pub async fn write_script(
    stdin: &mut crate::shared::handles::ExecStdin,
    script: &str,
    limits: RunLimits,
) -> SandboxResult<()> {
    let bytes = script.as_bytes();
    let chunk = limits.chunk_bytes.max(1);
    for part in bytes.chunks(chunk) {
        stdin.write(part).await?;
    }
    Ok(())
}

/// A builder of the tar stream for one verified download.
///
/// It is here so the executor names one type for `ADD` and `FETCH`.
pub type StreamFactory = Box<dyn FnOnce(Arc<NativeFs>) -> BoxByteStream + Send + 'static>;

/// Makes the factory of one tar plan.
pub fn stream_factory(plan: TarPlan) -> StreamFactory {
    Box::new(move |fs| plan.tar_stream(fs))
}

/// The context and host that a download needs.
pub struct DownloadContext<'a> {
    /// The injected context.
    pub ctx: &'a Ctx,
    /// The build limits.
    pub limits: &'a BuildLimits,
}

/// Downloads one `FETCH` file to the verified cache.
///
/// The body goes to `<cache_dir>/fetch/<sha256>` through a temporary file. A
/// file that is already in the cache is used as it is, because its name is its
/// verified SHA-256.
///
/// # Errors
/// [`SandboxError::ArtifactHashMismatch`] when the body does not have the
/// expected hash, and the error of the download or the file write.
pub async fn download(
    context: &DownloadContext<'_>,
    cache_dir: &Path,
    url: &str,
    sha256: &str,
) -> SandboxResult<PathBuf> {
    use crate::native::artifacts::{artifact_file_error, artifact_path_exists};

    let files = context
        .ctx
        .get::<foundation_nativeapis::native::vfs::NativeFs>()
        .ok_or(SandboxError::HostNotConfigured)?;
    let fetch_dir = cache_dir.join("fetch");
    files
        .create_directory_tree_async(fetch_dir.clone(), 0o755)
        .await
        .map_err(|error| artifact_file_error("make the fetch cache", &fetch_dir, error))?;
    let target = fetch_dir.join(sha256);
    if artifact_path_exists(&files, &target).await? {
        return Ok(target);
    }
    let staging = fetch_dir.join(format!("{sha256}.tmp-{}", random_name(context.ctx)?));
    let timer = context
        .ctx
        .require_env()
        .map_err(|_| SandboxError::HostNotConfigured)?
        .timer()
        .ok_or(SandboxError::HostNotConfigured)?;
    let mut limits = crate::shared::limits::ArtifactLimits::default();
    let client = foundation_netio::HttpClientBuilder::new()
        .connect_timeout(limits.connect_timeout)
        .max_redirects(5)
        .refuse_https_downgrade(true)
        .build();
    limits.max_download_bytes = context.limits.max_fetch_bytes;
    let stage = files
        .create_staging_directory_async(staging.clone(), 0o755)
        .await
        .map_err(|error| artifact_file_error("make a fetch staging directory", &staging, error))?;
    let temporary = staging.join("download");
    let writer = files
        .replace_staged_file_async(&stage, "download", 0o666)
        .await
        .map_err(|error| artifact_file_error("open a temporary fetch file", &temporary, error))?;
    let mut download = crate::native::artifacts::fetch::open(
        &client,
        context.ctx,
        timer,
        url,
        writer,
        sha256,
        &limits,
    )
    .await?;
    while download.step().await? == crate::native::artifacts::fetch::Step::Chunk {}
    // Close the downloaded file before the rename.
    download.finish()?;
    files
        .rename_entry_async(temporary.clone(), target.clone())
        .await
        .map_err(|error| artifact_file_error("publish a fetched file", &target, error))?;
    Ok(target)
}

/// A fresh random name for one temporary download.
fn random_name(ctx: &Ctx) -> SandboxResult<String> {
    use foundation_compact::rng::Rng as _;
    let rng = ctx.rng();
    let mut rng = rng.lock().map_err(|_| SandboxError::Io {
        op: "name a download".to_string(),
        message: "the random number generator lock is poisoned".to_string(),
    })?;
    Ok(format!("{:016x}", rng.next_u64()))
}
