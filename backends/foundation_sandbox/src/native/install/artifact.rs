//! Check executable files before activation.

use std::path::Path;

use sha2::{Digest, Sha256};

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::spec::GuestArch;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_nativeapis::shared::vfs::{OpenMode, VfsError};

/// Firecracker's pinned release for one processor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FirecrackerRelease {
    /// The archive's Secure Hash Algorithm 256 (SHA-256) digest.
    pub archive_sha256: &'static str,
    /// The executable's SHA-256 digest.
    pub executable_sha256: &'static str,
    /// The matching jailer executable's SHA-256 digest.
    pub jailer_sha256: &'static str,
    /// The release version.
    pub version: &'static str,
}

/// The matching release for the given guest processor.
#[must_use]
pub const fn firecracker_release(arch: GuestArch) -> FirecrackerRelease {
    let (archive_sha256, executable_sha256, jailer_sha256) = match arch {
        GuestArch::X86_64 => (
            env!("FOUNDATION_SANDBOX_FIRECRACKER_X86_64_SHA256"),
            env!("FOUNDATION_SANDBOX_FIRECRACKER_X86_64_EXECUTABLE_SHA256"),
            env!("FOUNDATION_SANDBOX_FIRECRACKER_X86_64_JAILER_SHA256"),
        ),
        GuestArch::Aarch64 => (
            env!("FOUNDATION_SANDBOX_FIRECRACKER_AARCH64_SHA256"),
            env!("FOUNDATION_SANDBOX_FIRECRACKER_AARCH64_EXECUTABLE_SHA256"),
            env!("FOUNDATION_SANDBOX_FIRECRACKER_AARCH64_JAILER_SHA256"),
        ),
    };
    FirecrackerRelease {
        archive_sha256,
        executable_sha256,
        jailer_sha256,
        version: env!("FOUNDATION_SANDBOX_FIRECRACKER_VERSION"),
    }
}

/// Verify an installed executable's contents and permissions.
/// # Errors
/// Returns a file error when the executable cannot be inspected or read.
pub async fn matches_executable(
    files: &NativeFs,
    path: &Path,
    expected: &str,
) -> SandboxResult<bool> {
    use std::os::unix::fs::PermissionsExt as _;

    let metadata = match files.inspect_path_async(path.to_path_buf()).await {
        Ok(metadata) => metadata,
        Err(error) if matches!(error.current_context(), VfsError::Io { source } if source.kind() == std::io::ErrorKind::NotFound) => {
            return Ok(false)
        }
        Err(error) => return Err(file_error(path, &error).into()),
    };
    if !metadata.is_file() || metadata.permissions().mode() & 0o111 == 0 {
        return Ok(false);
    }
    Ok(file_hash(files, path).await? == expected)
}

/// Verify a staged executable and atomically replace the destination.
/// # Errors
/// Returns a file or checksum error. A failed operation keeps the previous file.
pub async fn activate_executable(
    files: &NativeFs,
    stage: &Path,
    destination: &Path,
    expected: &str,
) -> SandboxResult<()> {
    let metadata = files
        .inspect_path_async(stage.to_path_buf())
        .await
        .map_err(|error| file_error(stage, &error))?;
    if !metadata.is_file() {
        return Err(file_error(stage, &"the staged executable must be a regular file").into());
    }
    let actual = file_hash(files, stage).await?;
    if actual != expected {
        return Err(SandboxError::ArtifactHashMismatch {
            expected: expected.to_string(),
            actual,
        }
        .into());
    }
    files
        .set_path_mode_async(stage.to_path_buf(), 0o700)
        .await
        .map_err(|error| file_error(stage, &error))?;
    files
        .rename_entry_async(stage.to_path_buf(), destination.to_path_buf())
        .await
        .map_err(|error| file_error(destination, &error).into())
}

async fn file_hash(files: &NativeFs, path: &Path) -> SandboxResult<String> {
    let source = files
        .open_path_async(path.to_path_buf(), OpenMode::Read)
        .await
        .map_err(|error| file_error(path, &error))?;
    source
        .read_with_async(|source| {
            let mut hasher = Sha256::new();
            std::io::copy(source, &mut hasher)?;
            Ok(format!("{:x}", hasher.finalize()))
        })
        .await
        .map_err(|error| file_error(path, &error).into())
}

fn file_error(path: &Path, error: &impl std::fmt::Display) -> SandboxError {
    SandboxError::Io {
        op: format!("read or write {}", path.display()),
        message: error.to_string(),
    }
}
