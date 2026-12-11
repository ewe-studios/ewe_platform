//! Check executable files before activation.

use std::io::{self, Read, Write};
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::host::HostFs;
use crate::shared::spec::GuestArch;

/// Firecracker's pinned release for one processor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FirecrackerRelease {
    /// The archive's Secure Hash Algorithm 256 (SHA-256) digest.
    pub archive_sha256: &'static str,
    /// The executable's SHA-256 digest.
    pub executable_sha256: &'static str,
    /// The release version.
    pub version: &'static str,
}

/// The matching release for the given guest processor.
#[must_use]
pub const fn firecracker_release(arch: GuestArch) -> FirecrackerRelease {
    let (archive_sha256, executable_sha256) = match arch {
        GuestArch::X86_64 => (
            env!("FOUNDATION_SANDBOX_FIRECRACKER_X86_64_SHA256"),
            env!("FOUNDATION_SANDBOX_FIRECRACKER_X86_64_EXECUTABLE_SHA256"),
        ),
        GuestArch::Aarch64 => (
            env!("FOUNDATION_SANDBOX_FIRECRACKER_AARCH64_SHA256"),
            env!("FOUNDATION_SANDBOX_FIRECRACKER_AARCH64_EXECUTABLE_SHA256"),
        ),
    };
    FirecrackerRelease {
        archive_sha256,
        executable_sha256,
        version: env!("FOUNDATION_SANDBOX_FIRECRACKER_VERSION"),
    }
}

/// Verify the executable's contents and permissions.
///
/// # Errors
/// Returns a file error when the installed file cannot be read.
pub fn matches_executable(fs: &dyn HostFs, path: &Path, expected: &str) -> SandboxResult<bool> {
    if !fs.exists(path) {
        return Ok(false);
    }
    let metadata = fs.entry_meta(path)?;
    if metadata.kind != crate::shared::host::EntryKind::File || metadata.mode & 0o111 == 0 {
        return Ok(false);
    }
    Ok(file_hash(fs, path)? == expected)
}

/// Stream an executable to a staged path. Verify it before replacing the destination.
///
/// The caller owns the staging directory. It must be on the same file system as the destination.
///
/// # Errors
/// Returns a file error or a checksum error. A failed operation leaves the destination intact.
pub fn activate_executable(
    fs: &dyn HostFs,
    source: &mut dyn Read,
    stage: &Path,
    destination: &Path,
    expected: &str,
) -> SandboxResult<()> {
    {
        let mut target = fs.create_file(stage)?;
        io::copy(source, &mut target).map_err(|error| file_error(stage, &error))?;
        target.flush().map_err(|error| file_error(stage, &error))?;
    }
    let actual = file_hash(fs, stage)?;
    if actual != expected {
        return Err(SandboxError::ArtifactHashMismatch {
            expected: expected.to_string(),
            actual,
        }
        .into());
    }
    fs.set_executable(stage)?;
    fs.rename(stage, destination)
}

fn file_hash(fs: &dyn HostFs, path: &Path) -> SandboxResult<String> {
    let mut source = fs.open_read(path)?;
    let mut hasher = Sha256::new();
    io::copy(&mut source, &mut hasher).map_err(|error| file_error(path, &error))?;
    Ok(format!("{:x}", hasher.finalize()))
}

fn file_error(path: &Path, error: &io::Error) -> SandboxError {
    SandboxError::Io {
        op: format!("read or write {}", path.display()),
        message: error.to_string(),
    }
}
