//! Compose a Linux disk image without mounting a filesystem.
//!
//! Archive names stay in the image. The host opens only files that the caller
//! selects and temporary files in the output directory.

use std::fmt;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use derive_more::{Display, Error, From};
use sha2::{Digest as _, Sha256};
use tempfile::NamedTempFile;

mod ext4;
mod metadata;
mod overlay;

/// A disk image build error.
#[derive(Debug, Display, Error, From)]
pub enum BuildError {
    /// The input contains a name that the builder cannot resolve safely.
    #[display("unsafe archive path: {path:?}")]
    Path { path: Vec<u8> },
    /// The builder cannot express the archive entry or its metadata.
    #[display("unsupported archive data: {detail}")]
    Unsupported { detail: String },
    /// The input exceeds a configured limit.
    #[display("{resource} exceeds limit {limit}")]
    Limit { resource: &'static str, limit: u64 },
    /// The requested disk cannot hold the result.
    #[display("the image capacity is insufficient")]
    Space,
    /// The caller stops the build.
    #[display("the image build is cancelled")]
    Cancelled,
    /// The verification procedure rejects the private disk.
    #[display("image verification failed: {detail}")]
    Verification { detail: String },
    /// Reading or writing an image or a layer fails.
    #[display("image input or output failed: {_0}")]
    #[from]
    Io(io::Error),
}

impl From<std::num::TryFromIntError> for BuildError {
    fn from(_: std::num::TryFromIntError) -> Self {
        Self::Space
    }
}

/// Limits for one image build.
#[derive(Clone, Debug)]
pub struct Limits {
    /// Largest payload buffer. The default is 32 kibibytes, like Go copy.
    pub buffer_bytes: usize,
    /// Total logical file bytes across all layers, including sparse holes.
    /// The default is 8 gibibytes.
    pub expanded_bytes: u64,
    /// Total archive entries across all layers. The default is 100,000.
    pub entries: u32,
    /// Largest path or link target. The Linux default is 4,096 bytes.
    pub path_bytes: usize,
    /// Largest archive end padding. The default is 64 kibibytes.
    pub archive_padding_bytes: usize,
    /// Largest archive metadata header or sparse map. The default is 128 kibibytes.
    pub archive_metadata_entry_bytes: usize,
    /// Total archive metadata across all layers. The default is 16 mebibytes.
    pub archive_metadata_bytes: u64,
    /// Largest disk. The default is 16 gibibytes.
    pub capacity_bytes: u64,
}

impl Limits {
    /// Set the payload buffer size.
    #[must_use]
    pub fn with_buffer_bytes(mut self, bytes: usize) -> Self {
        self.buffer_bytes = bytes;
        self
    }

    /// Set the total payload limit.
    #[must_use]
    pub fn with_expanded_bytes(mut self, bytes: u64) -> Self {
        self.expanded_bytes = bytes;
        self
    }

    /// Set the archive entry limit.
    #[must_use]
    pub fn with_entries(mut self, count: u32) -> Self {
        self.entries = count;
        self
    }

    /// Set the path and link target limit.
    #[must_use]
    pub fn with_path_bytes(mut self, bytes: usize) -> Self {
        self.path_bytes = bytes;
        self
    }

    /// Set the limit for the tar padding after the final entry.
    #[must_use]
    pub fn with_archive_padding_bytes(mut self, bytes: usize) -> Self {
        self.archive_padding_bytes = bytes;
        self
    }

    /// Set the limit for one archive metadata header or sparse map.
    #[must_use]
    pub fn with_archive_metadata_entry_bytes(mut self, bytes: usize) -> Self {
        self.archive_metadata_entry_bytes = bytes;
        self
    }

    /// Set the total archive metadata limit.
    #[must_use]
    pub fn with_archive_metadata_bytes(mut self, bytes: u64) -> Self {
        self.archive_metadata_bytes = bytes;
        self
    }

    /// Set the largest available disk capacity.
    #[must_use]
    pub fn with_capacity_bytes(mut self, bytes: u64) -> Self {
        self.capacity_bytes = bytes;
        self
    }
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            buffer_bytes: 32 * 1024,
            expanded_bytes: 8 * 1024 * 1024 * 1024,
            entries: 100_000,
            path_bytes: 4096,
            archive_padding_bytes: 64 * 1024,
            archive_metadata_entry_bytes: 128 * 1024,
            archive_metadata_bytes: 16 * 1024 * 1024,
            capacity_bytes: 16 * 1024 * 1024 * 1024,
        }
    }
}

/// The input archive compression.
#[derive(Clone, Copy, Debug)]
pub enum Compression {
    /// A plain tape archive (tar).
    Tar,
    /// A gzip-compressed tar archive.
    Gzip,
}

/// A stream that contains one ordered archive layer.
pub struct Layer {
    input: Box<dyn Read + Send>,
    compression: Compression,
}

impl fmt::Debug for Layer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Layer")
            .field("compression", &self.compression)
            .finish_non_exhaustive()
    }
}

impl Layer {
    /// Use an owned stream as a layer.
    #[must_use]
    pub fn new(input: impl Read + Send + 'static, compression: Compression) -> Self {
        Self {
            input: Box::new(input),
            compression,
        }
    }
}

