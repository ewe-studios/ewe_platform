//! Point-in-time verification of stored image disks.

use std::io::Read as _;
use std::path::Path;

use foundation_nativeapis::native::vfs::native_fs::NativeFileStamp;
use foundation_nativeapis::native::vfs::NativeFs;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use super::ImageStore;
use crate::native::publication::file_error;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::images::ImageManifest;
use crate::shared::limits::ImageVerification;

const RECEIPT: &str = ".verification-v1";

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct DiskStamp {
    device: u64,
    inode: u64,
    size: u64,
    modified: (i64, i64),
    changed: (i64, i64),
}

impl From<NativeFileStamp> for DiskStamp {
    fn from(stamp: NativeFileStamp) -> Self {
        Self {
            device: stamp.device,
            inode: stamp.inode,
            size: stamp.size,
            modified: stamp.modified,
            changed: stamp.changed,
        }
    }
}

#[derive(PartialEq, Eq, Serialize, Deserialize)]
struct Receipt {
    disk: DiskStamp,
    digest: String,
}

impl ImageStore {
    pub(super) async fn verify_disk(
        &self,
        disk: &Path,
        manifest: &ImageManifest,
        mode: ImageVerification,
    ) -> SandboxResult<()> {
        let files = self.cache_files()?;
        let disk = self.cache_path(disk);
        let current = disk_stamp(&files, disk).await?;
        if current.size != manifest.rootfs_size {
            return Err(SandboxError::InvalidSpec {
                field: "image disk size".into(),
                reason: format!(
                    "expected {} bytes, received {}",
                    manifest.rootfs_size, current.size
                ),
            }
            .into());
        }
        let receipt_path = disk.with_file_name(RECEIPT);
        let receipt_limit = self.limits().verification_receipt_max_bytes;
        let receipt = Receipt {
            disk: current,
            digest: manifest.rootfs_sha256.clone(),
        };
        if mode == ImageVerification::OnChange
            && read_receipt(&files, &receipt_path, receipt_limit)
                .await
                .as_ref()
                == Some(&receipt)
            && disk_stamp(&files, disk).await? == receipt.disk
        {
            return Ok(());
        }

        #[cfg(feature = "testing")]
        self.verification_reads
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let (before, (digest, size), after) = files
            .open_regular_read_async(disk.to_owned())
            .await
            .map_err(|error| file_error("open the image disk", disk, error))?
            .read_with_metadata_async(|mut reader| {
                let mut digest = Sha256::new();
                let size = std::io::copy(&mut reader, &mut digest)?;
                Ok((format!("{:x}", digest.finalize()), size))
            })
            .await
            .map_err(|error| file_error("hash the image disk", disk, error))?;
        if NativeFileStamp::from_metadata(&before)
            .map(DiskStamp::from)
            .as_ref()
            != Some(&receipt.disk)
            || NativeFileStamp::from_metadata(&after)
                .map(DiskStamp::from)
                .as_ref()
                != Some(&receipt.disk)
            || disk_stamp(&files, disk).await? != receipt.disk
            || size != receipt.disk.size
        {
            return Err(file_error(
                "verify the image disk",
                disk,
                "the disk changed during verification",
            )
            .into());
        }
        if digest != receipt.digest {
            return Err(SandboxError::ArtifactHashMismatch {
                expected: receipt.digest,
                actual: digest,
            }
            .into());
        }
        if let Err(error) = self
            .write_verification_receipt(&files, &receipt_path, &receipt)
            .await
        {
            tracing::debug!(%error, "cannot retain the image verification receipt");
        }
        Ok(())
    }

    async fn write_verification_receipt(
        &self,
        files: &NativeFs,
        path: &Path,
        receipt: &Receipt,
    ) -> SandboxResult<()> {
        let directory = path.with_file_name(format!(".verification.tmp-{}", self.random_name()?));
        let stage = files
            .create_staging_directory_async(directory.clone(), 0o700)
            .await
            .map_err(|error| file_error("stage the image verification receipt", path, error))?;
        let staged = files.with_staging_lifetime(&stage);
        let temporary = directory.join("receipt");
        let data = serde_json::to_vec(receipt)
            .map_err(|error| file_error("encode the image verification receipt", path, error))?;
        staged
            .replace_path_async(temporary.clone(), 0o600)
            .await
            .map_err(|error| file_error("open the image verification receipt", path, error))?
            .write_all_at_async(data, 0)
            .await
            .map_err(|error| file_error("write the image verification receipt", path, error))?;
        staged
            .rename_entry_async(temporary, path.to_owned())
            .await
            .map_err(|error| {
                file_error("publish the image verification receipt", path, error).into()
            })
    }
}

async fn disk_stamp(files: &NativeFs, disk: &Path) -> SandboxResult<DiskStamp> {
    let metadata = files
        .inspect_path_async(disk.to_owned())
        .await
        .map_err(|error| file_error("inspect the image disk", disk, error))?;
    NativeFileStamp::from_metadata(&metadata)
        .map(DiskStamp::from)
        .ok_or_else(|| file_error("inspect the image disk", disk, "expected a regular file").into())
}

async fn read_receipt(files: &NativeFs, path: &Path, maximum_bytes: usize) -> Option<Receipt> {
    let read_limit = u64::try_from(maximum_bytes)
        .unwrap_or(u64::MAX)
        .saturating_add(1);
    files
        .open_owned_read_async(path.to_str()?.to_owned())
        .await
        .ok()?
        .read_with_async(move |reader| {
            let mut bytes = Vec::new();
            reader.take(read_limit).read_to_end(&mut bytes)?;
            Ok(bytes)
        })
        .await
        .ok()
        .filter(|bytes| bytes.len() <= maximum_bytes)
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
}
