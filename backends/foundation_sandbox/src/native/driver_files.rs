//! Shared file operations for native sandbox components.

use std::path::Path;
#[cfg(any(
    feature = "docker",
    all(target_os = "linux", feature = "control"),
    all(any(target_os = "linux", target_os = "macos"), feature = "libkrun"),
    all(target_os = "linux", feature = "firecracker")
))]
use std::path::PathBuf;
use std::sync::Arc;

use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;

use crate::shared::error::{SandboxError, SandboxResult};

pub(super) fn files(ctx: &Ctx) -> SandboxResult<Arc<NativeFs>> {
    ctx.get::<NativeFs>()
        .ok_or_else(|| SandboxError::HostNotConfigured.into())
}

#[cfg(any(
    feature = "docker",
    all(
        any(target_os = "linux", target_os = "macos"),
        feature = "libkrun-runner"
    ),
    all(target_os = "linux", feature = "control"),
    all(any(target_os = "linux", target_os = "macos"), feature = "libkrun"),
    all(target_os = "linux", feature = "firecracker")
))]
pub(super) fn file_error(op: &str, error: impl std::fmt::Display) -> SandboxError {
    SandboxError::Io {
        op: op.into(),
        message: error.to_string(),
    }
}

#[cfg(any(
    feature = "docker",
    all(any(target_os = "linux", target_os = "macos"), feature = "libkrun"),
    all(target_os = "linux", feature = "firecracker")
))]
pub(super) async fn remove_run_dir_logged(files: &NativeFs, dir: PathBuf) {
    if let Err(error) = files.remove_directory_tree_async(dir).await {
        tracing::warn!(%error, "cannot remove the sandbox run directory");
    }
}

#[cfg(any(
    all(target_os = "linux", any(feature = "control", feature = "firecracker")),
    all(any(target_os = "linux", target_os = "macos"), feature = "libkrun")
))]
pub(super) async fn tail(files: &NativeFs, path: PathBuf, max: usize) -> Vec<u8> {
    use foundation_nativeapis::shared::vfs::{AsyncVfsFile as _, OpenMode};

    let Ok(file) = files.open_path_async(path, OpenMode::Read).await else {
        return Vec::new();
    };
    let Ok(meta) = file.metadata_async().await else {
        return Vec::new();
    };
    let offset = meta.size.saturating_sub(max as u64);
    let length = usize::try_from(meta.size - offset).unwrap_or(max);
    let mut bytes = Vec::with_capacity(length);
    while bytes.len() < length {
        let read_offset = offset + bytes.len() as u64;
        match file.read_at_async(length - bytes.len(), read_offset).await {
            Ok(chunk) if !chunk.is_empty() => bytes.extend_from_slice(&chunk),
            _ => break,
        }
    }
    bytes
}

#[cfg(any(
    all(target_os = "linux", feature = "firecracker"),
    all(any(target_os = "linux", target_os = "macos"), feature = "libkrun")
))]
pub(super) async fn write_run_file(
    files: &NativeFs,
    path: &Path,
    bytes: Vec<u8>,
) -> SandboxResult<()> {
    let file = files
        .replace_path_async(path.to_owned(), 0o644)
        .await
        .map_err(|error| file_error("open sandbox run file", error))?;
    file.write_all_at_async(bytes, 0)
        .await
        .map_err(|error| file_error("write sandbox run file", error).into())
}

/// Check that the native process can open the Linux KVM device.
#[cfg(all(target_os = "linux", any(feature = "firecracker", feature = "libkrun")))]
pub(super) async fn kvm_is_openable(files: &NativeFs) -> bool {
    device_is_openable(files, "/dev/kvm").await
}

/// Check access to an operating system device.
#[cfg(all(target_os = "linux", any(feature = "firecracker", feature = "libkrun")))]
pub(super) async fn device_is_openable(files: &NativeFs, path: &str) -> bool {
    let Ok(device) = files.canonicalize_path_async(PathBuf::from(path)).await else {
        return false;
    };
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(device)
        .is_ok()
}

/// Check the Linux device and discard an empty test virtual machine.
#[cfg(all(target_os = "linux", feature = "firecracker"))]
pub(super) async fn check_linked_kvm(files: &NativeFs) -> std::io::Result<()> {
    use std::io;

    let device = files
        .canonicalize_path_async(PathBuf::from("/dev/kvm"))
        .await
        .map_err(|error| io::Error::other(error.current_context().to_string()))?;
    let (complete, result) = futures::channel::oneshot::channel();
    foundation_core::valtron::run_background_job(move || {
        let _ = complete.send(check_kvm_device(&device));
    })
    .map_err(|error| io::Error::other(error.to_string()))?;
    result.await.map_err(io::Error::other)?
}

#[cfg(all(target_os = "linux", feature = "firecracker"))]
fn check_kvm_device(device: &Path) -> std::io::Result<()> {
    use std::io;
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

    const GET_API_VERSION: libc::Ioctl = 0xae00;
    const CREATE_VM: libc::Ioctl = 0xae01;
    const API_VERSION: libc::c_int = 12;

    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(device)?;
    // SAFETY: The open device owns the descriptor. This command has no pointer argument.
    let version = unsafe { libc::ioctl(file.as_raw_fd(), GET_API_VERSION, 0) };
    if version < 0 {
        return Err(io::Error::last_os_error());
    }
    if version != API_VERSION {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("KVM API version {version}, expected {API_VERSION}"),
        ));
    }
    // SAFETY: Type zero requests an empty default virtual machine.
    let vm = unsafe { libc::ioctl(file.as_raw_fd(), CREATE_VM, 0) };
    if vm < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: A successful CREATE_VM returns a new owned descriptor.
    drop(unsafe { OwnedFd::from_raw_fd(vm) });
    Ok(())
}

// The Docker, image and slave drivers use this helper. A Docker-only build
// does not compile the callers that use it.
#[allow(dead_code)]
pub(super) async fn path_exists(files: &NativeFs, path: &Path) -> bool {
    files.stat_path_async(path.to_owned()).await.is_ok()
}

#[cfg(any(
    all(target_os = "linux", feature = "firecracker"),
    all(any(target_os = "linux", target_os = "macos"), feature = "libkrun")
))]
pub(super) async fn writable_root_lock(
    files: &NativeFs,
    path: &Path,
) -> SandboxResult<Arc<foundation_nativeapis::native::vfs::native_fs::NativeFileLock>> {
    let lock = files
        .try_lock_path_async(path.to_owned())
        .await
        .map_err(|error| file_error("lock the writable guest root", error))?;
    lock.map(Arc::new).ok_or_else(|| {
        SandboxError::InvalidSpec {
            field: "rootfs".into(),
            reason: format!(
                "the image {} is used by another writable sandbox",
                path.display()
            ),
        }
        .into()
    })
}

#[cfg(all(
    any(target_os = "linux", target_os = "macos"),
    any(feature = "installer-runtime", feature = "libkrun-runner")
))]
pub(super) async fn sha256_file(files: &NativeFs, path: &Path) -> SandboxResult<String> {
    use foundation_nativeapis::shared::vfs::OpenMode;
    use sha2::{Digest, Sha256};

    let operation = format!("read {}", path.display());
    let source = files
        .open_path_async(path.to_path_buf(), OpenMode::Read)
        .await
        .map_err(|error| file_error(&operation, &error))?;
    source
        .read_with_async(|source| {
            let mut hasher = Sha256::new();
            std::io::copy(source, &mut hasher)?;
            Ok(format!("{:x}", hasher.finalize()))
        })
        .await
        .map_err(|error| file_error(&operation, &error).into())
}