/// A cancellation signal shared by the caller and the builder.
#[derive(Clone, Debug, Default)]
pub struct Cancellation(Arc<AtomicBool>);

impl Cancellation {
    /// Signal the builder to discard its private files.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }

    fn check(&self) -> Result<(), BuildError> {
        if self.0.load(Ordering::Acquire) {
            Err(BuildError::Cancelled)
        } else {
            Ok(())
        }
    }
}

struct CancelOnDrop(Cancellation);

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.cancel();
    }
}

/// Capacity selection for the private disk.
#[derive(Clone, Copy, Debug)]
pub enum Capacity {
    /// Calculate the capacity with at least this many free bytes.
    Automatic { reserve_bytes: u64 },
    /// Write a disk with exactly this many bytes.
    Exact { bytes: u64 },
}

/// The input, storage and capacity for one build.
#[derive(Debug)]
pub struct BuildRequest {
    /// Layers ordered from oldest to newest.
    pub layers: Vec<Layer>,
    /// Final image path. The parent must exist.
    pub output: PathBuf,
    /// Capacity selection.
    pub capacity: Capacity,
    /// Resource limits.
    pub limits: Limits,
    /// Optional signal to stop work from another task.
    pub cancellation: Cancellation,
}

/// Measurements from a completed build.
#[derive(Clone, Debug)]
pub struct BuildReport {
    /// Capacity in bytes.
    pub capacity_bytes: u64,
    /// Free filesystem bytes.
    pub free_bytes: u64,
    /// Total bytes written to temporary payload storage.
    pub payload_bytes: u64,
    /// Maximum payload buffer size in bytes.
    pub buffer_bytes: usize,
    /// Secure Hash Algorithm 256-bit (SHA-256) digest of the complete disk.
    pub sha256: [u8; 32],
}

/// Builds a disk privately, calls the verifier and publishes the result.
///
/// Dropping the future requests cancellation. The image becomes visible in one
/// rename after all waiting work completes. The verifier receives the path to
/// the private disk and must only read it.
///
/// # Errors
/// Returns an error for invalid input, capacity, cancellation, or input/output
/// failure. Returns a verification error if the verifier rejects the disk.
pub async fn build(
    request: BuildRequest,
    verify: impl FnOnce(&Path) -> Result<(), String> + Send + 'static,
) -> Result<BuildReport, BuildError> {
    let cancelled = CancelOnDrop(Cancellation::default());
    let dropped = cancelled.0.clone();
    let caller = request.cancellation.clone();
    let output = request.output.clone();

    let (staged, report) = blocking::unblock(move || prepare(request, &dropped, verify)).await?;
    caller.check()?;
    staged.persist(output).map_err(|error| error.error)?;
    Ok(report)
}

fn prepare(
    request: BuildRequest,
    dropped: &Cancellation,
    verify: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(NamedTempFile, BuildReport), BuildError> {
    let check = || {
        dropped.check()?;
        request.cancellation.check()
    };
    check()?;
    if request.limits.buffer_bytes == 0 {
        return Err(BuildError::Limit {
            resource: "minimum buffer size",
            limit: 1,
        });
    }

    let parent = request
        .output
        .parent()
        .filter(|path| !path.as_os_str().is_empty());
    let parent = parent.unwrap_or_else(|| Path::new("."));
    let mut payloads = tempfile::tempfile_in(parent)?;
    let mut buffer = vec![0; request.limits.buffer_bytes];
    let tree = overlay::compose(
        request.layers,
        &mut payloads,
        &request.limits,
        &mut buffer,
        &check,
    )?;
    let payload_bytes = payloads.stream_position()?;

    let mut staged = NamedTempFile::new_in(parent)?;
    let (capacity_bytes, free_bytes) = ext4::write(
        &tree,
        &mut payloads,
        staged.as_file_mut(),
        request.capacity,
        request.limits.capacity_bytes,
        &mut buffer,
        &check,
    )?;
    staged.as_file_mut().sync_all()?;
    check()?;
    verify(staged.path()).map_err(|detail| BuildError::Verification { detail })?;

    let image = staged.as_file_mut();
    image.seek(SeekFrom::Start(0))?;
    let mut hash = Sha256::new();
    loop {
        check()?;
        let count = image.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hash.update(&buffer[..count]);
    }

    Ok((
        staged,
        BuildReport {
            capacity_bytes,
            free_bytes,
            payload_bytes,
            buffer_bytes: buffer.len(),
            sha256: hash.finalize().into(),
        },
    ))
}

fn copy_exact(
    input: &mut impl Read,
    output: &mut impl Write,
    mut bytes: u64,
    buffer: &mut [u8],
    check: &impl Fn() -> Result<(), BuildError>,
) -> Result<(), BuildError> {
    while bytes != 0 {
        check()?;
        let maximum = buffer
            .len()
            .min(usize::try_from(bytes).unwrap_or(usize::MAX));
        let amount = input.read(&mut buffer[..maximum])?;
        if amount == 0 {
            return Err(
                io::Error::new(io::ErrorKind::UnexpectedEof, "truncated archive payload").into(),
            );
        }
        output.write_all(&buffer[..amount])?;
        bytes -= amount as u64;
    }
    Ok(())
}
